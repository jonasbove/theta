//! Glue from the front door to `theta-server`: one arm per wired route.
//!
//! A handler that returns an error (the database is away, a row it cannot
//! decode) does not answer 500 here: the request goes to the original, which
//! either answers it or fails in the original's own way.

use std::collections::HashMap;

use axum::extract::Request;
use axum::response::Response;

use crate::port;

/// Fastify's `maxParamLength` default: a longer path parameter is a 414 from
/// the router, before any handler.
const MAX_PARAM_LENGTH: usize = 100;

/// `route` is the route as wired, `params` its path parameters,
/// percent-decoded by the generated router.
///
/// Routes are wired WITHOUT a method (`/path`, any method) and the method is
/// matched here: axum adds an `Allow` header to a method router's fallback,
/// which the original does not send.
///
/// What the port answers itself is the handler's own territory: a request the
/// original's ROUTER or SCHEMA VALIDATION answers before its handler runs
/// (an over-long or empty parameter, an unknown query parameter, a
/// percent-escape decoded under find-my-way's rules) goes to the original.
/// Each of these was a replay mismatch first.
pub async fn handle(route: &str, params: HashMap<String, String>, req: Request) -> Response {
    let key = format!("{} {route}", req.method());
    let result = match key.as_str() {
        "GET /api/v1/groups/{ref}/documents/folders" => {
            let group = params.get("ref").map(String::as_str).unwrap_or_default();
            if let Some(why) = left_to_the_original(&req, &[group]) {
                return port::to_original(why, req).await;
            }
            theta_server::documents::get_folders(port::state(), req.headers(), group).await
        }
        _ => return port::to_original("method not ported", req).await,
    };
    match result {
        Ok(response) => response,
        Err(error) => port::to_original(&error.to_string(), req).await,
    }
}

/// For a route whose schema declares NO query parameters (Zod `strictObject`:
/// any key is a 400) and string path parameters with `min(1)`.
///
/// Two of these were found by review, not by replay, because the snapshot has
/// no row that exercises them: the legacy-id shim (a `preValidation` hook that
/// rewrites a path id of 1 to 14 digits to the id it had before the
/// migration, `backend/src/http/legacy-ids.ts`), and credential headers with
/// bytes outside ASCII, which Node reads as latin1 and this side cannot read
/// as a string at all.
fn left_to_the_original(req: &Request, params: &[&str]) -> Option<&'static str> {
    for name in [
        axum::http::header::AUTHORIZATION,
        axum::http::header::COOKIE,
    ] {
        if req
            .headers()
            .get_all(name)
            .iter()
            .any(|value| value.to_str().is_err())
        {
            return Some("credential header with non-ASCII bytes");
        }
    }
    if params
        .iter()
        .any(|p| (1..=14).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Some("a short numeric id may be a legacy id");
    }
    // With an allow-list configured the original registers CORS, which adds
    // headers to any request that carries `Origin`. The recording runs with
    // the list empty, so that is unproven here: leave it to the original.
    if req.headers().contains_key(axum::http::header::ORIGIN)
        && std::env::var("CORS_ORIGINS").is_ok_and(|list| !list.trim().is_empty())
    {
        return Some("Origin header while CORS is configured");
    }
    if req.uri().path().contains('%') {
        return Some("percent-escape in the path");
    }
    if req.uri().query().is_some_and(|q| !q.is_empty()) {
        return Some("query string on a route that declares none");
    }
    if params.iter().any(|p| p.is_empty()) {
        return Some("empty path parameter");
    }
    if params.iter().any(|p| p.len() > MAX_PARAM_LENGTH) {
        return Some("path parameter over maxParamLength");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    fn declined(uri: &str, params: &[&str]) -> Option<&'static str> {
        let req = Request::builder()
            .uri(uri)
            .body(Body::empty())
            .expect("a request");
        left_to_the_original(&req, params)
    }

    #[test]
    fn the_handlers_own_territory() {
        let id = "760154783278244";
        assert_eq!(
            declined("/api/v1/groups/760154783278244/documents/folders", &[id]),
            None
        );
        assert_eq!(
            declined("/api/v1/groups/a-slug/documents/folders?", &["a-slug"]),
            None
        );
        assert_eq!(declined("/x", &[&"a".repeat(MAX_PARAM_LENGTH)]), None);
    }

    #[test]
    fn what_the_original_answers_before_its_handler() {
        assert!(declined("/api/v1/groups/%C3%B8/documents/folders", &["ø"]).is_some());
        assert!(declined("/api/v1/groups/a/documents/folders?limit=1", &["a"]).is_some());
        assert!(declined("/api/v1/groups//documents/folders", &[""]).is_some());
        assert!(declined("/x", &[&"a".repeat(MAX_PARAM_LENGTH + 1)]).is_some());
        // 1 to 14 digits: the legacy-id shim's range.
        assert!(declined("/x", &["42"]).is_some());
        assert!(declined("/x", &["12345678901234"]).is_some());
        let latin1 = axum::http::HeaderValue::from_bytes(b"a=\xe9; _t=k1.x").expect("a header");
        let req = Request::builder()
            .uri("/x")
            .header("cookie", latin1)
            .body(Body::empty())
            .expect("a request");
        assert!(left_to_the_original(&req, &["a-slug"]).is_some());
    }
}
