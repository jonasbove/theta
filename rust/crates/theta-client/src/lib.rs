//! Non-blocking client for Theta's `/api/v1`, for native and `wasm32`.
//!
//! Every call returns a [`Pending`] at once; the UI polls it each frame. The
//! transport is `ehttp` (a worker thread per request on native, `fetch` in the
//! browser), so nothing here blocks and no async runtime is needed.
//!
//! Two session carriers, because the server issues the body token only to
//! requests without an `Origin` header:
//! - native: `Authorization: Bearer <token>` ([`Session::Bearer`]);
//! - browser: the HttpOnly `_t` cookie, which the page cannot read, sent by
//!   `fetch` with `credentials: "include"` ([`Session::Cookie`]).

mod decode;
mod pending;

use std::sync::Arc;

use serde::de::DeserializeOwned;
use theta_types::{AuthenticatedSession, DocumentFolder, GroupHeading, LoginRequest, Me};

pub use decode::{ApiError, decode_empty, decode_envelope};
pub use pending::Pending;
pub use theta_types as types;

/// Sent as `X-Theta-Client`. The server only requires it to be non-empty on
/// mutations (backend/src/http/client-header.ts); `name/version` is the convention.
pub const CLIENT_ID: &str = concat!("theta-egui/", env!("CARGO_PKG_VERSION"));

const API_PREFIX: &str = "/api/v1";

/// How this client proves who it is.
#[derive(Clone, PartialEq, Eq)]
pub enum Session {
    /// The token from the login body. Native only: a browser never gets one.
    Bearer(String),
    /// The HttpOnly `_t` cookie the browser holds. Nothing to store here.
    Cookie,
    /// A browser's whole `Cookie` header, forwarded by a server rendering a
    /// page for that browser (`theta-web`): the requests it makes on the
    /// browser's behalf are that browser's, session and locale alike. Native
    /// only.
    Forwarded(String),
}

// Hand-written so a token never reaches a log through `{:?}`.
impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bearer(_) => f.write_str("Bearer(<redacted>)"),
            Self::Cookie => f.write_str("Cookie"),
            Self::Forwarded(_) => f.write_str("Forwarded(<redacted>)"),
        }
    }
}

impl Session {
    /// The carrier a login response implies: its token, or else the cookie.
    pub fn from_login(session: &AuthenticatedSession) -> Self {
        match &session.token {
            Some(token) => Self::Bearer(token.clone()),
            None => Self::Cookie,
        }
    }
}

/// The languages the server localizes messages into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    Da,
    En,
    Kl,
}

impl Locale {
    /// The locale a code names (`theta_locale`'s values), if any.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "da" => Some(Self::Da),
            "en" => Some(Self::En),
            "kl" => Some(Self::Kl),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Da => "da",
            Self::En => "en",
            Self::Kl => "kl",
        }
    }
}

type Wake = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone)]
pub struct Client {
    base_url: String,
    /// `X-Theta-Client` on a mutation: [`CLIENT_ID`] unless set.
    client_id: &'static str,
    /// `X-Forwarded-For`: the browser's address, when a server asks on its
    /// behalf from loopback (a trusted proxy hop), so the request limiter
    /// counts the browser and not the server. Native only.
    forwarded_for: Option<String>,
    session: Option<Session>,
    locale: Option<Locale>,
    wake: Option<Wake>,
}

impl Client {
    /// `base_url` is the server origin, e.g. `http://localhost:4000`. An empty
    /// string means "relative to the page" in a browser.
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim().trim_end_matches('/').to_owned(),
            client_id: CLIENT_ID,
            forwarded_for: None,
            session: None,
            locale: None,
            wake: None,
        }
    }

    /// Name another client in `X-Theta-Client` (the web pages are
    /// `theta-web/…`).
    pub fn with_client_id(mut self, client_id: &'static str) -> Self {
        self.client_id = client_id;
        self
    }

    /// See `forwarded_for`.
    pub fn with_forwarded_for(mut self, address: impl Into<String>) -> Self {
        self.forwarded_for = Some(address.into());
        self
    }

    /// Called (from any thread) when a response lands, so an immediate-mode UI
    /// can repaint instead of waiting for the next input event.
    pub fn with_wake(mut self, wake: impl Fn() + Send + Sync + 'static) -> Self {
        self.wake = Some(Arc::new(wake));
        self
    }

    pub fn set_base_url(&mut self, base_url: &str) {
        self.base_url = base_url.trim().trim_end_matches('/').to_owned();
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn set_session(&mut self, session: Option<Session>) {
        self.session = session;
    }

    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// The language for server-written messages.
    ///
    /// The server reads the account's saved locale, then the `theta_locale`
    /// cookie, then Danish; it ignores `Accept-Language`. So this is sent as
    /// that cookie on native. A browser forbids scripts from setting `Cookie`
    /// headers, so on wasm this has no effect (see the egui README).
    pub fn set_locale(&mut self, locale: Option<Locale>) {
        self.locale = locale;
    }

    /// `POST /sessions`. On success pass the result to [`Session::from_login`]
    /// and [`Client::set_session`].
    pub fn login(&self, login: &str, password: &str) -> Pending<AuthenticatedSession> {
        let body = LoginRequest {
            login: login.to_owned(),
            password: password.to_owned(),
        };
        match serde_json::to_vec(&body) {
            Ok(bytes) => self.send("POST", "/sessions", Some(bytes), decode_envelope),
            Err(err) => Pending::ready(Err(ApiError::Network(err.to_string()))),
        }
    }

    /// `GET /me`. `None` means signed out: the server answers 200 with
    /// `data: null` for a missing, expired or unknown session.
    pub fn me(&self) -> Pending<Option<Me>> {
        self.send("GET", "/me", None, decode_envelope)
    }

    /// `DELETE /sessions/current` (204). Ends the session and clears the cookie.
    pub fn logout(&self) -> Pending<()> {
        self.send("DELETE", "/sessions/current", None, decode_empty)
    }

    /// `GET /groups/{ref}/documents/folders`; `group_ref` is an id or a slug.
    pub fn document_folders(&self, group_ref: &str) -> Pending<Vec<DocumentFolder>> {
        let path = format!(
            "/groups/{}/documents/folders",
            encode_segment(group_ref.trim())
        );
        self.send("GET", &path, None, decode_envelope)
    }

    /// `GET /groups/{ref}`, read for its heading; `group_ref` is an id or a slug.
    pub fn group_heading(&self, group_ref: &str) -> Pending<GroupHeading> {
        let path = format!("/groups/{}", encode_segment(group_ref.trim()));
        self.send("GET", &path, None, decode_envelope)
    }

    /// A GET of any `{data, meta}` endpoint not wrapped above yet.
    pub fn get<T: DeserializeOwned + Send + 'static>(&self, path: &str) -> Pending<T> {
        self.send("GET", path, None, decode_envelope)
    }

    fn send<T: Send + 'static>(
        &self,
        method: &str,
        path: &str,
        body: Option<Vec<u8>>,
        decode: fn(u16, &[u8]) -> Result<T, ApiError>,
    ) -> Pending<T> {
        let request = self.build(method, path, body);
        let (pending, resolve) = Pending::new();
        let wake = self.wake.clone();
        ehttp::fetch(request, move |result| {
            resolve(match result {
                Ok(response) => decode(response.status, &response.bytes),
                Err(err) => Err(ApiError::Network(err)),
            });
            if let Some(wake) = wake {
                wake();
            }
        });
        pending
    }

    fn build(&self, method: &str, path: &str, body: Option<Vec<u8>>) -> ehttp::Request {
        let url = format!("{}{API_PREFIX}{path}", self.base_url);
        let mut request = ehttp::Request::get(url);
        request.method = method_of(method);
        request.headers = ehttp::Headers::default();
        for (name, value) in self.headers(method, body.is_some()) {
            request.headers.insert(name, value);
        }
        request.body = body.unwrap_or_default();
        #[cfg(target_arch = "wasm32")]
        {
            // ehttp defaults to `omit`, which would drop the session cookie
            // and ignore the login's Set-Cookie.
            request.mode = ehttp::Mode::Cors;
            request.credentials = ehttp::Credentials::Include;
        }
        request
    }

    /// Kept separate from `build` so the header rules are testable.
    fn headers(&self, method: &str, has_body: bool) -> Vec<(&'static str, String)> {
        let mut headers = vec![("Accept", "application/json".to_owned())];
        if has_body {
            headers.push(("Content-Type", "application/json".to_owned()));
        }
        // Only on mutations: a custom header on a cross-origin GET would force
        // a CORS preflight the read does not otherwise need.
        if !matches!(method, "GET" | "HEAD") {
            headers.push(("X-Theta-Client", self.client_id.to_owned()));
        }
        // Never for a cookie session: the server does not fall back to the
        // cookie once it sees a bearer header.
        if let Some(Session::Bearer(token)) = &self.session {
            headers.push(("Authorization", format!("Bearer {token}")));
        }
        if cfg!(not(target_arch = "wasm32")) {
            if let Some(address) = &self.forwarded_for {
                headers.push(("X-Forwarded-For", address.clone()));
            }
            if let Some(Session::Forwarded(cookie)) = &self.session {
                headers.push(("Cookie", cookie.clone()));
            } else if let Some(locale) = self.locale {
                headers.push(("Cookie", format!("theta_locale={}", locale.code())));
            }
        }
        headers
    }
}

fn method_of(method: &str) -> ehttp::Method {
    match method {
        "POST" => ehttp::Method::POST,
        "DELETE" => ehttp::Method::DELETE,
        "PATCH" => ehttp::Method::PATCH,
        "PUT" => ehttp::Method::PUT,
        _ => ehttp::Method::GET,
    }
}

/// Percent-encodes one path segment, so a typed ref cannot add segments or a query.
fn encode_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header<'a>(headers: &'a [(&'static str, String)], name: &str) -> Option<&'a str> {
        headers
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn base_url_is_normalised() {
        assert_eq!(
            Client::new(" http://localhost:4000/ ").base_url(),
            "http://localhost:4000"
        );
    }

    #[test]
    fn mutations_carry_the_client_header_and_reads_do_not() {
        let client = Client::new("http://x");
        let post = client.headers("POST", true);
        assert_eq!(header(&post, "X-Theta-Client"), Some(CLIENT_ID));
        assert_eq!(header(&post, "Content-Type"), Some("application/json"));
        assert!(CLIENT_ID.starts_with("theta-egui/"));
        assert_eq!(
            header(&client.headers("GET", false), "X-Theta-Client"),
            None
        );
        assert!(header(&client.headers("DELETE", false), "X-Theta-Client").is_some());
    }

    #[test]
    fn bearer_session_sends_authorization_and_cookie_session_does_not() {
        let mut client = Client::new("http://x");
        assert_eq!(header(&client.headers("GET", false), "Authorization"), None);
        client.set_session(Some(Session::Bearer("k1.abc".into())));
        assert_eq!(
            header(&client.headers("GET", false), "Authorization"),
            Some("Bearer k1.abc")
        );
        client.set_session(Some(Session::Cookie));
        assert_eq!(header(&client.headers("GET", false), "Authorization"), None);
    }

    #[test]
    fn locale_travels_as_the_theta_locale_cookie() {
        let mut client = Client::new("http://x");
        assert_eq!(header(&client.headers("GET", false), "Cookie"), None);
        client.set_locale(Some(Locale::En));
        assert_eq!(
            header(&client.headers("GET", false), "Cookie"),
            Some("theta_locale=en")
        );
    }

    #[test]
    fn session_debug_hides_the_token() {
        assert!(!format!("{:?}", Session::Bearer("k1.secret".into())).contains("secret"));
        assert!(!format!("{:?}", Session::Forwarded("_t=k1.secret".into())).contains("secret"));
    }

    #[test]
    fn a_forwarded_cookie_header_is_sent_as_it_came() {
        let mut client = Client::new("http://x")
            .with_client_id("theta-web/1")
            .with_forwarded_for("203.0.113.9");
        client.set_locale(Some(Locale::En));
        client.set_session(Some(Session::Forwarded(
            "_t=k1.abc; theta_locale=kl".into(),
        )));
        let get = client.headers("GET", false);
        assert_eq!(header(&get, "Cookie"), Some("_t=k1.abc; theta_locale=kl"));
        assert_eq!(header(&get, "Authorization"), None);
        assert_eq!(header(&get, "X-Forwarded-For"), Some("203.0.113.9"));
        assert_eq!(
            header(&client.headers("POST", true), "X-Theta-Client"),
            Some("theta-web/1")
        );
    }

    #[test]
    fn group_ref_cannot_escape_its_segment() {
        assert_eq!(encode_segment("778301437293695"), "778301437293695");
        assert_eq!(encode_segment("strikke-café"), "strikke-caf%C3%A9");
        assert_eq!(encode_segment("a/../b?x=1"), "a%2F..%2Fb%3Fx%3D1");
    }
}
