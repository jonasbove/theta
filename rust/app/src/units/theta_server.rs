//! Glue from the front door to `theta-server`.
//!
//! Nothing here is per route. Which operation a wired route answers, and
//! which requests it leaves to the original, is declared once in
//! `theta_server::wired` and derived from the OpenAPI document there.
//!
//! A handler that returns an error (the database is away, a row it cannot
//! decode) does not answer 500 here: the request goes to the original, which
//! either answers it or fails in the original's own way.

use std::collections::HashMap;

use axum::extract::Request;
use axum::response::Response;

use crate::port;

/// `route` is the route as wired, `params` its path parameters,
/// percent-decoded by the generated router.
///
/// Routes are wired WITHOUT a method (`/path`, any method) and the method is
/// matched against the declaration: axum adds an `Allow` header to a method
/// router's fallback, which the original does not send.
pub async fn handle(route: &str, params: HashMap<String, String>, req: Request) -> Response {
    let Some(declared) = port::wired().route(req.method(), route) else {
        return port::to_original("no wired operation for this method", req).await;
    };
    let Some(peer) = port::peer(&req) else {
        return port::to_original("no peer address", req).await;
    };
    let answer = match declared.accept(req.uri(), &params, req.headers()) {
        Ok(call) => declared.answer(port::state(), &call, peer).await,
        Err(why) => return port::to_original(why, req).await,
    };
    match answer {
        Ok(response) => response,
        Err(error) => port::to_original(&error.to_string(), req).await,
    }
}

#[cfg(test)]
mod tests {
    use theta_server::wired::Table;

    /// The front door is told which paths to hand to this glue by
    /// `rust-anything app wire`, which writes them to `rust-anything.json`
    /// and `units/mod.rs`. The declarations in `theta_server::wired` are the
    /// source; this fails when a declared route was not wired, or a wired
    /// path has no declaration left.
    #[test]
    fn the_front_door_routes_exactly_the_declared_routes() {
        let table = Table::committed().expect("the declarations match the document");
        let mut declared: Vec<&str> = table.routes().iter().map(|r| r.template()).collect();
        declared.sort_unstable();
        declared.dedup();

        let manifest: serde_json::Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/rust-anything.json"
        )))
        .expect("rust-anything.json is JSON");
        let unit = manifest["units"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|unit| unit["name"] == "theta-server")
            .expect("the theta-server unit is wired");
        let mut wired: Vec<&str> = unit["routes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|route| route.as_str())
            .collect();
        wired.sort_unstable();

        let flags: String = declared
            .iter()
            .map(|route| format!(" --route '{route}'"))
            .collect();
        assert_eq!(
            wired, declared,
            "rust/app/rust-anything.json and theta_server::wired::WIRED disagree. From the \
             repository root:\n  rust-anything app wire . rust/crates/theta-server --skip-gate --no-check{flags}"
        );
        let router = include_str!("mod.rs");
        for route in declared {
            assert!(
                router.contains(&format!(".route(\"{route}\", any(")),
                "units/mod.rs does not route {route}; wire again"
            );
        }
    }
}
