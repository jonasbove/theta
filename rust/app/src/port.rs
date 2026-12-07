//! What the wired routes share: the ported backend's state, and the way back
//! to the original.
//!
//! `units/mod.rs` is rewritten by every `rust-anything app wire`, and the glue
//! it calls gets only the request. So the two things a glue needs beyond the
//! request live here, set once by `main` before the port is bound.

use std::sync::OnceLock;

use axum::extract::{Request, State};
use axum::response::Response;
use theta_server::AppState;

use crate::original::{self, Original};

static PORT: OnceLock<(AppState, Original)> = OnceLock::new();

/// Connect the Rust side. A configuration the port refuses (no database URL,
/// a role that bypasses row-level security, the dev key ring outside local
/// development) stops the front door here, loudly, instead of leaving every
/// wired route to fall back without anybody noticing.
pub async fn init(original: Original) {
    let state = match AppState::from_env().await {
        Ok(state) => state,
        Err(error) => {
            eprintln!("front door: the Rust backend cannot start: {error}");
            original.stop();
            std::process::exit(78); // EX_CONFIG
        }
    };
    let _ = PORT.set((state, original));
}

pub fn state() -> &'static AppState {
    &PORT
        .get()
        .expect("port::init runs before the listener is bound")
        .0
}

/// Hand a request a wired route could not answer to the original. Counted as
/// a fallback like any unwired route, so the replay report shows it.
pub async fn to_original(why: &str, req: Request) -> Response {
    eprintln!(
        "front door: {} {} goes to the original: {why}",
        req.method(),
        req.uri().path()
    );
    let original = PORT
        .get()
        .expect("port::init runs before the listener is bound")
        .1
        .clone();
    original::proxy(State(original), req).await
}
