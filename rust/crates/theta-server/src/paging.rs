//! Cursor paging: the `?cursor=&limit=` every collection takes and the `page`
//! object every collection answers with. Ported from
//! `backend/src/http/cursor.ts` and the collection envelope of
//! `backend/src/http/envelope.ts`.
//!
//! A cursor is `base64url(blob) + "." + mac`. The blob is the JSON
//! `{"f","u","k","i"}`: the FINGERPRINT of the collection as it was asked for
//! (its name, its scope, its sort, every filter), and the position of the
//! page's last row: the leading pinned-first flag, the sort key as TEXT, and
//! the id that breaks ties. The mac is the first 22 characters of the
//! base64url HMAC-SHA256 of the encoded blob, under the `cursor` key of the
//! active key id. It carries no key id: a rotation makes open cursors a
//! `400 cursorMismatch` and the client reloads page one.
//!
//! Signed, because `k` and `i` go into a keyset predicate; fingerprinted,
//! because a cursor from one list must not page another. Every way a cursor
//! can be wrong is the same `cursorMismatch`.
//!
//! How a collection uses it:
//!
//! ```
//! # use theta_server::crypto::KeyRing;
//! # use theta_server::paging::{Cursors, Position, limit_of};
//! # let keys = KeyRing::dev(b"dev-insecure-master-key-00000000");
//! # let (group_id, query_cursor, query_limit) = (586247096632357_i64, None::<&str>, Some("2"));
//! // Name the collection and everything that decides its rows and order.
//! let cursors = Cursors::of(&keys, &["groupRules".into(), group_id.into()]);
//! let limit = limit_of(query_limit);
//! let after = match query_cursor {
//!     Some(raw) => Some(cursors.decode(raw)?), // Err is the 400 to answer
//!     None => None,
//! };
//! // Ask the database for `rows_to_fetch(limit)` rows after `after`, and
//! // `keep_page(rows, limit)`: the page, and whether more follow.
//! let (has_more, last) = (true, Position::unpinned("2", 658072372831287));
//! let page = cursors.page(limit, has_more, Some(&last));
//! assert_eq!(
//!     page.next_cursor.as_deref(),
//!     Some("eyJmIjoiMVZTMzI1b0xSZVJCIiwidSI6dHJ1ZSwiayI6IjIiLCJpIjo2NTgwNzIzNzI4MzEyODd9.wOoT2r3cBwcCEv96VG86r3")
//! );
//! // Then: `ok_page(items, page, &request_id)`.
//! # Ok::<(), theta_server::problem::Problem>(())
//! ```
//!
//! The key stays text on purpose: the caller casts it on the way into its
//! query (`$2::int`, `$2::timestamptz`) and so owns the type. A timestamp
//! sort key must be selected as `column::text`, so Postgres renders its
//! microseconds; a value that went through a millisecond type drops the rows
//! that share a millisecond with the page boundary.
//!
//! NOT PORTED, because no ported collection needs them yet: `prevCursor`
//! (always `null` here; DM history is the one domain that pages backwards),
//! `packKey`/`unpackKey` (several columns in one key) and
//! `sealKeyPart`/`openKeyPart` (a key part the caller may not read).
//!
//! Held to the original by `tests/paging.rs`, in both directions, against
//! vectors the original computes (`rust/scripts/parity/cursor-vectors.mts`).

use crate::crypto::KeyRing;
use crate::problem::Problem;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Serialize;

/// `DEFAULT_LIMIT`: the page size when the request names none.
pub const DEFAULT_LIMIT: u32 = 20;
/// `MAX_LIMIT`: the largest `?limit=` the query schema admits.
pub const MAX_LIMIT: u32 = 100;

/// `Number.MAX_SAFE_INTEGER`: the largest id the original's blob schema takes.
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;
/// How much of the base64url fingerprint and signature is kept.
const FINGERPRINT_LENGTH: usize = 12;
const MAC_LENGTH: usize = 22;

/// `limitOf`: the request's `?limit=`, or the default. The value has been
/// through the operation's query schema (`wired::Route::accept`), so it is a
/// plain decimal from 1 to [`MAX_LIMIT`]; anything else is the default too.
pub fn limit_of(raw: Option<&str>) -> u32 {
    raw.and_then(|limit| limit.parse().ok())
        .filter(|limit| (1..=MAX_LIMIT).contains(limit))
        .unwrap_or(DEFAULT_LIMIT)
}

/// One of the things a collection is fingerprinted by, rendered as
/// JavaScript's `String(part)` renders it. `Absent` is `null`/`undefined`:
/// a filter the request did not set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part<'a> {
    Text(&'a str),
    Integer(i64),
    Flag(bool),
    Absent,
}

impl<'a> From<&'a str> for Part<'a> {
    fn from(text: &'a str) -> Self {
        Self::Text(text)
    }
}
impl From<i64> for Part<'_> {
    fn from(number: i64) -> Self {
        Self::Integer(number)
    }
}
impl From<bool> for Part<'_> {
    fn from(flag: bool) -> Self {
        Self::Flag(flag)
    }
}
impl<'a, T: Into<Part<'a>>> From<Option<T>> for Part<'a> {
    fn from(part: Option<T>) -> Self {
        part.map_or(Self::Absent, Into::into)
    }
}

/// `CursorPosition`: where one row is in a sorted stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    /// The leading sort flag, `pinned_at IS NULL`; `true` for a collection
    /// that pins nothing.
    pub unpinned: bool,
    /// The sort column's value on that row, as text.
    pub key: String,
    pub id: i64,
}

impl Position {
    /// A row of a collection without pinned rows.
    pub fn unpinned(key: impl Into<String>, id: i64) -> Self {
        Self {
            unpinned: true,
            key: key.into(),
            id,
        }
    }
}

/// The blob, in the key order `encodeCursor` writes.
#[derive(Serialize)]
struct Blob<'a> {
    f: &'a str,
    u: bool,
    k: &'a str,
    i: i64,
}

/// The cursors of ONE collection as one request asked for it: the key and the
/// fingerprint both ends of a cursor must agree on.
pub struct Cursors<'a> {
    keys: &'a KeyRing,
    fingerprint: String,
}

impl<'a> Cursors<'a> {
    /// `cursorFingerprint(...parts)`. Pass the collection's name, its scope,
    /// its sort and EVERY active filter: leaving one out is how a cursor from
    /// one filtered list silently pages another.
    pub fn of(keys: &'a KeyRing, parts: &[Part<'_>]) -> Self {
        let joined = parts
            .iter()
            .map(|part| match part {
                Part::Text(text) => (*text).to_owned(),
                Part::Integer(number) => number.to_string(),
                Part::Flag(flag) => flag.to_string(),
                Part::Absent => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\0");
        let mut fingerprint = keys.cursor_mac(joined.as_bytes());
        fingerprint.truncate(FINGERPRINT_LENGTH);
        Self { keys, fingerprint }
    }

    /// The fingerprint itself: 12 characters, not a secret (it is readable in
    /// every cursor).
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    /// `encodeCursor`.
    pub fn encode(&self, position: &Position) -> String {
        // INFALLIBLE: a struct of strings, a bool and an integer.
        #[allow(clippy::expect_used)]
        let blob = serde_json::to_string(&Blob {
            f: &self.fingerprint,
            u: position.unpinned,
            k: &position.key,
            i: position.id,
        })
        .expect("a cursor blob always serializes");
        let body = URL_SAFE_NO_PAD.encode(blob);
        let mac = self.sign(&body);
        format!("{body}.{mac}")
    }

    /// `decodeCursor`: `?cursor=` to a position, or the one refusal every bad
    /// cursor gets: a broken signature, a broken blob and a cursor from
    /// another collection, scope, sort or filter are all "reload".
    ///
    /// Narrower than the original in one place nobody without the key can
    /// reach: the signed body must be canonical unpadded base64url of UTF-8,
    /// which is all `encode` (and `encodeCursor`) ever writes. Node's decoder
    /// also takes padding and the standard alphabet.
    pub fn decode(&self, raw: &str) -> Result<Position, Problem> {
        self.read(raw).ok_or(Problem::CursorMismatch)
    }

    fn read(&self, raw: &str) -> Option<Position> {
        let (body, mac) = raw.split_once('.')?;
        if body.is_empty() || !constant_time_eq(self.sign(body).as_bytes(), mac.as_bytes()) {
            return None;
        }
        let blob = URL_SAFE_NO_PAD.decode(body).ok()?;
        let blob: serde_json::Value = serde_json::from_slice(&blob).ok()?;
        // `BlobSchema`: an object; keys it does not name are ignored.
        let blob = blob.as_object()?;
        if blob.get("f")?.as_str()? != self.fingerprint {
            return None;
        }
        Some(Position {
            unpinned: blob.get("u")?.as_bool()?,
            key: blob.get("k")?.as_str()?.to_owned(),
            id: positive_safe_integer(blob.get("i")?)?,
        })
    }

    /// `pageInfo` for a forward-only collection, from the one honest source:
    /// a query that asked for `limit + 1` rows and kept `limit` of them.
    /// `last` is the last row KEPT, `None` for an empty page.
    pub fn page(&self, limit: u32, has_more: bool, last: Option<&Position>) -> Page {
        Page {
            next_cursor: last.filter(|_| has_more).map(|last| self.encode(last)),
            prev_cursor: None,
            has_more,
            limit,
        }
    }

    fn sign(&self, body: &str) -> String {
        let mut mac = self.keys.cursor_mac(body.as_bytes());
        mac.truncate(MAC_LENGTH);
        mac
    }
}

/// `timingSafeEqual` after the length check: every byte is compared, so how
/// long it takes says nothing about where two signatures part.
fn constant_time_eq(expected: &[u8], given: &[u8]) -> bool {
    expected.len() == given.len()
        && expected
            .iter()
            .zip(given)
            .fold(0u8, |differs, (a, b)| differs | (a ^ b))
            == 0
}

/// `z.number().int().positive()`: JSON has one number type, so `5.0` and
/// `1e3` are the integers 5 and 1000, and nothing past 2^53 - 1 is one.
fn positive_safe_integer(value: &serde_json::Value) -> Option<i64> {
    let number = value.as_number()?;
    let integer = match number.as_i64() {
        Some(integer) => integer,
        None => {
            let float = number.as_f64()?;
            if float.fract() != 0.0 || float.abs() > MAX_SAFE_INTEGER as f64 {
                return None;
            }
            // In range and whole, so the cast is exact.
            #[allow(clippy::cast_possible_truncation)]
            {
                float as i64
            }
        }
    };
    (1..=MAX_SAFE_INTEGER).contains(&integer).then_some(integer)
}

/// How many rows a page's query asks for: one more than the page, which is
/// how `has_more` is known without a count.
pub fn rows_to_fetch(limit: u32) -> i64 {
    i64::from(limit) + 1
}

/// The rows of a query that asked for [`rows_to_fetch`]: the `limit` that are
/// the page, and whether another row followed them.
pub fn keep_page<T>(mut rows: Vec<T>, limit: u32) -> (Vec<T>, bool) {
    let limit = limit as usize;
    let has_more = rows.len() > limit;
    rows.truncate(limit);
    (rows, has_more)
}

/// The `page` object (`PageSchema`). No total: a count the product shows is a
/// field of the domain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Page {
    /// `None` on the last page.
    #[serde(rename = "nextCursor")]
    pub next_cursor: Option<String>,
    /// Always `None`: see the module comment.
    #[serde(rename = "prevCursor")]
    pub prev_cursor: Option<String>,
    #[serde(rename = "hasMore")]
    pub has_more: bool,
    pub limit: u32,
}

#[derive(Serialize)]
struct Meta<'a> {
    #[serde(rename = "requestId")]
    request_id: &'a str,
}

/// The collection envelope, in the order the original's serializer writes it.
#[derive(Serialize)]
struct Collection<'a, T: Serialize> {
    data: &'a [T],
    page: &'a Page,
    meta: Meta<'a>,
}

/// `okPage(items, page)` then `finishEnvelope`, as the body.
pub fn ok_page_body<T: Serialize>(items: &[T], page: &Page, request_id: &str) -> String {
    // INFALLIBLE for the plain structs a resource is; a `Serialize` that
    // fails is a bug in the resource.
    #[allow(clippy::expect_used)]
    serde_json::to_string(&Collection {
        data: items,
        page,
        meta: Meta { request_id },
    })
    .expect("a collection envelope always serializes")
}

/// A page of a collection: 200.
pub fn ok_page<T: Serialize>(items: &[T], page: &Page, request_id: &str) -> Response {
    // Fastify's exact header value, as `problem::ok` sends it.
    let content_type = HeaderValue::from_static("application/json; charset=utf-8");
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, content_type)],
        ok_page_body(items, page, request_id),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev() -> KeyRing {
        KeyRing::dev(b"dev-insecure-master-key-00000000")
    }

    /// The cursor the recording holds (`s52-rules-first-page-of-two`): the
    /// public group's rules, after its second rule.
    const RECORDED: &str = "eyJmIjoiMVZTMzI1b0xSZVJCIiwidSI6dHJ1ZSwiayI6IjIiLCJpIjo2NTgwNzIzNzI4MzEyODd9.wOoT2r3cBwcCEv96VG86r3";

    #[test]
    fn the_recorded_cursor_both_ways() {
        let keys = dev();
        let rules = Cursors::of(&keys, &["groupRules".into(), 586_247_096_632_357.into()]);
        let position = Position::unpinned("2", 658_072_372_831_287);
        assert_eq!(rules.fingerprint(), "1VS325oLReRB");
        assert_eq!(rules.encode(&position), RECORDED);
        assert_eq!(rules.decode(RECORDED), Ok(position));
    }

    #[test]
    fn another_collections_cursor_is_a_mismatch() {
        let keys = dev();
        for parts in [
            vec!["groupRules".into(), 586_247_096_632_358.into()],
            vec!["sessions".into()],
            vec![],
        ] {
            assert_eq!(
                Cursors::of(&keys, &parts).decode(RECORDED),
                Err(Problem::CursorMismatch),
                "{parts:?}"
            );
        }
    }

    #[test]
    fn a_page_has_a_next_cursor_only_when_there_is_more_after_a_row() {
        let keys = dev();
        let rules = Cursors::of(&keys, &["groupRules".into(), 586_247_096_632_357.into()]);
        let last = Position::unpinned("2", 658_072_372_831_287);
        assert_eq!(
            rules.page(2, true, Some(&last)).next_cursor.as_deref(),
            Some(RECORDED)
        );
        assert_eq!(rules.page(20, false, Some(&last)).next_cursor, None);
        assert_eq!(rules.page(1, true, None).next_cursor, None);
        let page = rules.page(20, false, None);
        assert_eq!(
            ok_page_body(&[1, 2], &page, "req_abc"),
            r#"{"data":[1,2],"page":{"nextCursor":null,"prevCursor":null,"hasMore":false,"limit":20},"meta":{"requestId":"req_abc"}}"#
        );
    }

    #[test]
    fn a_page_is_the_limit_and_one_row_more_says_there_is_more() {
        assert_eq!(rows_to_fetch(2), 3);
        assert_eq!(keep_page(vec![1, 2, 3], 2), (vec![1, 2], true));
        assert_eq!(keep_page(vec![1, 2], 2), (vec![1, 2], false));
        assert_eq!(keep_page(Vec::<i32>::new(), 2), (vec![], false));
    }

    #[test]
    fn the_limit_defaults() {
        assert_eq!(limit_of(None), DEFAULT_LIMIT);
        assert_eq!(limit_of(Some("2")), 2);
        assert_eq!(limit_of(Some("100")), MAX_LIMIT);
        // Not reachable through a wired route, whose query schema refuses them.
        for off in ["0", "101", "", "x", "-1"] {
            assert_eq!(limit_of(Some(off)), DEFAULT_LIMIT, "{off}");
        }
    }

    #[test]
    fn parts_render_as_javascript_strings() {
        let keys = dev();
        let of = |parts: &[Part<'_>]| Cursors::of(&keys, parts).fingerprint().to_owned();
        assert_eq!(of(&[5.into()]), of(&["5".into()]));
        assert_eq!(of(&[true.into()]), of(&["true".into()]));
        assert_eq!(of(&[None::<i64>.into()]), of(&["".into()]));
        assert_eq!(of(&[Some("a").into()]), of(&["a".into()]));
        assert_ne!(of(&["a".into(), "b".into()]), of(&["ab".into()]));
    }
}
