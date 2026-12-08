//! THE WEB PAGES, same-origin (ADR 0009, #102). `theta-web` renders the pages
//! it has on the server and serves the client bundle `dx` built; the front
//! door routes to it a GET or HEAD of one of those page paths, or of a file
//! under the bundle's prefixes, and nothing else. Every other method on those
//! paths, and every other path, is what it was: a wired route or the original.
//!
//! Off unless `DIOXUS_PUBLIC_PATH` names a built bundle (see
//! `rust/scripts/web/`), so the recordings and the suite over HTTP, which
//! never set it, see the front door they always did.

use std::sync::OnceLock;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::Method;
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use tower::ServiceExt;

use crate::original::{self, Original};

static PAGES: OnceLock<Router> = OnceLock::new();

/// The page and bundle routes, added to `router` when a bundle is configured.
/// Panics at startup when one is configured and cannot be served.
pub fn add(router: Router<Original>) -> Router<Original> {
    let service = match theta_web::serve::service() {
        Ok(Some(service)) => service,
        Ok(None) => return router,
        Err(why) => panic!("front door: the web bundle: {why}"),
    };
    let _ = PAGES.set(service);
    original::SERVES_PAGES.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut router = router;
    for page in theta_web::serve::PAGES {
        router = router.route(page, any(page_or_original));
    }
    for prefix in theta_web::serve::ASSET_PREFIXES {
        router = router.route(&format!("{prefix}/{{*file}}"), any(page_or_original));
    }
    router
}

async fn page_or_original(State(original): State<Original>, req: Request) -> Response {
    let pages = PAGES.get();
    match (req.method(), pages) {
        (&Method::GET | &Method::HEAD, Some(pages)) => match pages.clone().oneshot(req).await {
            Ok(response) => response.into_response(),
            Err(never) => match never {},
        },
        _ => original::proxy(State(original), req).await,
    }
}
