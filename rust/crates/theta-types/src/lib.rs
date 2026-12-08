//! Wire types for Theta's `/api/v1`, hand-written from `backend/openapi.json`.
//!
//! The contract is additive: unknown fields are ignored and anything a screen
//! does not strictly need is optional or defaulted, so a newer server never
//! breaks an older client.

use serde::{Deserialize, Serialize};

/// Every id is a JSON integer below 2^53 (e.g. `376028438910101`).
pub type Id = u64;

/// `meta` on every response, success or error.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseMeta {
    #[serde(default)]
    pub request_id: String,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub poll_after_ms: Option<u64>,
}

/// `{data, meta}` — a single resource, or a collection that is not paged.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Envelope<T> {
    pub data: T,
    #[serde(default)]
    pub meta: ResponseMeta,
}

/// `{data: [...], page, meta}` — a cursor-paged collection.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageEnvelope<T> {
    pub data: Vec<T>,
    pub page: Page,
    #[serde(default)]
    pub meta: ResponseMeta,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub prev_cursor: Option<String>,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: u64,
}

/// `{error, meta}` — the body of every non-2xx response.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ErrorEnvelope {
    pub error: ErrorDetail,
    #[serde(default)]
    pub meta: ResponseMeta,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorDetail {
    /// An OPEN enum in the spec (`x-theta-open-enum`), hence a string:
    /// `notFound`, `invalidCredentials`, `clientHeaderRequired`, …
    pub code: String,
    /// Already localized by the server.
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub fields: Option<Vec<ErrorField>>,
    /// Seconds.
    #[serde(default)]
    pub retry_after: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ErrorField {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

/// Body of `POST /sessions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LoginRequest {
    /// The email address.
    pub login: String,
    pub password: String,
}

/// `data` of `POST /sessions` (201).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticatedSession {
    pub session_id: Id,
    /// Left out when the request carried an `Origin` header (a browser): the
    /// HttpOnly `_t` cookie is that client's carrier.
    #[serde(default)]
    pub token: Option<String>,
    /// RFC 3339.
    #[serde(default)]
    pub expires_at: String,
    pub user: Me,
}

/// The signed-in user. `GET /me` answers `data: null` when signed out, so
/// decode that endpoint as `Envelope<Option<Me>>`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub id: Id,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub avatar: Option<Avatar>,
    #[serde(default)]
    pub badges: BadgeCounts,
    #[serde(default)]
    pub can: MeCapabilities,
    /// `da` | `en` | `kl`, or null when the account never chose.
    #[serde(default)]
    pub locale: Option<String>,
}

impl Me {
    /// What a header shows: the name, or the email for an account without one.
    pub fn display_name(&self) -> &str {
        match self.name.as_deref() {
            Some(name) if !name.trim().is_empty() => name,
            _ => &self.email,
        }
    }
}

/// Server-relative URLs (`/api/v1/media/…`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Avatar {
    #[serde(default)]
    pub small: Option<String>,
    #[serde(default)]
    pub medium: Option<String>,
    #[serde(default)]
    pub large: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeCounts {
    #[serde(default)]
    pub unread_notification_count: u64,
    #[serde(default)]
    pub unread_conversation_count: u64,
    #[serde(default)]
    pub unread_message_count: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeCapabilities {
    #[serde(default)]
    pub create_group: bool,
    #[serde(default)]
    pub administer_site: bool,
    #[serde(default)]
    pub invite: bool,
}

/// An item of `GET /groups/{ref}/documents/folders` (a plain `Envelope<Vec<_>>`).
/// `Serialize` too: a page rendered on the server hands it to the browser.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentFolder {
    pub id: Id,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub document_count: u64,
}

/// `GET /groups/{ref}`, as far as a page heading needs it: the group's id and
/// name (the shell has much more; the rest is read when a screen shows it).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct GroupHeading {
    pub id: Id,
    pub name: String,
}
