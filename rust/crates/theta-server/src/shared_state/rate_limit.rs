//! The request rate limiter. Ported from `backend/src/http/rate-limit.ts` and
//! the hook of `@fastify/rate-limit` it configures.
//!
//! One ceiling on request volume per caller: the viewer when there is one
//! (`u:<id>`), the client address otherwise (`ip:<address>`), with a second,
//! larger allowance for media bytes (`…|media`). Every counted answer carries
//! `x-ratelimit-limit`, `-remaining` and `-reset`; past the ceiling the answer
//! is a 429 `rateLimited` with `retry-after`.
//!
//! THE COUNTERS ARE NOT HERE. They are rows in Postgres, counted by
//! `shared_state.rate_limit_hit` (`backend/drizzle/0183_shared_state.sql`),
//! which the original calls too when `THETA_SHARED_STATE=postgres`: a request
//! this side answers and one the original answers spend the same allowance
//! (ADR 0006). This module is the part around the counter: which key, which
//! allowance, and what the caller is told.

use crate::Error;
use crate::locale::Locale;
use crate::messages::http::HttpMessage;
use crate::problem::Problem;
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;
use sqlx::PgPool;

/// `RATE_LIMIT_MAX` and `RATE_LIMIT_WINDOW_MS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limiter {
    pub max: u32,
    pub window_ms: i32,
}

/// `MEDIA_BUCKET_FACTOR`: the media allowance is this many times the other.
const MEDIA_BUCKET_FACTOR: u32 = 20;

/// `UNLIMITED_PATHS`: never counted.
const UNLIMITED_PATHS: [&str; 3] = ["/health", "/health/live", "/hooks/livekit"];

/// `isMediaBytesPath`, on the path without its query.
pub fn is_media_bytes_path(path: &str) -> bool {
    let all_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    path.starts_with("/api/v1/media/")
        || path == "/api/v1/link-previews/image"
        || path.starts_with("/api/v1/link-previews/youtube-thumbnail/")
        // /^\/api\/v1\/news\/sources\/[^/]+\/icon$/
        || path
            .strip_prefix("/api/v1/news/sources/")
            .and_then(|rest| rest.strip_suffix("/icon"))
            .is_some_and(|source| !source.is_empty() && !source.contains('/'))
        // /^\/api\/v1\/news\/\d+\/image$/
        || path
            .strip_prefix("/api/v1/news/")
            .and_then(|rest| rest.strip_suffix("/image"))
            .is_some_and(all_digits)
}

/// Who a request is counted as: the viewer, or the client address for
/// anonymous traffic (`request.ip`, `client_ip::client_ip`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    Viewer(i64),
    Address(String),
}

/// `keyGenerator`.
pub fn key(who: &Who, path: &str) -> String {
    let who = match who {
        Who::Viewer(id) => format!("u:{id}"),
        Who::Address(address) => format!("ip:{address}"),
    };
    if is_media_bytes_path(path) {
        format!("{who}|media")
    } else {
        who
    }
}

/// What the limiter said about one request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    key: String,
    limit: u32,
    hits: u32,
    ttl_ms: u32,
}

impl Limiter {
    /// The allowance of the bucket `path` is counted in: `max`.
    fn allowance(&self, path: &str) -> u32 {
        if is_media_bytes_path(path) {
            self.max.saturating_mul(MEDIA_BUCKET_FACTOR)
        } else {
            self.max
        }
    }

    /// Count this request. `None` for a path that is never counted.
    pub async fn count(
        &self,
        pool: &PgPool,
        who: &Who,
        path: &str,
    ) -> Result<Option<Verdict>, Error> {
        if UNLIMITED_PATHS.contains(&path) {
            return Ok(None);
        }
        let key = key(who, path);
        let (hits, ttl_ms): (i32, i32) =
            sqlx::query_as("select hits, ttl_ms from shared_state.rate_limit_hit($1, $2)")
                .bind(&key)
                .bind(self.window_ms)
                .fetch_one(pool)
                .await?;
        Ok(Some(Verdict {
            key,
            limit: self.allowance(path),
            hits: u32::try_from(hits).unwrap_or(0),
            ttl_ms: u32::try_from(ttl_ms).unwrap_or(0),
        }))
    }

    /// Give a counted request back: this side counted it and then left the
    /// answer to the original, which counts it again.
    pub async fn refund(&self, pool: &PgPool, verdict: &Verdict) -> Result<(), Error> {
        sqlx::query("select hits from shared_state.rate_limit_refund($1, $2)")
            .bind(&verdict.key)
            .bind(self.window_ms)
            .execute(pool)
            .await?;
        Ok(())
    }
}

impl Verdict {
    /// `current > max`: the request that reaches the ceiling is still served.
    pub fn refused(&self) -> bool {
        self.hits > self.limit
    }

    /// `ttlInSeconds`: `Math.ceil(ttl / 1000)`.
    fn reset_seconds(&self) -> u32 {
        self.ttl_ms.div_ceil(1000)
    }

    /// The three headers every counted answer carries.
    pub fn stamp(&self, headers: &mut HeaderMap) {
        let remaining = self.limit.saturating_sub(self.hits);
        headers.insert("x-ratelimit-limit", HeaderValue::from(self.limit));
        headers.insert("x-ratelimit-remaining", HeaderValue::from(remaining));
        headers.insert("x-ratelimit-reset", HeaderValue::from(self.reset_seconds()));
    }

    /// The refusal: `rateLimitedError`, as the error handler writes it. The
    /// body's seconds are at least 1 (`Math.max(1, …)`); the headers' are not
    /// clamped.
    pub fn refusal(&self, locale: Locale, request_id: &str) -> Response {
        let seconds = u64::from(self.reset_seconds().max(1));
        let mut response = Problem::RateLimited
            .detail()
            .with_message(HttpMessage::TooManyRequests { seconds })
            .with_retry_after(seconds)
            .into_response(locale, request_id);
        let headers = response.headers_mut();
        self.stamp(headers);
        headers.insert(header::RETRY_AFTER, HeaderValue::from(self.reset_seconds()));
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_bytes_paths_are_the_originals() {
        // backend/test/media-matrix.test.ts pins the same list.
        for path in [
            "/api/v1/media/1",
            "/api/v1/media/letter-avatars/M/48.png",
            "/api/v1/link-previews/image",
            "/api/v1/link-previews/youtube-thumbnail/aaaaaaaaaaa",
            "/api/v1/news/sources/dr/icon",
            "/api/v1/news/42/image",
        ] {
            assert!(is_media_bytes_path(path), "{path}");
        }
        for path in [
            "/api/v1/media",
            "/api/v1/link-previews",
            "/api/v1/link-previews/image/x",
            "/api/v1/news/sources//icon",
            "/api/v1/news/sources/a/b/icon",
            "/api/v1/news/x1/image",
            "/api/v1/news//image",
            "/api/v1/groups/1/documents/folders",
            "/x/api/v1/media/1",
        ] {
            assert!(!is_media_bytes_path(path), "{path}");
        }
    }

    #[test]
    fn keyed_on_the_viewer_then_the_address_with_a_bucket_for_media() {
        let address = |a: &str| Who::Address(a.to_owned());
        assert_eq!(key(&Who::Viewer(7), "/api/v1/me"), "u:7");
        assert_eq!(key(&address("203.0.113.9"), "/api/v1/me"), "ip:203.0.113.9");
        assert_eq!(key(&Who::Viewer(7), "/api/v1/media/1"), "u:7|media");
        assert_eq!(key(&address("::1"), "/api/v1/media/1"), "ip:::1|media");
    }

    fn verdict(limit: u32, hits: u32, ttl_ms: u32) -> Verdict {
        Verdict {
            key: "u:1".into(),
            limit,
            hits,
            ttl_ms,
        }
    }

    fn header(headers: &HeaderMap, name: &str) -> String {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("<none>")
            .to_owned()
    }

    #[test]
    fn the_headers_of_a_counted_answer() {
        let mut headers = HeaderMap::new();
        verdict(300, 1, 60_000).stamp(&mut headers);
        assert_eq!(header(&headers, "x-ratelimit-limit"), "300");
        assert_eq!(header(&headers, "x-ratelimit-remaining"), "299");
        assert_eq!(header(&headers, "x-ratelimit-reset"), "60");
        assert_eq!(header(&headers, "retry-after"), "<none>");

        let mut headers = HeaderMap::new();
        verdict(300, 300, 59_001).stamp(&mut headers);
        assert_eq!(header(&headers, "x-ratelimit-remaining"), "0");
        assert_eq!(header(&headers, "x-ratelimit-reset"), "60", "rounded up");
        assert!(!verdict(300, 300, 1).refused(), "the 300th is served");
        assert!(verdict(300, 301, 1).refused());
    }

    async fn body(response: Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 16)
            .await
            .expect("a body");
        String::from_utf8(bytes.to_vec()).expect("UTF-8")
    }

    /// The original, RATE_LIMIT_MAX=2, third request (taken from a running
    /// original, see the PR for #9): status, headers and body.
    #[tokio::test]
    async fn the_refusal_is_the_originals_429() {
        let response = verdict(2, 3, 59_200).refusal(Locale::Da, "req_x");
        assert_eq!(response.status(), 429);
        let headers = response.headers();
        assert_eq!(header(headers, "x-ratelimit-limit"), "2");
        assert_eq!(header(headers, "x-ratelimit-remaining"), "0");
        assert_eq!(header(headers, "x-ratelimit-reset"), "60");
        assert_eq!(header(headers, "retry-after"), "60");
        assert_eq!(
            header(headers, "content-type"),
            "application/json; charset=utf-8"
        );
        assert_eq!(
            body(response).await,
            r#"{"error":{"code":"rateLimited","message":"For mange forespørgsler. Prøv igen om 60 sekunder.","fields":null,"retryAfter":60},"meta":{"requestId":"req_x"}}"#
        );
    }

    #[tokio::test]
    async fn a_window_about_to_end_still_says_one_second_in_the_body() {
        let response = verdict(2, 3, 0).refusal(Locale::En, "req_x");
        assert_eq!(header(response.headers(), "retry-after"), "0");
        assert_eq!(
            body(response).await,
            r#"{"error":{"code":"rateLimited","message":"Too many requests. Try again in 1 seconds.","fields":null,"retryAfter":1},"meta":{"requestId":"req_x"}}"#
        );
    }
}
