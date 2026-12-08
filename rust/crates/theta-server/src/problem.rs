//! The `/api/v1` wire envelope and the problem catalogue. Ported from
//! `backend/src/http/envelope.ts` and `backend/src/http/problems.ts`.
//!
//! Success: `{"data": …, "meta": {"requestId": "req_…"}}`.
//! Failure: `{"error": {"code", "message", "fields", "retryAfter"}, "meta": …}`.
//! Key order is part of what `app replay` compares, hence the structs.
//!
//! [`Problem`] is the catalogue: every code the service can emit, with the
//! status it means and its default sentence in Danish, English and
//! Greenlandic. It is closed: a handler raises a problem by name and cannot
//! make up a code, and a slice never edits this file to raise one.
//!
//! ```
//! # use theta_server::problem::{Problem, ProblemField};
//! # use theta_server::locale::Locale;
//! // The plain refusal:
//! let response = Problem::NotFound.into_response(Locale::Da, "req_1");
//! // What a call site may add: its own sentence, fields, a retry hint.
//! let response = Problem::ValidationFailed
//!     .detail()
//!     .with_field(ProblemField::new("attachments.1.uploadId", Problem::NotOwned))
//!     .into_response(Locale::Da, "req_1");
//! ```
//!
//! There is no other way to make one: [`ProblemDetail`]'s fields are private
//! and nothing takes a code as text.
//!
//! ```compile_fail
//! # use theta_server::problem::{Problem, ProblemDetail};
//! // Private fields: not even a copy of a real one can be put together.
//! let made_up = ProblemDetail { ..Problem::NotFound.detail() };
//! ```
//!
//! Nothing here knows the request's language until the response is written:
//! a message is [`Localized`], the locale is an argument of
//! [`ProblemDetail::into_response`].
//!
//! The submodules are the two things the original's error mapping turns into
//! a problem: a refused schema ([`validation`], the field messages Zod
//! writes) and a legacy-shaped error ([`legacy`], `http/errors.ts`).
//!
//! Every code, status, sentence and body here is held to the original's by
//! `tests/problem_catalogue.rs`, against vectors the original computes
//! (`rust/scripts/parity/problem-vectors.mts`).

pub mod legacy;
pub mod validation;

use crate::locale::{Locale, Localized};
use crate::messages;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use serde::Serialize;

/// SQLSTATE `insufficient_privilege`: a row-level-security refusal, or an
/// explicit `RAISE … ERRCODE = '42501'` from an `app_assert_*_admin()`.
const POLICY_REFUSAL: &str = "42501";
/// SQLSTATE `check_violation`.
const CHECK_VIOLATION: &str = "23514";

/// `genReqId` in server.ts: `req_` + 9 random bytes, base64url.
pub fn new_request_id() -> String {
    let bytes: [u8; 9] = rand::random();
    format!(
        "req_{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
    )
}

/// `ResponseMetaSchema`, in its key order (the response is serialized
/// through the schema, so that order is the wire's): the request id, and what
/// a pollable read adds. The keys no ported route sets are not here yet.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Meta<'a> {
    request_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unchanged: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    poll_after_ms: Option<u64>,
}

impl<'a> Meta<'a> {
    fn plain(request_id: &'a str) -> Self {
        Self {
            request_id,
            state: None,
            unchanged: None,
            poll_after_ms: None,
        }
    }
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

/// `installProblemHandler`'s `body`: `provider`, `takeover` and `callId` are
/// ABSENT when not set, never `null`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorBody<'a> {
    code: &'a str,
    message: &'a str,
    fields: Option<Vec<FieldBody<'a>>>,
    retry_after: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provider: Option<&'a ProblemProvider>,
    #[serde(skip_serializing_if = "Option::is_none")]
    takeover: Option<&'a ProblemTakeover>,
    #[serde(skip_serializing_if = "Option::is_none")]
    call_id: Option<i64>,
}

#[derive(Serialize)]
struct FieldBody<'a> {
    path: &'a str,
    code: &'a str,
    message: String,
}

/// The catalogue, as one table: the variant, the code on the wire and the
/// status the code means when the call site does not override it. The order
/// is the original's (`CATALOGUE` in problems.ts).
macro_rules! catalogue {
    ($($(#[$doc:meta])* $variant:ident = $code:literal, $status:literal;)+) => {
        /// Every problem code the service can emit.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Problem {
            $($(#[$doc])* $variant,)+
        }

        impl Problem {
            /// `PROBLEM_CODES`: the whole catalogue, in the original's order.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            /// The code on the wire: the contract, the thing a client switches on.
            pub fn code(self) -> &'static str {
                match self {
                    $(Self::$variant => $code,)+
                }
            }

            /// `statusForProblem`: the status the code means by default.
            pub fn status(self) -> StatusCode {
                match self {
                    $(Self::$variant => const { status($status) },)+
                }
            }
        }
    };
}

/// The statuses the catalogue uses. Evaluated at compile time: a status that
/// is not listed here does not build.
const fn status(code: u16) -> StatusCode {
    match code {
        400 => StatusCode::BAD_REQUEST,
        401 => StatusCode::UNAUTHORIZED,
        403 => StatusCode::FORBIDDEN,
        404 => StatusCode::NOT_FOUND,
        409 => StatusCode::CONFLICT,
        410 => StatusCode::GONE,
        412 => StatusCode::PRECONDITION_FAILED,
        413 => StatusCode::PAYLOAD_TOO_LARGE,
        415 => StatusCode::UNSUPPORTED_MEDIA_TYPE,
        422 => StatusCode::UNPROCESSABLE_ENTITY,
        429 => StatusCode::TOO_MANY_REQUESTS,
        500 => StatusCode::INTERNAL_SERVER_ERROR,
        501 => StatusCode::NOT_IMPLEMENTED,
        502 => StatusCode::BAD_GATEWAY,
        503 => StatusCode::SERVICE_UNAVAILABLE,
        _ => panic!("a status the problem catalogue does not use"),
    }
}

catalogue! {
    BadRequest = "badRequest", 400;
    /// §1.4: a mistyped filter must not silently mean "no filter".
    UnknownParameter = "unknownParameter", 400;
    /// §1.3: a cursor presented against a different sort or filter set.
    CursorMismatch = "cursorMismatch", 400;
    /// §1.4: a listing that is never a screen without a scope.
    ScopeRequired = "scopeRequired", 400;
    /// §1.7: a PATCH that names a server-owned field.
    ReadOnlyField = "readOnlyField", 400;
    /// D7: not signed in. Answered with `WWW-Authenticate: Bearer`.
    Unauthenticated = "unauthenticated", 401;
    /// Signed in, known to exist, not permitted. Reads use `NotFound` instead.
    Forbidden = "forbidden", 403;
    MembershipRequired = "membershipRequired", 403;
    /// A members-only sub-group, and the caller is not a member of its parent.
    ParentMembershipRequired = "parentMembershipRequired", 403;
    /// An invite-only event, and the caller is not on its list.
    ApprovalRequired = "approvalRequired", 403;
    /// The group requires an external verification the caller does not hold;
    /// carries the [`ProblemProvider`].
    VerificationRequired = "verificationRequired", 403;
    /// Verification is mandatory and the caller is not verified. Not
    /// `VerificationRequired`, which is a GROUP's rule over an external provider.
    IdentityVerificationRequired = "identityVerificationRequired", 403;
    /// The same refusal for a join, which was remembered.
    JoinHeld = "joinHeld", 403;
    /// The same for a group asked for on the launch page.
    GroupCreationHeld = "groupCreationHeld", 403;
    UserNotEligible = "userNotEligible", 403;
    InvalidCredentials = "invalidCredentials", 401;
    /// D6: a cookie-authenticated mutation with no `X-Theta-Client`, or a bad Origin.
    ClientHeaderRequired = "clientHeaderRequired", 403;
    /// A missing resource AND a denied read: byte-identical on purpose (D7),
    /// so a viewer cannot tell "not there" from "not for you".
    NotFound = "notFound", 404;
    Conflict = "conflict", 409;
    AlreadyMember = "alreadyMember", 409;
    LastAdmin = "lastAdmin", 409;
    /// Making a sub-group members-only would remove people; nothing was written.
    AudienceChangeRemovesMembers = "audienceChangeRemovesMembers", 409;
    ShortcodeTaken = "shortcodeTaken", 409;
    EventAtCapacity = "eventAtCapacity", 409;
    /// The conversation already has a live call; carries its `callId`.
    CallInProgress = "callInProgress", 409;
    AlreadyInCall = "alreadyInCall", 409;
    CallAlreadyAnswered = "callAlreadyAnswered", 409;
    CallFull = "callFull", 409;
    IdempotencyKeyReused = "idempotencyKeyReused", 409;
    /// Another request is already creating this feedback's Linear issue: the one
    /// 409 that is retryable without changing anything.
    LinearIssueInFlight = "linearIssueInFlight", 409;
    /// The MitID verifies another account; may carry a [`ProblemTakeover`].
    CprAlreadyBound = "cprAlreadyBound", 409;
    /// A connected app answered a card button with a refusal. The status is the
    /// app's when it is one this surface declares, else 409.
    AppRefused = "appRefused", 409;
    Gone = "gone", 410;
    /// The call is over; it never comes back.
    CallEnded = "callEnded", 410;
    VersionMismatch = "versionMismatch", 412;
    PayloadTooLarge = "payloadTooLarge", 413;
    UnsupportedMediaType = "unsupportedMediaType", 415;
    /// Schema-valid or not, semantically refused; usually with `fields`.
    ValidationFailed = "validationFailed", 422;
    /// The tree would be deeper than `maxGroupDepth`.
    GroupTooDeep = "groupTooDeep", 422;
    /// A group cannot be placed under itself or its own sub-group.
    GroupCycle = "groupCycle", 422;
    BodyEmpty = "bodyEmpty", 422;
    AttachmentNotOwned = "attachmentNotOwned", 422;
    AnonymousNotAllowed = "anonymousNotAllowed", 422;
    /// A pin (group or event) outside Denmark; field `point`.
    PinOutsideDenmark = "pinOutsideDenmark", 422;
    /// Field-level only: this id exists but is not yours.
    NotOwned = "notOwned", 422;
    /// The operation is built; this deployment has no credentials for it.
    IntegrationNotConfigured = "integrationNotConfigured", 422;
    NothingToTranscribe = "nothingToTranscribe", 422;
    NoRecipientAddress = "noRecipientAddress", 422;
    /// The mail kill switch is off.
    EmailDisabled = "emailDisabled", 422;
    LinearUnavailable = "linearUnavailable", 502;
    /// The upload store did not hand back the bytes the row points at.
    MediaUnreadable = "mediaUnreadable", 502;
    AudioTranscodeFailed = "audioTranscodeFailed", 502;
    TranscriptionUnavailable = "transcriptionUnavailable", 502;
    VideoHostUnavailable = "videoHostUnavailable", 502;
    AppUnavailable = "appUnavailable", 502;
    /// The conversation keys cannot be had. Reads and sends refuse; there is
    /// never a plaintext fallback.
    DmUnavailable = "dmUnavailable", 503;
    /// A search that hit its ceiling: the answer is unknown, not empty.
    SearchTimedOut = "searchTimedOut", 503;
    /// Address search is down: unknown, not "no addresses".
    PlacesUnavailable = "placesUnavailable", 503;
    RateLimited = "rateLimited", 429;
    InternalError = "internalError", 500;
    NotImplemented = "notImplemented", 501;
}

impl Problem {
    /// The problem a code on the wire names, if the catalogue has it.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| p.code() == code)
    }

    /// The default sentence (`backend/src/messages/problems.ts`).
    pub fn message(self, locale: Locale) -> &'static str {
        locale.pick(messages::problems::sides(self))
    }

    /// This problem, to add to: a sentence of the call site's own, a status,
    /// fields, a retry hint.
    pub fn detail(self) -> ProblemDetail {
        ProblemDetail {
            code: self,
            status: self.status(),
            message: None,
            fields: None,
            retry_after: None,
            provider: None,
            takeover: None,
            call_id: None,
        }
    }

    pub fn body(self, locale: Locale, request_id: &str) -> String {
        self.detail().body(locale, request_id)
    }

    pub fn into_response(self, locale: Locale, request_id: &str) -> Response {
        self.detail().into_response(locale, request_id)
    }
}

/// A problem's default sentence is a sentence like any other.
impl Localized for Problem {
    fn render(&self, locale: Locale) -> String {
        self.message(locale).to_owned()
    }
}

impl From<Problem> for ProblemDetail {
    fn from(problem: Problem) -> Self {
        problem.detail()
    }
}

/// `verificationRequired`'s pointer to the verification provider (contracts §6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemProvider {
    pub slug: String,
    pub name: String,
    pub verify_label: String,
    pub signup_label: Option<String>,
}

/// `cprAlreadyBound`'s offer (OSO-1606): the MitID verifies another account,
/// and the person who just proved it may move the verification here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemTakeover {
    pub masked_email: String,
    pub token: String,
}

/// One bad field. `path` is dotted and camelCase: `attachments.1.uploadId`.
#[derive(Debug)]
pub struct ProblemField {
    path: String,
    code: Problem,
    message: Option<Box<dyn Localized>>,
}

impl ProblemField {
    /// A field refused with `code`, saying the code's default sentence.
    pub fn new(path: impl Into<String>, code: Problem) -> Self {
        Self {
            path: path.into(),
            code,
            message: None,
        }
    }

    /// The same, with a sentence of the call site's own.
    #[must_use]
    pub fn with_message(mut self, message: impl Localized + 'static) -> Self {
        self.message = Some(Box::new(message));
        self
    }
}

/// A problem as it is answered: the original's `Problem` class. Built from a
/// [`Problem`] (`Problem::X.detail()`), so its code is always the catalogue's.
#[derive(Debug)]
pub struct ProblemDetail {
    code: Problem,
    status: StatusCode,
    message: Option<Box<dyn Localized>>,
    fields: Option<Vec<ProblemField>>,
    retry_after: Option<u64>,
    provider: Option<ProblemProvider>,
    takeover: Option<ProblemTakeover>,
    call_id: Option<i64>,
}

impl ProblemDetail {
    pub fn code(&self) -> Problem {
        self.code
    }

    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// Something more specific than the code's default sentence.
    #[must_use]
    pub fn with_message(mut self, message: impl Localized + 'static) -> Self {
        self.message = Some(Box::new(message));
        self
    }

    /// The status is a DEFAULT of the code: a call site may raise a code at
    /// another status, never invent a code.
    #[must_use]
    pub fn with_status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    /// Adds one bad field. `fields` is `null` on the wire until one is added.
    #[must_use]
    pub fn with_field(mut self, field: ProblemField) -> Self {
        self.fields.get_or_insert_default().push(field);
        self
    }

    /// Sets the bad fields. An empty list is `[]` on the wire, not `null`.
    #[must_use]
    pub fn with_fields(mut self, fields: Vec<ProblemField>) -> Self {
        self.fields = Some(fields);
        self
    }

    /// Seconds until the caller may retry: `retryAfter` in the body and the
    /// `Retry-After` header (D19).
    #[must_use]
    pub fn with_retry_after(mut self, seconds: u64) -> Self {
        self.retry_after = Some(seconds);
        self
    }

    /// `verificationRequired` only.
    #[must_use]
    pub fn with_provider(mut self, provider: ProblemProvider) -> Self {
        self.provider = Some(provider);
        self
    }

    /// `cprAlreadyBound` from the MitID routes only.
    #[must_use]
    pub fn with_takeover(mut self, takeover: ProblemTakeover) -> Self {
        self.takeover = Some(takeover);
        self
    }

    /// `callInProgress` only: the conversation's live call.
    #[must_use]
    pub fn with_call_id(mut self, call_id: i64) -> Self {
        self.call_id = Some(call_id);
        self
    }

    /// `fromCheckViolation`: a named CHECK violation, or one of the tree and
    /// members-only guards that raise as one (drizzle/0135). Schema-valid and
    /// refused, so 422, with the guard named where it has a code of its own.
    pub fn from_check_violation(constraint: Option<&str>) -> Self {
        let on_parent = |code: Problem| ProblemField::new("parentGroupId", code);
        match constraint {
            Some("groups_max_depth") => Problem::GroupTooDeep
                .detail()
                .with_field(on_parent(Problem::GroupTooDeep)),
            Some("groups_no_cycle") => Problem::GroupCycle
                .detail()
                .with_field(on_parent(Problem::GroupCycle)),
            Some("memberships_parent_required") => Problem::ParentMembershipRequired.detail(),
            Some("groups_parent_live") => Problem::ValidationFailed
                .detail()
                .with_field(on_parent(Problem::NotFound)),
            _ => Problem::ValidationFailed.detail(),
        }
    }

    /// What `toProblem` makes of a refusal by Postgres, by SQLSTATE:
    ///
    /// - `42501`, a row-level-security refusal or an explicit
    ///   `RAISE … ERRCODE = '42501'`: a permission answer, `forbidden`. A read
    ///   denied by RLS returns no rows and never raises, so this is a write
    ///   the route already resolved; it is still a bug to log, because the
    ///   route's gate said yes and the database said no.
    /// - `23514`, a CHECK violation: [`Self::from_check_violation`].
    ///
    /// `None` for anything else: that is an `internalError`. The Postgres
    /// text, which names the table and usually the policy, is never forwarded.
    pub fn from_sqlstate(sqlstate: &str, constraint: Option<&str>) -> Option<Self> {
        match sqlstate {
            POLICY_REFUSAL => Some(Problem::Forbidden.detail()),
            CHECK_VIOLATION => Some(Self::from_check_violation(
                constraint.filter(|name| !name.is_empty()),
            )),
            _ => None,
        }
    }

    /// [`Self::from_sqlstate`] over the driver's error.
    pub fn from_database(error: &sqlx::Error) -> Option<Self> {
        let db = error.as_database_error()?;
        Self::from_sqlstate(db.code()?.as_ref(), db.constraint())
    }

    /// What `toProblem` makes of an error that is only a status: the
    /// framework's own refusals (a body too large, a media type it does not
    /// parse, malformed JSON). A 4xx keeps its status and its message under
    /// `badRequest`; anything else is ours, an `internalError` that says
    /// nothing of what went wrong.
    ///
    /// The original's handler also reads a `Retry-After` header already on
    /// the reply back into a 429 that carries no seconds. There is no reply
    /// to read here: whoever refuses says how long with
    /// `retry_after_seconds`, or [`Self::with_retry_after`].
    pub fn from_status(
        status: StatusCode,
        message: Option<&str>,
        retry_after_seconds: Option<f64>,
    ) -> Self {
        match status {
            StatusCode::PAYLOAD_TOO_LARGE => Problem::PayloadTooLarge.detail(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE => Problem::UnsupportedMediaType.detail(),
            StatusCode::TOO_MANY_REQUESTS => {
                let detail = Problem::RateLimited.detail();
                match retry_after_seconds.and_then(retry_after_seconds_of) {
                    Some(seconds) => detail.with_retry_after(seconds),
                    None => detail,
                }
            }
            _ if status.is_client_error() => {
                let detail = Problem::BadRequest.detail().with_status(status);
                match message.filter(|m| !m.is_empty()) {
                    Some(message) => detail.with_message(message.to_owned()),
                    None => detail,
                }
            }
            _ => Problem::InternalError.detail(),
        }
    }

    fn message_in(&self, locale: Locale) -> String {
        match &self.message {
            Some(message) => message.render(locale),
            None => self.code.message(locale).to_owned(),
        }
    }

    pub fn body(&self, locale: Locale, request_id: &str) -> String {
        let fields = self.fields.as_ref().map(|fields| {
            fields
                .iter()
                .map(|field| FieldBody {
                    path: &field.path,
                    code: field.code.code(),
                    message: match &field.message {
                        Some(message) => message.render(locale),
                        None => field.code.message(locale).to_owned(),
                    },
                })
                .collect()
        });
        to_json(&Failure {
            error: ErrorBody {
                code: self.code.code(),
                message: &self.message_in(locale),
                fields,
                retry_after: self.retry_after,
                provider: self.provider.as_ref(),
                takeover: self.takeover.as_ref(),
                call_id: self.call_id,
            },
            meta: Meta::plain(request_id),
        })
    }

    /// The response `installProblemHandler` sends: the status, the body, and
    /// the two headers a problem sets.
    pub fn into_response(self, locale: Locale, request_id: &str) -> Response {
        let mut response = json(self.status, self.body(locale, request_id));
        if self.status == StatusCode::UNAUTHORIZED {
            // §1.6: `Bearer`, never `Basic`: a `Basic` challenge makes the
            // browser pop its own login dialog over the app.
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        if let Some(seconds) = self.retry_after {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}

/// `readRetryAfterSeconds`: the whole seconds a refusal asks the caller to
/// wait, if it carries a usable number.
pub fn retry_after_seconds_of(seconds: f64) -> Option<u64> {
    // A wait is far below 2^64 seconds; the cast saturates past it.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    (seconds.is_finite() && seconds >= 0.0).then(|| seconds.ceil() as u64)
}

/// `ok(data)` then `finishEnvelope`.
pub fn ok_body<T: Serialize>(data: T, request_id: &str) -> String {
    to_json(&Success {
        data,
        meta: Meta::plain(request_id),
    })
}

pub fn ok<T: Serialize>(data: T, request_id: &str) -> Response {
    json(StatusCode::OK, ok_body(data, request_id))
}

/// A pollable read's document: `ok(data, {state, pollAfterMs})`. `data_json`
/// is the document AS ITS STATE WAS COMPUTED FROM IT (`crate::state`), so the
/// bytes that were hashed are the bytes that are sent. `poll_after_ms` is the
/// cadence after the floor (`platform::Settings::poll_after_ms`).
pub fn ok_polled(data_json: &str, state: &str, poll_after_ms: u64, request_id: &str) -> Response {
    json(
        StatusCode::OK,
        polled_body(data_json, state, poll_after_ms, request_id),
    )
}

fn polled_body(data_json: &str, state: &str, poll_after_ms: u64, request_id: &str) -> String {
    let meta = to_json(&Meta {
        request_id,
        state: Some(state),
        unchanged: None,
        poll_after_ms: Some(poll_after_ms),
    });
    format!(r#"{{"data":{data_json},"meta":{meta}}}"#)
}

/// `unchanged(state, pollAfterMs)`: the answer to `?ifChanged=` while
/// nothing rendered has changed. `state` is the token the CLIENT sent.
pub fn unchanged(state: &str, poll_after_ms: u64, request_id: &str) -> Response {
    json(
        StatusCode::OK,
        unchanged_body(state, poll_after_ms, request_id),
    )
}

fn unchanged_body(state: &str, poll_after_ms: u64, request_id: &str) -> String {
    to_json(&Success {
        data: (),
        meta: Meta {
            request_id,
            state: Some(state),
            unchanged: Some(true),
            poll_after_ms: Some(poll_after_ms),
        },
    })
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

    #[test]
    fn a_polled_document_and_its_unchanged_answer() {
        assert_eq!(
            polled_body("null", "st_74234e98afe7498f", 15_000, "req_x"),
            r#"{"data":null,"meta":{"requestId":"req_x","state":"st_74234e98afe7498f","pollAfterMs":15000}}"#
        );
        assert_eq!(
            unchanged_body("st_1.2-3", 15_000, "req_x"),
            r#"{"data":null,"meta":{"requestId":"req_x","state":"st_1.2-3","unchanged":true,"pollAfterMs":15000}}"#
        );
    }

    #[test]
    fn a_code_names_one_problem() {
        for problem in Problem::ALL {
            assert_eq!(Problem::from_code(problem.code()), Some(*problem));
        }
        assert_eq!(Problem::from_code("badGateway"), None);
    }
}
