//! What every ported route does before and after its handler: who is asking,
//! may they ask now, and what the answer carries because of that. The
//! original does these in `onRequest` hooks, in this order
//! (`backend/src/server.ts`): the session (`installAuth`), then the request
//! rate limiter (`installRateLimit`).
//!
//! The front door reaches a wired route's handler through `answer` and no
//! other way (`wired::Route::answer`), so declaring a route is enough for it
//! to be counted: the original's limiter is one global hook for the same
//! reason.

use crate::locale::{LOCALE_COOKIE, Locale, request_locale};
use crate::problem::new_request_id;
use crate::session::{self, Freshness, Session};
use crate::shared_state::client_ip::client_ip;
use crate::shared_state::rate_limit::Who;
use crate::{AppState, Error};
use axum::http::{HeaderMap, Method};
use axum::response::Response;
use std::net::IpAddr;

/// What `answer` reads of a request. `wired::Route::answer` fills it: the
/// method is the wired operation's, which is the request's (a route is looked
/// up by the request's method).
#[derive(Clone, Copy, Debug)]
pub struct Incoming<'a> {
    pub method: &'a Method,
    /// The request path, without its query.
    pub path: &'a str,
    pub headers: &'a HeaderMap,
    /// The socket's peer: Node's `socket.remoteAddress`.
    pub peer: IpAddr,
}

/// Who is asking, once they have been let in.
#[derive(Clone, Debug)]
pub struct Caller {
    pub session: Option<Session>,
    pub locale: Locale,
    pub request_id: String,
}

impl Caller {
    /// The RLS viewer; `None` is the anonymous one.
    pub fn viewer(&self) -> Option<i64> {
        self.session.as_ref().map(|s| s.user_id)
    }
}

/// Resolve the session, count the request, and run `handler` if it is inside
/// the allowance; otherwise answer the limiter's 429.
///
/// `Err` means "the original answers this request" (see `crate::Error`), and
/// the original will count it. So a request this side counted and then cannot
/// answer is given back first: counted twice, it would cost the caller two
/// requests and move every later `x-ratelimit-remaining` by one.
pub async fn answer<F, Fut>(
    state: &AppState,
    incoming: &Incoming<'_>,
    freshness: Freshness,
    handler: F,
) -> Result<Response, Error>
where
    F: FnOnce(Caller) -> Fut,
    Fut: Future<Output = Result<Response, Error>>,
{
    let request_id = new_request_id();
    let session = session::resolve(state, incoming.method, incoming.headers, freshness).await?;
    let locale = request_locale(
        session.as_ref().and_then(|s| s.locale),
        crate::http::cookie(incoming.headers, LOCALE_COOKIE).as_deref(),
    );
    let caller = Caller {
        session,
        locale,
        request_id,
    };

    let Some(limiter) = state.shared.limiter else {
        return handler(caller).await;
    };
    let who = match caller.viewer() {
        Some(id) => Who::Viewer(id),
        None => Who::Address(
            client_ip(incoming.peer, incoming.headers, &state.shared.trust_proxy).ok_or(
                Error::Unported("the client address under this TRUST_PROXY and X-Forwarded-For"),
            )?,
        ),
    };
    let Some(verdict) = limiter.count(&state.pool, &who, incoming.path).await? else {
        return handler(caller).await;
    };
    if verdict.refused() {
        eprintln!("rate limit exceeded: {} {}", incoming.method, incoming.path);
        return Ok(verdict.refusal(caller.locale, &caller.request_id));
    }
    match handler(caller).await {
        Ok(mut response) => {
            verdict.stamp(response.headers_mut());
            Ok(response)
        }
        Err(error) => {
            // If the refund fails too, the request stays counted twice: the
            // database is away, and the original is about to say so.
            let _ = limiter.refund(&state.pool, &verdict).await;
            Err(error)
        }
    }
}
