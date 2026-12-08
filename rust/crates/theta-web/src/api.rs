//! `/api/v1` as the pages ask it, through `theta-client`.
//!
//! IN THE BROWSER the page asks its own origin, and the browser sends and
//! keeps the `_t` cookie itself (`Session::Cookie`).
//!
//! ON THE SERVER, while a page is rendered for a browser, the request is
//! asked of the front door over loopback AS THAT BROWSER: its whole `Cookie`
//! header is forwarded (session and `theta_locale` alike), and its address
//! is appended to its `X-Forwarded-For` chain, which the front door trusts
//! from loopback, so the request limiter counts the browser and not the
//! server (behind a trusted proxy, the address that proxy reported). The answer is
//! the one the browser would have had: the same wired route or the same
//! original, the same rules of visibility.

use theta_client::{Client, Session};

/// `X-Theta-Client` on the pages' writes.
pub const CLIENT_ID: &str = concat!("theta-web/", env!("CARGO_PKG_VERSION"));

/// The client for this render or this browser.
pub fn client() -> Client {
    #[cfg(feature = "server")]
    {
        server::client()
    }
    #[cfg(not(feature = "server"))]
    {
        let mut client = Client::new("").with_client_id(CLIENT_ID);
        client.set_session(Some(Session::Cookie));
        client
    }
}

#[cfg(feature = "server")]
mod server {
    use super::*;
    use dioxus::fullstack::FullstackContext;
    use dioxus::server::axum::extract::ConnectInfo;
    use dioxus::server::http::header::COOKIE;
    use std::net::SocketAddr;

    /// The front door itself: its `HOST` (loopback when unset, as its own
    /// default) and its `PORT` (its default 8080), read as `rust/app` reads
    /// them.
    fn base() -> String {
        let port = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(8080);
        let host = match std::env::var("HOST").ok().as_deref() {
            None | Some("") | Some("localhost") | Some("0.0.0.0") | Some("::") => {
                "127.0.0.1".to_owned()
            }
            Some(host) if host.contains(':') => format!("[{host}]"),
            Some(host) => host.to_owned(),
        };
        format!("http://{host}:{port}")
    }

    /// What the request being rendered says about the browser.
    struct Browser {
        cookie: Option<String>,
        /// `X-Forwarded-For` as the browser's request reached us, with the
        /// peer appended, as a proxy hop appends it.
        forwarded_for: Option<String>,
    }

    fn browser() -> Option<Browser> {
        let context = FullstackContext::current()?;
        let parts = context.parts_mut();
        let header = |name| {
            parts
                .headers
                .get(name)
                .and_then(|value: &dioxus::server::http::HeaderValue| value.to_str().ok())
                .map(str::to_owned)
        };
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(peer)| peer.ip().to_string());
        let forwarded_for = match (header("x-forwarded-for"), peer) {
            (Some(chain), Some(peer)) => Some(format!("{chain}, {peer}")),
            (chain, peer) => peer.or(chain),
        };
        Some(Browser {
            cookie: header(COOKIE.as_str()),
            forwarded_for,
        })
    }

    pub fn client() -> Client {
        let mut client = Client::new(&base()).with_client_id(CLIENT_ID);
        let Some(browser) = browser() else {
            return client;
        };
        if let Some(cookie) = browser.cookie {
            client.set_session(Some(Session::Forwarded(cookie)));
        }
        if let Some(chain) = browser.forwarded_for {
            client = client.with_forwarded_for(chain);
        }
        client
    }

    /// The `Cookie` header of the request being rendered.
    pub fn cookie_header() -> Option<String> {
        browser()?.cookie
    }
}

#[cfg(feature = "server")]
pub use server::cookie_header;
