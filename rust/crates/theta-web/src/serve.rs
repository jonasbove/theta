//! The server half, for the front door.
use std::path::PathBuf;

use dioxus::server::axum::Router;
use dioxus::server::{DioxusRouterExt, FullstackState, ServeConfig};

/// The page paths, in axum's syntax: the front door routes GET and HEAD on
/// them here, every other method to the original.
pub const PAGES: [&str; 2] = ["/login", "/grupper/{slug}/dokumenter"];
/// Where the bundle's files are, under the public directory: `dx`'s output
/// (`assets`, and `wasm` in a debug build) and the crate's own `public/css`.
pub const ASSET_PREFIXES: [&str; 3] = ["/assets", "/wasm", "/css"];

/// `DIOXUS_PUBLIC_PATH`: the client bundle `dx` built (`…/web/public`),
/// whose `index.html` is the shell the pages are rendered into. Dioxus reads
/// the same variable; unset, the front door serves no web pages at all.
pub const PUBLIC_DIR_VAR: &str = "DIOXUS_PUBLIC_PATH";

/// The public directory, when one is configured.
pub fn public_dir() -> Option<PathBuf> {
    std::env::var_os(PUBLIC_DIR_VAR)
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
}

/// The pages, rendered on the server, and the client bundle beside them.
/// `None` when no public directory is configured; `Err` when it is
/// configured and has no `index.html`.
pub fn service() -> Result<Option<Router>, String> {
    let Some(public) = public_dir() else {
        return Ok(None);
    };
    if !public.join("index.html").is_file() {
        return Err(format!(
            "{PUBLIC_DIR_VAR}={}: no index.html (run rust/scripts/web/build.sh)",
            public.display()
        ));
    }
    let state = FullstackState::new(ServeConfig::new(), crate::App);
    let mut router = Router::<FullstackState>::new().register_server_functions();
    for page in PAGES {
        router = router.route(
            page,
            dioxus::server::axum::routing::get(FullstackState::render_handler),
        );
    }
    for prefix in ASSET_PREFIXES {
        router = router.nest_service(
            prefix,
            tower_http::services::ServeDir::new(public.join(&prefix[1..])),
        );
    }
    Ok(Some(router.with_state(state)))
}
