//! Finding groups: `GET /api/v1/group-count`, and the original's reading of a
//! search word. From `backend/src/routes/v1/groups.ts` (this one route and
//! `resolveParentFilter`), `countListedGroups`, `facetConditions`,
//! `groupSearchMatch` and `searchTerms` in `backend/src/data/groups.ts`,
//! `backend/src/modules/groups/place-search.ts` and
//! `backend/src/modules/discovery/tsquery.ts`.
//!
//! THE FIRST `public` ROUTE: there is no guard, and nobody is refused. What
//! keeps a secret group out of the number is the LISTED rule in the count's
//! own WHERE clause (`groups::group_listed`), as the viewer and under RLS: a
//! secret group counts for someone in it and for nobody else. Platform staff
//! are not an arm of the rule.
//!
//! The steps are the original's, each in its own transaction as there:
//!   1. resolve the session (as the anonymous viewer) and count the request
//!      against the caller's allowance: `request::answer`, before this
//!      handler, for every wired route;
//!   2. `?parent=`: the literal `none`, or a group ref resolved under the
//!      PAGE rule as the viewer. A parent the viewer may not open filters to
//!      NOTHING instead of answering 404: "no sub-groups of a group you
//!      cannot see" is true, and the same answer an unknown id gets;
//!   3. the count, as the viewer.
//!
//! NOT PORTED, on purpose: the original keeps each answer for a minute
//! (`location-facet-cache.ts`) and reads it from the cached `/group-locations`
//! facet when it has one. Its writes clear that cache in the original's
//! process, which this side cannot see, so a copy here would be wrong after
//! every group write. This side counts every time: its number is never older
//! than the original's, and may be up to a minute ahead of a facet the
//! original still holds.
//!
//! A search word reaches this handler only when the front door could read it
//! without decoding (`wired::query` leaves an escape or a `+` to the
//! original), so a word a client escapes (a space, a quote, a Danish letter
//! from a browser) is still answered there. A word sent as raw UTF-8 does
//! reach it, and the original reads those bytes as UTF-8 too. The parsing
//! below is the original's for any word, and is tested with those.

use std::sync::LazyLock;

use crate::db::ViewerTx;
use crate::groups::{group_listed, js_trim, load_access, parse_group_ref};
use crate::locale::{Locale, Localized};
use crate::problem::{Problem, ProblemField, ok};
use crate::request::Caller;
use crate::{AppState, Error};
use axum::response::Response;
use fancy_regex::Regex;
use serde::Serialize;

// THE SEARCH WORD

/// A letter or a digit as the original's `/[\p{L}\p{N}]/u` reads one: the
/// Unicode general categories, not `char::is_alphanumeric` (which also takes
/// the combining marks that are `Alphabetic`).
fn is_word_char(c: char) -> bool {
    // INFALLIBLE: a constant pattern; one that did not compile would fail
    // every test in this module.
    #[allow(clippy::expect_used)]
    static WORD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]").expect("the word pattern compiles"));
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    let mut utf8 = [0; 4];
    // A character class cannot run into the backtrack limit, the one way a
    // match fails.
    WORD.is_match(c.encode_utf8(&mut utf8)).unwrap_or(false)
}

/// The pieces of `text` between anything that is not a letter or a digit.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| !is_word_char(c))
        .filter(|word| !word.is_empty())
}

/// `toPrefixTsQuery`: what a person typed as a `tsquery` of prefix terms
/// joined with `&`, or `None` when nothing in it is a word. The pieces cannot
/// hold a tsquery metacharacter, which is what makes the result safe to bind.
///
/// No ported route calls it yet: the group count matches by `ILIKE` and `~*`
/// ([`GroupSearch`]). It is here because this is where the search word is
/// read; the search route brings its caller.
pub fn to_prefix_ts_query(term: &str) -> Option<String> {
    let lowered = term.to_lowercase();
    let terms: Vec<String> = words(&lowered).map(|word| format!("{word}:*")).collect();
    (!terms.is_empty()).then(|| terms.join(" & "))
}

/// `escapeLike`: the wildcards of a typed `ILIKE` pattern, escaped, so "50%"
/// is not "50<anything>".
pub fn escape_like(term: &str) -> String {
    let mut escaped = String::with_capacity(term.len());
    for c in term.chars() {
        if matches!(c, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

/// The characters the original escapes before `~*`: `/[.*+?^${}()|[\]\\]/g`.
fn escape_regex(term: &str) -> String {
    let mut escaped = String::with_capacity(term.len());
    for c in term.chars() {
        if ".*+?^${}()|[]\\".contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

/// A line terminator, which a JavaScript `.` does not match.
fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// JavaScript's `\s`: Unicode White_Space plus U+FEFF, minus U+0085.
fn is_js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// One place of `place-names.json`: its `baseLocation` token, the code after
/// the colon, and its name as words, each with a space before it.
struct Place {
    token: String,
    code: String,
    words: String,
}

/// `place-names.json`, the file the original reads, compiled in.
static PLACES: LazyLock<Vec<Place>> = LazyLock::new(|| {
    // INFALLIBLE: the file is compiled in, and `the_places_a_term_names`
    // fails if it is not a map of token to name.
    #[allow(clippy::expect_used)]
    let names: std::collections::BTreeMap<String, String> = serde_json::from_str(include_str!(
        "../../../../backend/src/modules/groups/place-names.json"
    ))
    .expect("place-names.json is a map of token to name");
    names
        .into_iter()
        .map(|(token, name)| Place {
            code: token.split(':').nth(1).unwrap_or_default().to_owned(),
            words: words(&name.to_lowercase()).fold(String::new(), |all, word| all + " " + word),
            token,
        })
        .collect()
});

/// `placeTokensMatching`: the `baseLocation` tokens whose place the term
/// names. Digits are the start of a postnummer; anything else is the start of
/// a word in a place's name, and the labels a place is shown with find it
/// too ("9000 Aalborg", "Aalborg Kommune").
pub fn place_tokens_matching(term: &str) -> Vec<String> {
    let q = js_trim(term).to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let digits = q.bytes().take_while(u8::is_ascii_digit).count();
    if digits == q.len() {
        return places_where("", Some("postnummer:"), Some(&q));
    }
    // /^(\d+)\s+(.+)$/
    if digits > 0 {
        let name = q[digits..].trim_start_matches(is_js_space);
        if name.len() < q.len() - digits && !name.contains(is_line_terminator) {
            return named(name, Some("postnummer:"), Some(&q[..digits]));
        }
    }
    // /^(.+?)\s+kommune$/
    if let Some(before) = q.strip_suffix("kommune") {
        let name = before.trim_end_matches(is_js_space);
        if name.len() < before.len() && !name.is_empty() && !name.contains(is_line_terminator) {
            return named(name, Some("kommune:"), None);
        }
    }
    named(&q, None, None)
}

/// `named`: a WORD of the place's name starts with the term. Only separators
/// in the term: no word to start a place's word with.
fn named(term: &str, kind: Option<&str>, code: Option<&str>) -> Vec<String> {
    let needle = words(term).fold(String::new(), |all, word| all + " " + word);
    if needle.is_empty() {
        return Vec::new();
    }
    places_where(&needle, kind, code)
}

/// The places of `kind` whose code starts with `code` and whose words hold
/// `needle` (a space, then the term's words; empty for any name).
fn places_where(needle: &str, kind: Option<&str>, code: Option<&str>) -> Vec<String> {
    PLACES
        .iter()
        .filter(|place| {
            kind.is_none_or(|kind| place.token.starts_with(kind))
                && code.is_none_or(|code| place.code.starts_with(code))
                && place.words.contains(needle)
        })
        .map(|place| place.token.clone())
        .collect()
}

/// `groupSearchMatch`, read from the term: what a group has to match, any one
/// of them. With none (a term of separators only) nothing matches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupSearch {
    /// `name ILIKE`: the name contains the term (three characters or more).
    pub name_contains: Option<String>,
    /// `name ~*`: a word in the name starts with the term (a shorter term).
    pub name_word_start: Option<String>,
    /// `description ~*`: a word in the description starts with the term.
    pub description_word_start: Option<String>,
    /// `base_location IN`: the places whose name the term starts a word of.
    pub places: Vec<String>,
}

impl GroupSearch {
    pub fn of(term: &str) -> Self {
        // A word starts with a letter or a digit: "#strik" looks for words
        // that start "strik".
        let lead = term.trim_start_matches(|c| !is_word_char(c));
        let word_start = (!lead.is_empty()).then(|| format!("\\m{}", escape_regex(lead)));
        // `term.length >= 3` counts UTF-16 code units.
        let name_contains =
            (term.encode_utf16().count() >= 3).then(|| format!("%{}%", escape_like(term)));
        Self {
            name_word_start: if name_contains.is_some() {
                None
            } else {
                word_start.clone()
            },
            name_contains,
            description_word_start: word_start,
            places: place_tokens_matching(term),
        }
    }
}

// THE COUNT

/// `?parent=`, resolved: `undefined`, `null` or a group id in the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parent {
    /// No filter: groups at every level.
    Any,
    /// `parent=none`: top-level groups only.
    TopLevel,
    /// The sub-groups of this group.
    Of(i64),
    /// A ref that names no group this viewer may open: the parent of
    /// nothing. The original filters on `-1`, an id no group has.
    Nothing,
}

/// Which groups to count, beyond the listed rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupFilter {
    pub parent: Parent,
    /// The search word as typed; blank is no search.
    pub q: Option<String>,
    /// "Kun offentlige": public privacy, whether or not joining needs approval.
    pub public_only: bool,
}

/// `GroupCount` on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct GroupCount {
    pub total: i32,
    /// Of `total`, the groups with no place: the ones a map cannot show.
    #[serde(rename = "withoutLocation")]
    pub without_location: i32,
}

/// A value bound after the viewer (`$1`), in the order the statement names it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Bind {
    Id(i64),
    Text(String),
    Texts(Vec<String>),
}

/// `facetConditions` as one statement: the listed rule with the viewer as
/// `$1`, then only the conditions the filter asks for. `NULLIF` because the
/// column is nullable AND holds empty strings: both are "no place".
fn count_sql(filter: &GroupFilter) -> (String, Vec<Bind>) {
    let mut binds = Vec::new();
    let mut bind = |value: Bind| {
        binds.push(value);
        format!("${}", binds.len() + 1)
    };
    let mut conditions = vec![
        "groups.deleted_at IS NULL".to_owned(),
        group_listed("groups.id"),
    ];
    if filter.public_only {
        conditions.push("groups.privacy_level = 'public_group'".to_owned());
    }
    match filter.parent {
        Parent::Any => {}
        Parent::TopLevel => conditions.push("groups.parent_id IS NULL".to_owned()),
        Parent::Of(id) => conditions.push(format!("groups.parent_id = {}", bind(Bind::Id(id)))),
        Parent::Nothing => conditions.push("false".to_owned()),
    }
    if let Some(term) = filter.q.as_deref().map(js_trim).filter(|q| !q.is_empty()) {
        let search = GroupSearch::of(term);
        let mut matches = Vec::new();
        if let Some(pattern) = search.name_contains {
            matches.push(format!("groups.name ILIKE {}", bind(Bind::Text(pattern))));
        }
        if let Some(pattern) = search.name_word_start {
            matches.push(format!("groups.name ~* {}", bind(Bind::Text(pattern))));
        }
        if let Some(pattern) = search.description_word_start {
            matches.push(format!(
                "groups.description ~* {}",
                bind(Bind::Text(pattern))
            ));
        }
        if !search.places.is_empty() {
            matches.push(format!(
                "groups.base_location = ANY({})",
                bind(Bind::Texts(search.places))
            ));
        }
        conditions.push(if matches.is_empty() {
            "false".to_owned()
        } else {
            format!("({})", matches.join(" OR "))
        });
    }
    let sql = format!(
        r#"
    SELECT count(*)::int AS total,
           (count(*) FILTER (WHERE NULLIF(groups.base_location, '') IS NULL))::int AS without_location
      FROM groups
     WHERE {}"#,
        conditions.join("\n       AND ")
    );
    (sql, binds)
}

/// `countListedGroups`, without its cache (see the module comment).
pub async fn count_listed_groups(
    tx: &mut ViewerTx,
    filter: &GroupFilter,
) -> Result<GroupCount, Error> {
    let viewer = tx.viewer();
    let (sql, binds) = count_sql(filter);
    let mut query = sqlx::query_as(&sql).bind(viewer);
    for value in binds {
        query = match value {
            Bind::Id(id) => query.bind(id),
            Bind::Text(text) => query.bind(text),
            Bind::Texts(texts) => query.bind(texts),
        };
    }
    Ok(query.fetch_one(tx.conn()).await?)
}

/// `resolveParentFilter`. `None` is a ref that cannot name a group (`0`, a
/// number past the safe integers, more than 200 characters), which the
/// original refuses; a ref that names nothing this viewer may open is the
/// parent of nothing.
async fn resolve_parent(
    state: &AppState,
    viewer: Option<i64>,
    parent: Option<&str>,
) -> Result<Option<Parent>, Error> {
    let Some(raw) = parent else {
        return Ok(Some(Parent::Any));
    };
    if raw == "none" {
        return Ok(Some(Parent::TopLevel));
    }
    let Some(group) = parse_group_ref(raw) else {
        return Ok(None);
    };
    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let access = load_access(&mut tx, &group).await?;
    tx.commit().await?;
    Ok(Some(access.map_or(Parent::Nothing, |access| {
        Parent::Of(access.group_id)
    })))
}

/// `unknownGroup` of `backend/src/messages/groups.ts`: the one sentence of
/// that table this route says.
#[derive(Clone, Copy, Debug)]
struct UnknownGroup;

impl Localized for UnknownGroup {
    fn render(&self, locale: Locale) -> String {
        locale
            .pick([
                "Ukendt gruppe.",
                "Unknown group.",
                "Eqimattatq ilisimaneqanngitsoq.",
            ])
            .to_owned()
    }
}

/// The whole operation. `q`, `parent` and `public` are the query parameters
/// as the request wrote them, already through the operation's query schema:
/// `q` is 1 to 100 characters and `public`, when present, is `true`.
///
/// The original TRIMS `q` before it measures it (`z.string().trim().min(1)`),
/// which the published schema does not say: a `q` of whitespace alone (raw
/// U+00A0, the one kind a URL carries unescaped) is its `400`, in its words,
/// so that request is handed back to it.
pub async fn get_group_count(
    state: &AppState,
    caller: Caller,
    q: Option<&str>,
    parent: Option<&str>,
    public_only: bool,
) -> Result<Response, Error> {
    if q.is_some_and(|q| js_trim(q).is_empty()) {
        return Err(Error::Unported("a search word of whitespace alone"));
    }
    let viewer = caller.viewer();

    let Some(parent) = resolve_parent(state, viewer, parent).await? else {
        return Ok(Problem::ValidationFailed
            .detail()
            .with_field(
                ProblemField::new("parent", Problem::ValidationFailed).with_message(UnknownGroup),
            )
            .into_response(caller.locale, &caller.request_id));
    };
    let filter = GroupFilter {
        parent,
        q: q.map(str::to_owned),
        public_only,
    };
    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let count = count_listed_groups(&mut tx, &filter).await?;
    tx.commit().await?;
    Ok(ok(count, &caller.request_id))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_typed_word_as_a_prefix_tsquery() {
        let q = |term| to_prefix_ts_query(term);
        assert_eq!(q("nabo"), Some("nabo:*".into()));
        assert_eq!(q("Nabo Hjælp"), Some("nabo:* & hjælp:*".into()));
        // Quotes and tsquery operators are separators, never syntax.
        assert_eq!(
            q(r#""have klub" & !fest | (a:*) <-> b"#),
            Some("have:* & klub:* & fest:* & a:* & b:*".into())
        );
        assert_eq!(q("o'brien"), Some("o:* & brien:*".into()));
        assert_eq!(q("ØSTERBRO-å_æ"), Some("østerbro:* & å:* & æ:*".into()));
        assert_eq!(q("2100 Kbh"), Some("2100:* & kbh:*".into()));
        assert_eq!(q(""), None);
        assert_eq!(q("   "), None);
        assert_eq!(q("&|!():*"), None);
        // A combining mark is not a letter (`\p{L}`): it separates.
        assert_eq!(q("e\u{301}t"), Some("e:* & t:*".into()));
    }

    #[test]
    fn like_wildcards_are_escaped() {
        assert_eq!(escape_like("50%"), r"50\%");
        assert_eq!(escape_like("a_b"), r"a\_b");
        assert_eq!(escape_like(r"a\b"), r"a\\b");
        assert_eq!(escape_like("østerbro"), "østerbro");
        assert_eq!(escape_like(""), "");
    }

    #[test]
    fn what_a_group_has_to_match() {
        // Three characters or more: the name contains it.
        assert_eq!(
            GroupSearch::of("have"),
            GroupSearch {
                name_contains: Some("%have%".into()),
                name_word_start: None,
                description_word_start: Some(r"\mhave".into()),
                places: vec![],
            }
        );
        // Shorter: a word of the name starts with it.
        let short = GroupSearch::of("ha");
        assert_eq!(short.name_contains, None);
        assert_eq!(short.name_word_start.as_deref(), Some(r"\mha"));
        assert_eq!(short.description_word_start.as_deref(), Some(r"\mha"));
        // Danish letters: "ø" is one UTF-16 unit, so "øs" is short.
        assert_eq!(GroupSearch::of("øs").name_contains, None);
        assert_eq!(
            GroupSearch::of("øst").name_contains.as_deref(),
            Some("%øst%")
        );
        // An astral character is two units: one emoji and a letter is three.
        assert!(GroupSearch::of("😀a").name_contains.is_some());
        // Quotes and operators mean what was typed.
        let quoted = GroupSearch::of(r#""have""#);
        assert_eq!(quoted.name_contains.as_deref(), Some(r#"%"have"%"#));
        assert_eq!(quoted.description_word_start.as_deref(), Some(r#"\mhave""#));
        let operators = GroupSearch::of("a|b.*(c)");
        assert_eq!(operators.name_contains.as_deref(), Some("%a|b.*(c)%"));
        assert_eq!(
            operators.description_word_start.as_deref(),
            Some(r"\ma\|b\.\*\(c\)")
        );
        let wild = GroupSearch::of(r"100%_\");
        assert_eq!(wild.name_contains.as_deref(), Some(r"%100\%\_\\%"));
        assert_eq!(wild.description_word_start.as_deref(), Some(r"\m100%_\\"));
        // The leading separators go before the word start; the ILIKE keeps them.
        let tagged = GroupSearch::of("#strik");
        assert_eq!(tagged.name_contains.as_deref(), Some("%#strik%"));
        assert_eq!(tagged.description_word_start.as_deref(), Some(r"\mstrik"));
        // Only separators: nothing to match with.
        assert_eq!(GroupSearch::of("."), GroupSearch::default());
        assert_eq!(GroupSearch::of("-"), GroupSearch::default());
        // Three of them: the name may still contain them.
        let dots = GroupSearch::of("...");
        assert_eq!(dots.name_contains.as_deref(), Some("%...%"));
        assert_eq!(dots.description_word_start, None);
    }

    #[test]
    fn the_places_a_term_names() {
        let places = |term| place_tokens_matching(term);
        assert!(places("").is_empty() && places("   ").is_empty());
        assert!(places(".").is_empty() && places("-").is_empty());
        // Digits: the start of a postnummer, and only that.
        let nine = places("9000");
        assert_eq!(nine, vec!["postnummer:9000"]);
        let ninety = places("92");
        assert!(ninety.len() > 1 && ninety.iter().all(|t| t.starts_with("postnummer:92")));
        // A name: a kommune and its postnumre, not the region.
        let aalborg = places("Aalborg");
        assert!(aalborg.contains(&"kommune:0851".to_owned()));
        assert!(aalborg.contains(&"postnummer:9000".to_owned()));
        assert!(!aalborg.iter().any(|t| t.starts_with("region:")));
        // A word of the name starts with it, not "contains".
        assert!(places("nord").contains(&"region:1081".to_owned()));
        assert!(!places("ordjylland").contains(&"region:1081".to_owned()));
        // The labels a place is shown with.
        assert_eq!(places("9000 Aalborg"), vec!["postnummer:9000"]);
        assert!(
            places("9 aalborg")
                .iter()
                .all(|t| t.starts_with("postnummer:9"))
        );
        assert_eq!(places("Aalborg Kommune"), vec!["kommune:0851"]);
        assert_eq!(places("  københavn  kommune "), vec!["kommune:0101"]);
        // The bare word is a name like any other, and no place has it.
        assert!(places("kommune").is_empty());
        // Danish letters, case-blind.
        assert!(places("KØBENHAVN").contains(&"kommune:0101".to_owned()));
        assert!(places("ærø").iter().any(|t| t.starts_with("kommune:")));
        // Every place has a code and words.
        assert!(PLACES.len() > 1000);
        assert!(
            PLACES
                .iter()
                .all(|p| !p.code.is_empty() && p.words.starts_with(' '))
        );
    }

    #[test]
    fn the_statement_holds_only_what_the_filter_asks_for() {
        let filter = |parent, q: Option<&str>, public_only| GroupFilter {
            parent,
            q: q.map(str::to_owned),
            public_only,
        };
        let (plain, binds) = count_sql(&filter(Parent::Any, None, false));
        assert!(binds.is_empty());
        assert!(plain.contains("groups.deleted_at IS NULL"));
        // The listed rule, composed in `groups.rs`: no staff arm.
        assert!(plain.contains(&group_listed("groups.id")));
        assert!(plain.contains("g.privacy_level <> 'secret_group'"));
        assert!(!plain.contains("su.admin") && !plain.contains("app_is_staff"));
        assert!(!plain.contains("groups.parent_id"));
        assert!(!plain.contains("= 'public_group'") && !plain.contains("ILIKE"));

        let (top, binds) = count_sql(&filter(Parent::TopLevel, None, true));
        assert!(binds.is_empty());
        assert!(top.contains("groups.parent_id IS NULL"));
        assert!(top.contains("groups.privacy_level = 'public_group'"));

        let (all, binds) = count_sql(&filter(Parent::Of(7), Some("Aalborg"), false));
        assert!(all.contains("groups.parent_id = $2"));
        assert!(all.contains(
            "(groups.name ILIKE $3 OR groups.description ~* $4 OR groups.base_location = ANY($5))"
        ));
        assert_eq!(binds[0], Bind::Id(7));
        assert_eq!(binds[1], Bind::Text("%Aalborg%".into()));
        assert_eq!(binds[2], Bind::Text(r"\mAalborg".into()));
        assert!(
            matches!(&binds[3], Bind::Texts(places) if places.contains(&"kommune:0851".into()))
        );

        // A blank search is no search; separators only match nothing.
        for blank in ["", "   "] {
            assert_eq!(count_sql(&filter(Parent::Any, Some(blank), false)).0, plain);
        }
        let (nothing, binds) = count_sql(&filter(Parent::Any, Some("."), false));
        assert!(binds.is_empty() && nothing.ends_with("AND false"));
        // A parent the viewer may not open: no id is bound at all.
        let (closed, binds) = count_sql(&filter(Parent::Nothing, None, false));
        assert!(binds.is_empty() && closed.ends_with("AND false"));
        // Trimmed as the original trims it.
        assert_eq!(
            count_sql(&filter(Parent::Any, Some("  have "), false)),
            count_sql(&filter(Parent::Any, Some("have"), false))
        );
    }

    #[test]
    fn the_count_on_the_wire() {
        let count = GroupCount {
            total: 9,
            without_location: 4,
        };
        assert_eq!(
            serde_json::to_string(&count).unwrap(),
            r#"{"total":9,"withoutLocation":4}"#
        );
    }
}
