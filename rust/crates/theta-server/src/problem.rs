//! The `/api/v1` wire envelope. Ported from `backend/src/http/envelope.ts`
//! and `backend/src/http/problems.ts`.
//!
//! Success: `{"data": …, "meta": {"requestId": "req_…"}}`.
//! Failure: `{"error": {"code", "message", "fields", "retryAfter"}, "meta": …}`.
//! Key order is part of what `app replay` compares, hence the structs.

use crate::locale::Locale;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use serde::Serialize;

/// `genReqId` in server.ts: `req_` + 9 random bytes, base64url.
pub fn new_request_id() -> String {
    let bytes: [u8; 9] = rand::random();
    format!(
        "req_{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
    )
}

#[derive(Serialize)]
struct Meta<'a> {
    #[serde(rename = "requestId")]
    request_id: &'a str,
}

#[derive(Serialize)]
struct Success<'a, T: Serialize> {
    data: T,
    meta: Meta<'a>,
}

#[derive(Serialize)]
struct Failure<'a> {
    error: ErrorBody<'a>,
    meta: Meta<'a>,
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'a str,
    message: &'a str,
    fields: Option<()>,
    #[serde(rename = "retryAfter")]
    retry_after: Option<()>,
}

/// The problems ported so far, from the catalogue in problems.ts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// A missing resource AND a denied read: byte-identical on purpose (D7),
    /// so a viewer cannot tell "not there" from "not for you".
    NotFound,
    /// A body with no words (and, where the route allows them, no
    /// attachments). See [`crate::body::is_empty`].
    BodyEmpty,
}

impl Problem {
    fn status(self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::BodyEmpty => StatusCode::UNPROCESSABLE_ENTITY,
        }
    }
    fn code(self) -> &'static str {
        match self {
            Self::NotFound => "notFound",
            Self::BodyEmpty => "bodyEmpty",
        }
    }
    /// `backend/src/messages/problems.ts`.
    fn message(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::NotFound, Locale::Da) => "Blev ikke fundet.",
            (Self::NotFound, Locale::En) => "Not found.",
            (Self::NotFound, Locale::Kl) => "Nassaarineqanngilaq.",
            (Self::BodyEmpty, Locale::Da) => "Indholdet er tomt.",
            (Self::BodyEmpty, Locale::En) => "The content is empty.",
            (Self::BodyEmpty, Locale::Kl) => "Imaqanngilaq.",
        }
    }

    pub fn body(self, locale: Locale, request_id: &str) -> String {
        to_json(&Failure {
            error: ErrorBody {
                code: self.code(),
                message: self.message(locale),
                fields: None,
                retry_after: None,
            },
            meta: Meta { request_id },
        })
    }

    pub fn into_response(self, locale: Locale, request_id: &str) -> Response {
        json(self.status(), self.body(locale, request_id))
    }
}

/// `ok(data)` then `finishEnvelope`.
pub fn ok_body<T: Serialize>(data: T, request_id: &str) -> String {
    to_json(&Success {
        data,
        meta: Meta { request_id },
    })
}

pub fn ok<T: Serialize>(data: T, request_id: &str) -> Response {
    json(StatusCode::OK, ok_body(data, request_id))
}

fn to_json<T: Serialize>(value: &T) -> String {
    // INFALLIBLE: these are plain structs of strings and integers; serde_json
    // only fails on a map with non-string keys or a failing Serialize impl.
    #[allow(clippy::expect_used)]
    serde_json::to_string(value).expect("envelope types always serialize")
}

fn json(status: StatusCode, body: String) -> Response {
    // Fastify's exact header value; `axum::Json` would send `application/json`.
    let content_type = HeaderValue::from_static("application/json; charset=utf-8");
    (status, [(header::CONTENT_TYPE, content_type)], body).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_found_is_the_recorded_document() {
        assert_eq!(
            Problem::NotFound.body(Locale::Da, "req_abc"),
            r#"{"error":{"code":"notFound","message":"Blev ikke fundet.","fields":null,"retryAfter":null},"meta":{"requestId":"req_abc"}}"#
        );
    }

    #[test]
    fn request_ids_look_like_fastifys() {
        let id = new_request_id();
        assert!(id.starts_with("req_") && id.len() == 16, "{id}");
        assert_ne!(id, new_request_id());
    }

    #[test]
    fn success_envelope_key_order() {
        assert_eq!(
            ok_body(Vec::<u8>::new(), "req_x"),
            r#"{"data":[],"meta":{"requestId":"req_x"}}"#
        );
    }
}
