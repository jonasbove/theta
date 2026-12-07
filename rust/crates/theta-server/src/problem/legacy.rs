//! The legacy error shape, `/theta/*`'s. Ported from
//! `backend/src/http/errors.ts`.
//!
//! Every failure there is a non-2xx with this body and nothing else:
//!
//! ```json
//! { "error": "Human-readable message", "errors": ["Human-readable message"], "error_code": "not_found" }
//! ```
//!
//! `error` is `errors` joined with a space. Two things are load-bearing and
//! must not be "corrected": not signed in is 403, never 401, and a CSRF
//! refusal says "BAD CSRF" in every language.
//!
//! The two shapes are bridged both ways, as in the original: a legacy error
//! raised under `/api/v1` becomes a problem (`From<LegacyError> for
//! ProblemDetail`, where `not_signed_in` becomes `401 unauthenticated`), and
//! a problem raised by shared code under `/theta/*` becomes a legacy error
//! ([`LegacyError::from_problem`], where 401 becomes 403).

use super::validation::FieldIssue;
use super::{Problem, ProblemDetail, retry_after_seconds_of};
use crate::locale::{Locale, Localized};
use crate::messages::errors::ErrorMessage;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// `ErrorCode`: the stable half of a legacy body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LegacyCode {
    BadRequest,
    /// No session at all. 403 on purpose.
    NotSignedIn,
    /// Wrong email or password. 403 for the same reason.
    InvalidCredentials,
    Forbidden,
    BadCsrf,
    /// Absent, or present and invisible to this viewer.
    NotFound,
    Conflict,
    Unprocessable,
    RateLimited,
    InternalError,
    /// An upstream we depend on failed or answered rubbish.
    BadGateway,
    /// A route stub nobody has filled in yet.
    NotImplemented,
}

impl LegacyCode {
    pub const ALL: [Self; 12] = [
        Self::BadRequest,
        Self::NotSignedIn,
        Self::InvalidCredentials,
        Self::Forbidden,
        Self::BadCsrf,
        Self::NotFound,
        Self::Conflict,
        Self::Unprocessable,
        Self::RateLimited,
        Self::InternalError,
        Self::BadGateway,
        Self::NotImplemented,
    ];

    /// `error_code` on the wire.
    pub fn code(self) -> &'static str {
        match self {
            Self::BadRequest => "bad_request",
            Self::NotSignedIn => "not_signed_in",
            Self::InvalidCredentials => "invalid_credentials",
            Self::Forbidden => "forbidden",
            Self::BadCsrf => "bad_csrf",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::Unprocessable => "unprocessable",
            Self::RateLimited => "rate_limited",
            Self::InternalError => "internal_error",
            Self::BadGateway => "bad_gateway",
            Self::NotImplemented => "not_implemented",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.code() == code)
    }

    /// The status and the fallback sentence the original's constructor for
    /// this code has (`make(…)`; `internal_error` is the handler's own 500).
    fn defaults(self) -> (StatusCode, ErrorMessage) {
        match self {
            Self::BadRequest => (StatusCode::BAD_REQUEST, ErrorMessage::BadRequest),
            Self::NotSignedIn => (StatusCode::FORBIDDEN, ErrorMessage::NotSignedIn),
            Self::InvalidCredentials => (StatusCode::FORBIDDEN, ErrorMessage::InvalidCredentials),
            Self::Forbidden => (StatusCode::FORBIDDEN, ErrorMessage::Forbidden),
            Self::BadCsrf => (StatusCode::FORBIDDEN, ErrorMessage::BadCsrf),
            Self::NotFound => (StatusCode::NOT_FOUND, ErrorMessage::NotFound),
            Self::Conflict => (StatusCode::CONFLICT, ErrorMessage::Conflict),
            Self::Unprocessable => (
                StatusCode::UNPROCESSABLE_ENTITY,
                ErrorMessage::Unprocessable,
            ),
            Self::RateLimited => (StatusCode::TOO_MANY_REQUESTS, ErrorMessage::RateLimited),
            Self::InternalError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ErrorMessage::InternalError,
            ),
            Self::BadGateway => (StatusCode::BAD_GATEWAY, ErrorMessage::BadGateway),
            Self::NotImplemented => (StatusCode::NOT_IMPLEMENTED, ErrorMessage::NotImplemented),
        }
    }

    /// `LEGACY_TO_PROBLEM`. `bad_gateway` is deliberately `internalError`:
    /// no `/api/v1` route can produce it, so the catalogue has no code for it.
    fn problem(self) -> Problem {
        match self {
            Self::BadRequest => Problem::BadRequest,
            Self::NotSignedIn => Problem::Unauthenticated,
            Self::InvalidCredentials => Problem::InvalidCredentials,
            Self::Forbidden => Problem::Forbidden,
            Self::BadCsrf => Problem::ClientHeaderRequired,
            Self::NotFound => Problem::NotFound,
            Self::Conflict => Problem::Conflict,
            Self::Unprocessable => Problem::ValidationFailed,
            Self::RateLimited => Problem::RateLimited,
            Self::InternalError | Self::BadGateway => Problem::InternalError,
            Self::NotImplemented => Problem::NotImplemented,
        }
    }

    /// `PROBLEM_TO_LEGACY`, then `legacyCodeForStatus`: a problem code with
    /// no entry is reported as the right KIND of failure for its status.
    fn of_problem(problem: Problem, status: StatusCode) -> Self {
        match problem {
            Problem::BadRequest
            | Problem::UnknownParameter
            | Problem::CursorMismatch
            | Problem::ScopeRequired
            | Problem::ReadOnlyField => Self::BadRequest,
            Problem::Unauthenticated => Self::NotSignedIn,
            Problem::InvalidCredentials => Self::InvalidCredentials,
            Problem::Forbidden | Problem::MembershipRequired => Self::Forbidden,
            Problem::ClientHeaderRequired => Self::BadCsrf,
            Problem::NotFound => Self::NotFound,
            Problem::Conflict => Self::Conflict,
            Problem::ValidationFailed => Self::Unprocessable,
            Problem::RateLimited => Self::RateLimited,
            Problem::InternalError => Self::InternalError,
            Problem::NotImplemented => Self::NotImplemented,
            _ => match status.as_u16() {
                404 => Self::NotFound,
                409 => Self::Conflict,
                422 => Self::Unprocessable,
                429 => Self::RateLimited,
                401 | 403 => Self::Forbidden,
                500.. => Self::InternalError,
                _ => Self::BadRequest,
            },
        }
    }
}

/// `ErrorBody`.
#[derive(Serialize)]
struct Body<'a> {
    error: String,
    errors: &'a [String],
    error_code: &'a str,
}

/// The original's `ApiError`: a status, a code and one line per thing that
/// is wrong.
#[derive(Debug)]
pub struct LegacyError {
    status: StatusCode,
    code: LegacyCode,
    messages: Vec<Box<dyn Localized>>,
    /// What the rate limiter attaches to its refusal (`retryAfterSeconds`).
    /// The legacy body has no place for it; a problem made from this has.
    retry_after_seconds: Option<f64>,
    /// A problem's `retryAfter`, which the legacy handler sends as a header.
    retry_after_header: Option<u64>,
}

impl LegacyError {
    /// The error the original's constructor for `code` builds (`notFound()`,
    /// `forbidden()`, …). Without a [`Self::message`] it says the code's
    /// fallback sentence.
    pub fn new(code: LegacyCode) -> Self {
        Self {
            status: code.defaults().0,
            code,
            messages: Vec::new(),
            retry_after_seconds: None,
            retry_after_header: None,
        }
    }

    /// Adds a line. The first one replaces the fallback sentence.
    #[must_use]
    pub fn message(mut self, message: impl Localized + 'static) -> Self {
        self.messages.push(Box::new(message));
        self
    }

    /// The wait the rate limiter asks for, carried into a problem made from
    /// this error.
    #[must_use]
    pub fn retry_after_seconds(mut self, seconds: f64) -> Self {
        self.retry_after_seconds = Some(seconds);
        self
    }

    pub fn code(&self) -> LegacyCode {
        self.code
    }

    pub fn status_code(&self) -> StatusCode {
        self.status
    }

    /// The not-found handler outside `/api/v1`: a path nothing answers.
    pub fn unknown_endpoint() -> Self {
        Self::new(LegacyCode::NotFound).message(ErrorMessage::UnknownEndpoint)
    }

    /// The handler's last two arms, for an error that is only a status: a
    /// 4xx is the caller's fault and is reported verbatim under
    /// `bad_request`; anything else is a 500 that says nothing.
    pub fn from_status(status: StatusCode, message: Option<&str>) -> Self {
        if !status.is_client_error() {
            return Self::new(LegacyCode::InternalError);
        }
        let mut error = Self::new(LegacyCode::BadRequest);
        error.status = status;
        match message.filter(|m| !m.is_empty()) {
            Some(message) => error.message(message.to_owned()),
            None => error,
        }
    }

    /// A refusal by Postgres on this surface: only SQLSTATE `42501`, a
    /// policy refusal, is an answer (`forbidden`, and a bug to log). `None`
    /// for anything else, a CHECK violation included: a 500.
    pub fn from_sqlstate(sqlstate: &str) -> Option<Self> {
        (sqlstate == "42501").then(|| Self::new(LegacyCode::Forbidden))
    }

    /// `fromProblem`: a problem raised by code both surfaces call. 401 is
    /// not spoken here, `fields` has no place, and the code is the legacy one
    /// for the same failure.
    pub fn from_problem(problem: ProblemDetail) -> Self {
        let status = if problem.status == StatusCode::UNAUTHORIZED {
            StatusCode::FORBIDDEN
        } else {
            problem.status
        };
        let message = problem
            .message
            .unwrap_or_else(|| Box::new(problem.code) as Box<dyn Localized>);
        Self {
            status,
            code: LegacyCode::of_problem(problem.code, problem.status),
            messages: vec![message],
            retry_after_seconds: None,
            retry_after_header: problem.retry_after,
        }
    }

    /// `fromZod`: one readable line per refused field.
    pub fn from_issues(issues: Vec<FieldIssue>) -> Self {
        let mut error = Self::new(LegacyCode::Unprocessable);
        for issue in issues {
            let path = issue.path().to_owned();
            error = error.message(FieldLine {
                path,
                message: issue.into_message(),
            });
        }
        error
    }

    fn lines(&self, locale: Locale) -> Vec<String> {
        if self.messages.is_empty() {
            vec![self.code.defaults().1.render(locale)]
        } else {
            self.messages.iter().map(|m| m.render(locale)).collect()
        }
    }

    /// `toBody`.
    pub fn body(&self, locale: Locale) -> String {
        let errors = self.lines(locale);
        // INFALLIBLE: a struct of strings.
        #[allow(clippy::expect_used)]
        serde_json::to_string(&Body {
            error: errors.join(" "),
            errors: &errors,
            error_code: self.code.code(),
        })
        .expect("a legacy error body always serializes")
    }

    pub fn into_response(self, locale: Locale) -> Response {
        let content_type = HeaderValue::from_static("application/json; charset=utf-8");
        let mut response = (
            self.status,
            [(header::CONTENT_TYPE, content_type)],
            self.body(locale),
        )
            .into_response();
        if let Some(seconds) = self.retry_after_header {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}

/// `path: message`, or the message alone for an issue on the root.
#[derive(Debug)]
struct FieldLine {
    path: String,
    message: Box<dyn Localized>,
}

impl Localized for FieldLine {
    fn render(&self, locale: Locale) -> String {
        let message = self.message.render(locale);
        if self.path.is_empty() {
            message
        } else {
            format!("{}: {message}", self.path)
        }
    }
}

/// The lines of a legacy error, joined, as one sentence.
#[derive(Debug)]
struct Joined(Vec<Box<dyn Localized>>);

impl Localized for Joined {
    fn render(&self, locale: Locale) -> String {
        self.0
            .iter()
            .map(|line| line.render(locale))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// `fromApiError`: a legacy error raised under `/api/v1`, which shared
/// plumbing still does. The legacy status is DROPPED in favour of the code's
/// own, because the two disagree on purpose (`403 not_signed_in` becomes
/// `401 unauthenticated`), and the retry hint moves into the body.
impl From<LegacyError> for ProblemDetail {
    fn from(error: LegacyError) -> Self {
        let detail = error.code.problem().detail();
        let detail = match error.retry_after_seconds.and_then(retry_after_seconds_of) {
            Some(seconds) => detail.retry_after(seconds),
            None => detail,
        };
        if error.messages.is_empty() {
            // The fallback is the LEGACY sentence for the code, not the
            // problem's: `rate_limited` says "For mange forsøg …".
            detail.message(error.code.defaults().1)
        } else {
            detail.message(Joined(error.messages))
        }
    }
}
