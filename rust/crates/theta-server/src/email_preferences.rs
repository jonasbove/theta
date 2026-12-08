//! `GET /api/v1/email-preferences/{token}`: the e-mail switches behind the
//! link in a notification mail's footer, read WITHOUT a session. From
//! `backend/src/routes/v1/email-preferences.ts` (the `GET`) and
//! `backend/src/modules/notifications/email-token.ts`.
//!
//! The first route under the `signed` declaration: the guard is a no-op on
//! purpose (`visibilityGuard` in define-route.ts) and this handler verifies
//! the credential itself. The TOKEN (the original's word; the glossary's
//! **Signed link**) is the whole credential:
//!
//!   `<user id>.<expiry, unix seconds>.<kid>.<base64url HMAC-SHA256>`
//!
//! signed over `email-preferences:<user id>:<expiry>` under the
//! `email-preferences` key of `kid`, and minted for a year. A malformed,
//! forged, foreign-purpose, unknown-key, expired or deleted-account token is
//! one and the same 404.
//!
//! The steps are the original's (`asTokenHolder`):
//!   1. resolve the caller's session and count the request: `request::answer`,
//!      before this handler. The session decides NOTHING here: whose
//!      preferences are read is the token's alone;
//!   2. verify the token, without the database;
//!   3. one transaction as the token's member with staff rights off (the RLS
//!      viewer is only ever `app.user_id`): the account must not be deleted,
//!      then the stored row, or the defaults when there is none. Nothing is
//!      written: the read stamps no row and creates none.

use chrono::Utc;
use serde::Serialize;

use crate::crypto::{KeyRing, Purpose};
use crate::db::ViewerTx;
use crate::groups::MAX_SAFE_INTEGER;
use crate::problem::{Problem, ok};
use crate::request::Caller;
use crate::{AppState, Error};
use axum::response::Response;

/// `EMAIL_TOKEN_TTL_SECONDS`: an unsubscribe link has to keep working in an
/// old mail.
pub const TOKEN_TTL_SECONDS: i64 = 365 * 24 * 60 * 60;

/// What the token signs.
fn payload(user_id: i64, expires: i64) -> String {
    format!("email-preferences:{user_id}:{expires}")
}

/// `emailPreferencesToken`: a token for `user_id`, minted at `now` (unix
/// seconds), under the ring's active key.
pub fn token_for(keys: &KeyRing, user_id: i64, now: i64) -> String {
    let expires = now + TOKEN_TTL_SECONDS;
    let signed = keys.sign_with_key_id(Purpose::EmailPreferences, &payload(user_id, expires));
    format!("{user_id}.{expires}.{signed}")
}

/// `verifyEmailPreferencesToken`: the user id `token` was minted for, or
/// `None` for anything else, forged, expired and malformed alike. `now` is
/// unix seconds.
///
/// The shape is the original's pattern `^(\d{1,16})\.(\d{1,12})\.(.+)$`: the
/// two numbers are read as numbers (so `007` is user 7, and the signature
/// must be over `7`), and JavaScript's `.` matches no line terminator.
pub fn verify_token(keys: &KeyRing, token: &str, now: i64) -> Option<i64> {
    let mut parts = token.splitn(3, '.');
    let user_id = digits(parts.next()?, 16)?;
    let expires = digits(parts.next()?, 12)?;
    let signed = parts.next()?;
    if signed.is_empty() || signed.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    if user_id <= 0 || user_id > MAX_SAFE_INTEGER || expires <= now {
        return None;
    }
    keys.verify_with_key_id(
        Purpose::EmailPreferences,
        &payload(user_id, expires),
        signed,
    )
    .then_some(user_id)
}

/// 1 to `max` ASCII digits, as a number (16 digits fit an `i64`).
fn digits(text: &str, max: usize) -> Option<i64> {
    if text.is_empty() || text.len() > max || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// `EmailPreferences` on the wire: the e-mail switches and the digest, and
/// nothing else about the member, in the document's key order.
#[derive(Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct EmailPreferences {
    pub email_activity: bool,
    pub email_reactions: bool,
    pub email_mentions: bool,
    pub email_groups: bool,
    pub email_events: bool,
    pub email_moderation: bool,
    pub email_messages: bool,
    pub email_posts: bool,
    pub email_invites: bool,
    pub email_news: bool,
    pub daily_digest: bool,
}

/// `DEFAULT_PREFERENCES` in `backend/src/modules/notifications/policy.ts`, its
/// e-mail part: the digest and messages, the rest off.
pub const DEFAULTS: EmailPreferences = EmailPreferences {
    email_activity: false,
    email_reactions: false,
    email_mentions: false,
    email_groups: false,
    email_events: false,
    email_moderation: false,
    email_messages: true,
    email_posts: false,
    email_invites: false,
    email_news: false,
    daily_digest: true,
};

/// `asTokenHolder` + `current`: the member's switches, or `None` when the
/// account is deleted (or gone).
async fn read_as(state: &AppState, user_id: i64) -> Result<Option<EmailPreferences>, Error> {
    let mut tx = ViewerTx::begin(&state.pool, Some(user_id)).await?;
    // `findUserById`.
    let exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM users WHERE id = $1 AND deleted_at IS NULL LIMIT 1")
            .bind(user_id)
            .fetch_optional(tx.conn())
            .await?;
    if exists.is_none() {
        return Ok(None);
    }
    // `findPreferences`.
    let stored: Option<EmailPreferences> = sqlx::query_as(
        r#"
    SELECT email_activity, email_reactions, email_mentions, email_groups,
           email_events, email_moderation, email_messages, email_posts,
           email_invites,
           -- Consent is a time, not a switch: when the member opted in.
           news_email_opt_in_at IS NOT NULL AS email_news,
           daily_digest
      FROM notification_preferences
     WHERE user_id = $1
     LIMIT 1"#,
    )
    .bind(user_id)
    .fetch_optional(tx.conn())
    .await?;
    tx.commit().await?;
    Ok(Some(stored.unwrap_or(DEFAULTS)))
}

/// The whole operation. `token` is the `{token}` path segment as sent (a
/// percent-escape goes to the original, `wired.rs`);
/// `caller` is who `request::answer` let in, and only its language and
/// request id are used.
pub async fn get_email_preferences(
    state: &AppState,
    caller: Caller,
    token: &str,
) -> Result<Response, Error> {
    let not_found = || Problem::NotFound.into_response(caller.locale, &caller.request_id);
    let Some(user_id) = verify_token(&state.keys, token, Utc::now().timestamp()) else {
        return Ok(not_found());
    };
    match read_as(state, user_id).await? {
        Some(preferences) => Ok(ok(preferences, &caller.request_id)),
        None => Ok(not_found()),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn dev() -> KeyRing {
        KeyRing::dev(b"dev-insecure-master-key-00000000")
    }

    /// 2098-01-01: a token minted then runs out on 2099-01-01.
    const MINTED: i64 = 4_039_372_800;

    /// Computed by the original: `rust/scripts/email/original-tokens.mts
    /// 4039372800000 42 7` under the dev ring.
    #[test]
    fn golden_vectors() {
        let cases = [
            (
                42,
                "42.4070908800.k1.tRL0cmblCHnhJLojfJ6RzqOlmfd3CQVxP9FlibeqOqU",
            ),
            (
                7,
                "7.4070908800.k1.JDIm-1Rlxe5BSCJBMYPqeXuwu71C6ROfLzIVNL2RMzU",
            ),
        ];
        for (user, token) in cases {
            assert_eq!(token_for(&dev(), user, MINTED), token);
            assert_eq!(verify_token(&dev(), token, MINTED), Some(user), "{token}");
        }
    }

    #[test]
    fn only_an_intact_unexpired_token_names_its_member() {
        let keys = dev();
        let good = token_for(&keys, 42, MINTED);
        let expires = MINTED + TOKEN_TTL_SECONDS;
        assert_eq!(verify_token(&keys, &good, expires - 1), Some(42));
        // Expired: the second it runs out is already too late.
        assert_eq!(verify_token(&keys, &good, expires), None);
        // Leading zeros are the same number, signed as such.
        assert_eq!(verify_token(&keys, &format!("0{good}"), MINTED), Some(42));

        let signature = good.rsplit_once('.').unwrap().1;
        let other_purpose = keys.sign_with_key_id(Purpose::MediaUrl, &payload(42, expires));
        // The original's: `original-tokens.mts --purpose media-url 4039372800000 42`.
        assert_eq!(
            format!("42.{expires}.{other_purpose}"),
            "42.4070908800.k1.vIB7qiQH_lr-119zKkUYpv33Jrh0lzwFzK4Fw1AitqQ"
        );
        for bad in [
            String::new(),
            "replay-not-a-token".to_owned(),
            // Another member, the same signature.
            good.replacen("42.", "43.", 1),
            // A later expiry, the same signature.
            good.replacen(&expires.to_string(), &(expires + 1).to_string(), 1),
            // The signature's first character changed: six bits of the
            // MAC (the last one also carries two spare bits, which a
            // lenient decoder would ignore).
            {
                let (head, signature) = good.split_at(good.rfind('.').unwrap() + 1);
                let first = if signature.starts_with('A') { 'B' } else { 'A' };
                format!("{head}{first}{}", &signature[1..])
            },
            // A key id the ring does not have, and no key id at all.
            good.replacen(".k1.", ".k2.", 1),
            good.replacen(".k1.", ".", 1),
            // Signed for another purpose.
            format!("42.{expires}.{other_purpose}"),
            // User 0, a negative one, past MAX_SAFE_INTEGER, too many digits.
            format!("0.{expires}.k1.{signature}"),
            format!("-42.{expires}.k1.{signature}"),
            format!("9007199254740992.{expires}.k1.{signature}"),
            format!("12345678901234567.{expires}.k1.{signature}"),
            format!("42.1234567890123.k1.{signature}"),
            // A line terminator in the signature part.
            format!("{good}\n"),
            format!("{good}\u{2028}"),
            // Padding the original would not have written.
            format!("{good}="),
            // The same 32 bytes in a text the original would not have
            // written: the last character's two spare bits set.
            format!(
                "{}{}",
                &good[..good.len() - 1],
                stray_bits(good.chars().last().unwrap())
            ),
        ] {
            assert_eq!(verify_token(&keys, &bad, MINTED), None, "{bad:?}");
        }
    }

    /// The base64url character with the same high four bits as `c` and the
    /// two low (spare, in a 43-character text) bits set.
    fn stray_bits(c: char) -> char {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let at = ALPHABET.iter().position(|&b| b as char == c).unwrap();
        ALPHABET[at | 0b11] as char
    }

    #[test]
    fn the_defaults_are_the_digest_and_messages() {
        assert_eq!(
            serde_json::to_string(&DEFAULTS).unwrap(),
            r#"{"emailActivity":false,"emailReactions":false,"emailMentions":false,"emailGroups":false,"emailEvents":false,"emailModeration":false,"emailMessages":true,"emailPosts":false,"emailInvites":false,"emailNews":false,"dailyDigest":true}"#
        );
    }
}
