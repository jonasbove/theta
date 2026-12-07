//! What the wired routes share: the ported backend's state, the table of
//! wired routes, and the way back to the original.
//!
//! `units/mod.rs` is rewritten by every `rust-anything app wire`, and the glue
//! it calls gets only the request. So what a glue needs beyond the
//! request lives here, set once by `main` before the port is bound.

use std::sync::OnceLock;

use axum::extract::{Request, State};
use axum::response::Response;
use theta_server::AppState;
use theta_server::wired::Table;

use crate::original::{self, Original};

struct Port {
    state: AppState,
    wired: Table,
    original: Original,
}

static PORT: OnceLock<Port> = OnceLock::new();

/// Connect the Rust side. A configuration the port refuses (no database URL,
/// a role that bypasses row-level security, the dev key ring outside local
/// development, a wired route the OpenAPI document does not back) stops the
/// front door here, loudly, instead of leaving every wired route to fall back
/// without anybody noticing.
pub async fn init(original: Original) {
    let (state, wired) = match (AppState::from_env().await, Table::committed()) {
        (Ok(state), Ok(wired)) => (state, wired),
        (Err(error), _) | (_, Err(error)) => {
            eprintln!("front door: the Rust backend cannot start: {error}");
            original.stop();
            std::process::exit(78); // EX_CONFIG
        }
    };
    let _ = PORT.set(Port {
        state,
        wired,
        original,
    });
}

fn port() -> &'static Port {
    PORT.get()
        .expect("port::init runs before the listener is bound")
}

pub fn state() -> &'static AppState {
    &port().state
}

/// The wired routes, joined with the OpenAPI document at startup.
pub fn wired() -> &'static Table {
    &port().wired
}

/// The socket's peer, which an anonymous request's rate-limit key starts
/// from. `None` when it is not known, which `main` rules out
/// (`into_make_service_with_connect_info`); the glue then leaves the request
/// to the original.
pub fn peer(req: &Request) -> Option<std::net::IpAddr> {
    req.extensions()
        .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
        .map(|peer| peer.0.ip())
}

/// Hand a request a wired route could not answer to the original. Counted as
/// a fallback like any unwired route, so the replay report shows it.
pub async fn to_original(why: &str, req: Request) -> Response {
    eprintln!(
        "front door: {} {} goes to the original: {why}",
        req.method(),
        req.uri().path()
    );
    let original = port().original.clone();
    original::proxy(State(original), req).await
}
