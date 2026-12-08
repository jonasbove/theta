//! `/api/v1` as the pages ask it, through `theta-client`.
//!
//! IN THE BROWSER the page asks its own origin, and the browser sends and
//! keeps the `_t` cookie itself (`Session::Cookie`).
//!
//! ON THE SERVER, while a page is rendered for a browser, the request is
//! asked of the front door over loopback AS THAT BROWSER: its whole `Cookie`
//! header is forwarded (session and `theta_locale` alike), and its address
//! goes in `X-Forwarded-For`, which the front door trusts from loopback, so
//! the request limiter counts the browser and not the server. The answer is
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
    use std::net::SocketAddr;

    /// The front door's own port (`PORT`, its default 8080).
    fn base() -> String {
        let port = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(8080);
        format!("http://127.0.0.1:{port}")
    }

    pub fn client() -> Client {
        let mut client = Client::new(&base()).with_client_id(CLIENT_ID);
        let Some(context) = FullstackContext::current() else {
            return client;
        };
        let parts = context.parts_mut();
        if let Some(cookie) = parts
            .headers
            .get(dioxus::server::http::header::COOKIE)
            .and_then(|value| value.to_str().ok())
        {
            client.set_session(Some(Session::Forwarded(cookie.to_owned())));
        }
        if let Some(ConnectInfo(peer)) = parts.extensions.get::<ConnectInfo<SocketAddr>>() {
            client = client.with_forwarded_for(peer.ip().to_string());
        }
        client
    }

    /// The `Cookie` header of the request being rendered.
    pub fn cookie_header() -> Option<String> {
        let context = FullstackContext::current()?;
        let parts = context.parts_mut();
        parts
            .headers
            .get(dioxus::server::http::header::COOKIE)?
            .to_str()
            .ok()
            .map(str::to_owned)
    }
}

#[cfg(feature = "server")]
pub use server::cookie_header;
