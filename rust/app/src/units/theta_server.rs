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
fn left_to_the_original(req: &Request, params: &[&str]) -> Option<&'static str> {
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
