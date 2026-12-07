//! `GET /api/v1/me`: the signed-in person, or `null`. Ported from
//! `backend/src/routes/v1/session.ts` (`buildMe`) and the repository
//! functions it reads through.
//!
//! Three things the original proves with this route, and so does this:
//!   1. ANONYMOUS IS A VIEWER. Signed out, or with a session that is revoked,
//!      expired, or whose account is suspended or deleted, the answer is
//!      200 `{"data": null}`: never 401.
//!   2. IT IS POLLABLE: `?ifChanged=<meta.state>` answers `unchanged` while
//!      nothing rendered has changed (`crate::state`).
//!   3. THE STATE IS THE HASH OF THE DOCUMENT ITSELF, so everything the
//!      document renders moves the token by construction.
//!
//! Everything is read as the viewer, in one transaction, under the RLS
//! policies. The original reads the account's own row during the session
//! lookup (`findSessionUser`) and the rest afterwards; here the account is
//! read with the rest, by the id the session resolved to.
//!
//! The statements are the original's, as it sends them (captured with
//! `log_statement`): `unreadNotificationCount`, `unreadSummary`,
//! `groupActivityMarker`, `listGrantedFeatures`; and the account's own
//! columns in one statement where the original has five (`findSessionUser`'s
//! user and verification, `invitationOf`, `hasPassword`,
//! `findDmSharedGroupsOnly`).
//!
//! ONE KNOWN DIFFERENCE: `groupActivity` hashes a timestamp as text, which
//! Postgres writes in the session's time zone. This side's connections are
//! UTC (sqlx sets it); the original's use the database's default. Where that
//! is UTC (the compose file, the recording) the tokens are equal. Elsewhere
//! they differ, and a client that compares them reads its group list once
//! more when it first meets the other side.

use crate::avatar::{Avatar, avatar};
use crate::db::ViewerTx;
use crate::notification_catalogue::{NotificationType, TypeList};
use crate::platform::{Settings, VerificationPolicy};
use crate::problem::{ok_polled, unchanged};
use crate::request::Caller;
use crate::users::display_name;
use crate::{AppState, Error, state};
use axum::response::Response;
use chrono::{DateTime, Utc};
use serde::Serialize;

/// `ME_POLL_AFTER_MS`: the cadence hint. Changing it is a server deploy
/// rather than an app release, which is the point of sending it.
const ME_POLL_AFTER_MS: u64 = 15_000;

/// `USER_FEATURES` in `backend/src/data/user-features.ts`: the experiments
/// the application still knows. A row naming any other is left out.
pub const USER_FEATURES: [&str; 3] = ["news", "channels", "calls"];

/// The ids of the notification types on one of the original's lists
/// (`notification_catalogue`), for a statement that filters by them.
fn types_on(list: TypeList) -> Vec<i32> {
    NotificationType::ALL
        .iter()
        .filter(|kind| kind.is_in(list))
        .map(|kind| kind.id())
        .collect()
}

/// `Me`, in the wire's key order.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Me<'a> {
    id: i64,
    /// `displayName`: never empty.
    name: String,
    /// The stored halves, raw: the editor binds to these.
    first_name: Option<String>,
    last_name: Option<String>,
    email: String,
    has_password: bool,
    avatar: Avatar,
    badges: Badges,
    can: Capabilities,
    locale: Option<String>,
    theme: Option<String>,
    text_size: Option<String>,
    bold_text: Option<bool>,
    high_contrast: Option<bool>,
    dm_shared_groups_only: bool,
    experiments: Vec<String>,
    enabled_experiments: Vec<String>,
    welcome: bool,
    group_activity: Option<String>,
    verification: MeVerification<'a>,
}

/// `BadgeCounts`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Badges {
    unread_notification_count: i32,
    unread_conversation_count: i32,
    unread_message_count: i32,
    /// The DM-inbox signal: not a count, and not in the bell.
    has_unseen_dm_activity: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Capabilities {
    /// `POST /groups` requires a session and nothing else.
    create_group: bool,
    /// `canAdministerSite`: `users.admin` only (ruling O-20). A site
    /// MODERATOR is staff and is not this.
    administer_site: bool,
    /// The column `POST /me/invite-links` reads.
    invite: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MeVerification<'a> {
    is_verified: bool,
    /// How: `mitid` or `theta`. A bot is verified by definition and by no
    /// method.
    method: Option<String>,
    #[serde(flatten)]
    policy: VerificationPolicy<'a>,
}

/// The account's own row: what `findSessionUser` selects of it for `Me`,
/// with `invitationOf`, `hasPassword` and `findDmSharedGroupsOnly`.
#[derive(sqlx::FromRow)]
struct Account {
    name: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    email: String,
    admin: bool,
    avatar_upload_id: Option<i64>,
    locale: Option<String>,
    theme: Option<String>,
    text_size: Option<String>,
    bold_text: Option<bool>,
    high_contrast: Option<bool>,
    verification: Option<String>,
    has_password: bool,
    can_invite: bool,
    welcome_pending: bool,
    dm_shared_groups_only: bool,
}

/// `$1` the viewer. The `verification` CASE is `findSessionUser`'s; the
/// `welcome_pending` CASE is `invitationOf`'s (never welcomed AND in no group
/// right now).
const ACCOUNT: &str = r#"
    SELECT users.name AS name,
           users.first_name AS first_name,
           users.last_name AS last_name,
           users.email AS email,
           users.admin AS admin,
           users.avatar_upload_id AS avatar_upload_id,
           users.locale::text AS locale,
           users.theme::text AS theme,
           users.text_size::text AS text_size,
           users.bold_text AS bold_text,
           users.high_contrast AS high_contrast,
           (CASE
              WHEN EXISTS (SELECT 1 FROM user_profiles vp
                            WHERE vp.user_id = users.id AND vp.verified_at IS NOT NULL) THEN 'mitid'
              WHEN EXISTS (SELECT 1 FROM theta_verifications tv
                            WHERE tv.user_id = users.id AND tv.revoked_at IS NULL) THEN 'theta'
              WHEN (SELECT vu.is_bot OR vu.review_account FROM users vu WHERE vu.id = users.id) THEN 'bot'
              ELSE NULL END) AS verification,
           users.password_hash IS NOT NULL AS has_password,
           users.can_invite AS can_invite,
           CASE WHEN users.welcomed_at IS NOT NULL THEN false
             ELSE NOT EXISTS (
               SELECT 1 FROM memberships m
                WHERE m.user_id = users.id AND m.status = 'active') END AS welcome_pending,
           COALESCE((SELECT up.dm_shared_groups_only FROM user_profiles up
                      WHERE up.user_id = users.id LIMIT 1), false) AS dm_shared_groups_only
      FROM users
     WHERE users.id = $1
       AND users.deleted_at IS NULL
     LIMIT 1"#;

/// `unreadNotificationCount` with its default scope, the bell: a count of
/// ROWS OF THE LIST, grouped by the list's own collapse key (`collapseKey`),
/// so the badge is the number of things there are to look at. `$1` the
/// viewer, `$2` the bell's types (`BELL_TYPE_IDS`: everything but a direct
/// message, which has its own inbox and badge), `$3`..`$7` the sets the bell
/// collapses: by root post, by event, by type, by group, by post.
const UNREAD_NOTIFICATIONS: &str = r#"
    SELECT count(*)::int AS count
    FROM (
      SELECT 1
      FROM notifications n
      WHERE n.user_id = $1
        AND n.read = false
        AND n.notification_type = ANY($2) AND n.in_bell
      GROUP BY
        CASE WHEN ((n.root_post_id IS NOT NULL AND n.notification_type = ANY($3)) OR (n.data->>'event_id' IS NOT NULL AND n.notification_type = ANY($4)) OR (n.notification_type = ANY($5)) OR (n.group_id IS NOT NULL AND n.notification_type = ANY($6))) THEN NULL ELSE n.id END,
        CASE WHEN (n.root_post_id IS NOT NULL AND n.notification_type = ANY($3)) THEN n.root_post_id END,
        CASE WHEN ((n.root_post_id IS NOT NULL AND n.notification_type = ANY($3)) OR (n.data->>'event_id' IS NOT NULL AND n.notification_type = ANY($4)) OR (n.notification_type = ANY($5)) OR (n.group_id IS NOT NULL AND n.notification_type = ANY($6))) THEN n.notification_type END,
        CASE WHEN (n.root_post_id IS NOT NULL AND n.notification_type = ANY($3)) AND (n.notification_type = ANY($7)) THEN n.post_id END,
        CASE WHEN (n.data->>'event_id' IS NOT NULL AND n.notification_type = ANY($4)) THEN n.data->>'event_id' END,
        CASE WHEN (n.notification_type = ANY($5)) THEN n.read END,
        CASE WHEN (n.group_id IS NOT NULL AND n.notification_type = ANY($6)) THEN n.group_id END,
        CASE WHEN (n.group_id IS NOT NULL AND n.notification_type = ANY($6)) THEN n.read END
    ) g"#;

/// `unreadSummary`: the DM badge. Per seat the viewer holds (pending or
/// accepted, not muted), the messages by somebody else after their read
/// marker: a person's message or one of the three system lines that are news
/// (`NEWS_SYSTEM_CODES`), or a post's card the bell does not already cover.
/// `$1` the viewer.
const UNREAD_DMS: &str = r#"
    SELECT count(*) FILTER (WHERE x.unread > 0 OR x.has_unseen_activity)::int AS conversations,
           COALESCE(sum(x.unread), 0)::int                AS messages,
           bool_or(x.has_unseen_activity)                 AS activity
    FROM (
      SELECT cp.conversation_id, cp.has_unseen_activity, (
        SELECT count(*) FROM messages m
        WHERE m.conversation_id = cp.conversation_id
          AND ((m.kind = 'regular' OR (m.kind = 'system' AND m.action_code IN ('user_left', 'user_rejoined', 'call_missed'))) OR (m.post_id IS NOT NULL AND EXISTS (
    SELECT 1 FROM posts pcp
     WHERE pcp.id = m.post_id
       AND pcp.deleted_at IS NULL
       AND (pcp.hidden_at IS NULL
    OR pcp.author_id = $1
    OR (pcp.staff_hidden_at IS NULL AND (EXISTS (
    SELECT 1 FROM effective_memberships em
    WHERE em.group_id = pcp.group_id
      AND em.user_id = $1
      AND em.effective_role IN ('admin', 'moderator')
  ))))
       AND pcp.author_id IS DISTINCT FROM $1
       AND NOT app_wants_post_notification($1::bigint, pcp.group_id, pcp.event_id IS NOT NULL))))
          AND m.deleted_at IS NULL
          AND m.published_at IS NOT NULL
          AND m.author_id IS DISTINCT FROM $1
          AND m.seq > COALESCE(
            (SELECT m2.seq FROM messages m2 WHERE m2.id = cp.last_read_message_id), 0)
      ) AS unread
      FROM conversation_participants cp
      WHERE cp.user_id = $1
        AND cp.state IN ('pending', 'accepted')
        AND NOT (cp.muted AND (cp.muted_until IS NULL OR cp.muted_until > now()))
    ) AS x"#;

/// `groupActivityMarker`: when somebody else last posted in one of the
/// viewer's groups (their active memberships and the groups they follow), as
/// an opaque token. The newest top-level post their unread count could count:
/// not deleted, not hidden, not their own, published, in a container they may
/// see. `$1` the viewer.
const GROUP_ACTIVITY: &str = r#"
    SELECT left(md5(x.id::text || ':' || x.created_at::text), 16) AS marker
      FROM (
        SELECT m.group_id FROM memberships m WHERE m.user_id = $1 AND m.status = 'active'
        UNION SELECT f.group_id FROM group_follows f WHERE f.user_id = $1
      ) m
      JOIN groups mg ON mg.id = m.group_id AND mg.deleted_at IS NULL
      CROSS JOIN LATERAL (
        SELECT p.id, p.created_at FROM posts p
         WHERE p.group_id = m.group_id
           AND p.deleted_at IS NULL
           AND p.parent_id IS NULL
           AND p.hidden_at IS NULL
           AND (p.author_id IS NULL OR p.author_id <> $1)
           AND (
             p.container_type = 'group'
             OR EXISTS (
               SELECT 1 FROM events pcv
                WHERE pcv.id = p.container_id
                  AND pcv.deleted_at IS NULL
                  AND (
                    CASE WHEN pcv.is_private
                      THEN EXISTS (
                        SELECT 1 FROM event_groups eg
                         WHERE eg.event_id = pcv.id
                           AND EXISTS (
                             SELECT 1 FROM effective_memberships em
                              WHERE em.group_id = eg.group_id
                                AND em.user_id = $1
                                AND em.is_content_visible
                           )
                      )
                      ELSE (EXISTS (
                        SELECT 1 FROM event_groups eg
                         WHERE eg.event_id = pcv.id
                           AND (EXISTS (
                             SELECT 1 FROM groups g
                              WHERE g.id = eg.group_id
                                AND g.deleted_at IS NULL
                                AND g.privacy_level = 'public_group'
                                AND ((g.parent_id IS NULL OR g.audience = 'open') OR app_user_in_group(g.parent_id, $1::bigint))
                           ) OR EXISTS (
                             SELECT 1 FROM effective_memberships em
                              WHERE em.group_id = eg.group_id
                                AND em.user_id = $1
                                AND em.is_content_visible
                           ))
                      ) OR (EXISTS (
                        SELECT 1 FROM event_rsvps ear
                         WHERE ear.event_id = pcv.id
                           AND ear.user_id = $1
                           AND ear.status IN ('going', 'interested')
                      ) AND ((
                        pcv.is_public
                        AND NOT pcv.is_private
                        AND EXISTS (
                          SELECT 1 FROM event_groups epg
                            JOIN groups epgg ON epgg.id = epg.group_id
                           WHERE epg.event_id = pcv.id
                             AND epgg.deleted_at IS NULL
                             AND epgg.allow_public_posts
                             AND (epgg.parent_id IS NULL OR epgg.audience = 'open')
                        )
                      ) OR pcv.groupless)
                        AND NOT EXISTS (SELECT 1 FROM event_removals evr
                                         WHERE evr.event_id = pcv.id AND evr.user_id = $1)))
                    END
                    OR ((pcv.invite_only AND EXISTS (
                      SELECT 1 FROM event_invitees evi
                        JOIN users eviu ON eviu.id = $1
                       WHERE evi.event_id = pcv.id
                         AND evi.email = lower(btrim(eviu.email))
                         AND eviu.active
                         AND NOT eviu.staged
                         AND eviu.deleted_at IS NULL
                    )) AND NOT pcv.groupless)
                    OR COALESCE(pcv.groupless
                       AND (pcv.author_id = $1
                            OR (EXISTS (SELECT 1 FROM event_editors evoe
                                         WHERE evoe.event_id = pcv.id AND evoe.user_id = $1)
                                AND NOT EXISTS (SELECT 1 FROM event_removals evr
                                                 WHERE evr.event_id = pcv.id AND evr.user_id = $1))), false)
                  )
             )
           )
           AND (p.published_at IS NOT NULL OR p.author_id = $1)
         ORDER BY p.created_at DESC
         LIMIT 1
      ) x
     ORDER BY x.created_at DESC, x.id DESC
     LIMIT 1"#;

/// `listGrantedFeatures`: the experiments granted to this person, each with
/// whether they have switched it on. `$1` the viewer.
const GRANTED_FEATURES: &str = r#"
    SELECT feature::text AS feature, opted_in
      FROM user_features
     WHERE user_features.user_id = $1 AND user_features.enabled = true
     ORDER BY user_features.feature"#;

/// `buildMe`, as the transaction's viewer. `None` when the account's row is
/// not there to read, which a session that just resolved rules out short of a
/// deletion in between.
pub async fn build<'a>(
    tx: &mut ViewerTx,
    settings: &'a Settings,
    now: DateTime<Utc>,
) -> Result<Option<Me<'a>>, Error> {
    let Some(id) = tx.viewer() else {
        return Ok(None);
    };
    let Some(account) = sqlx::query_as::<_, Account>(ACCOUNT)
        .bind(id)
        .fetch_optional(tx.conn())
        .await?
    else {
        return Ok(None);
    };
    let unread_notifications: i32 = sqlx::query_scalar(UNREAD_NOTIFICATIONS)
        .bind(id)
        .bind(types_on(TypeList::Bell))
        .bind(types_on(TypeList::Groupable))
        .bind(types_on(TypeList::GroupableByEvent))
        .bind(types_on(TypeList::GroupableByType))
        .bind(types_on(TypeList::GroupableByGroup))
        .bind(types_on(TypeList::GroupableByPost))
        .fetch_one(tx.conn())
        .await?;
    let (conversations, messages, activity): (i32, i32, Option<bool>) = sqlx::query_as(UNREAD_DMS)
        .bind(id)
        .fetch_one(tx.conn())
        .await?;
    let group_activity: Option<String> = sqlx::query_scalar(GROUP_ACTIVITY)
        .bind(id)
        .fetch_optional(tx.conn())
        .await?;
    let granted: Vec<(String, bool)> = sqlx::query_as(GRANTED_FEATURES)
        .bind(id)
        .fetch_all(tx.conn())
        .await?;
    let granted: Vec<(String, bool)> = granted
        .into_iter()
        .filter(|(feature, _)| USER_FEATURES.contains(&feature.as_str()))
        .collect();

    let name = display_name(id, account.name.as_deref());
    Ok(Some(Me {
        id,
        avatar: avatar(&name, account.avatar_upload_id),
        name,
        first_name: account.first_name,
        last_name: account.last_name,
        email: account.email,
        has_password: account.has_password,
        badges: Badges {
            unread_notification_count: unread_notifications,
            unread_conversation_count: conversations,
            unread_message_count: messages,
            has_unseen_dm_activity: activity == Some(true),
        },
        can: Capabilities {
            create_group: true,
            administer_site: account.admin,
            invite: account.can_invite,
        },
        locale: account.locale,
        theme: account.theme,
        text_size: account.text_size,
        bold_text: account.bold_text,
        high_contrast: account.high_contrast,
        dm_shared_groups_only: account.dm_shared_groups_only,
        experiments: granted.iter().map(|(f, _)| f.clone()).collect(),
        enabled_experiments: granted
            .iter()
            .filter(|(_, opted_in)| *opted_in)
            .map(|(f, _)| f.clone())
            .collect(),
        welcome: account.welcome_pending,
        group_activity,
        verification: MeVerification {
            is_verified: account.verification.is_some(),
            method: account.verification.filter(|method| method != "bot"),
            policy: settings.verification_policy(now),
        },
    }))
}

/// The handler. `caller` is who `request::answer` let in, by a session read
/// from the database and never from the session cache (the route is
/// `Freshness::Fresh`); `if_changed` is `?ifChanged=`, if the request
/// carried it.
pub async fn get_me(
    state: &AppState,
    caller: Caller,
    if_changed: Option<&str>,
) -> Result<Response, Error> {
    let request_id = &caller.request_id;
    let settings = state.platform()?;
    let poll_after_ms = settings
        .poll_after_ms(ME_POLL_AFTER_MS)
        .map_err(Error::Unported)?;
    let now = Utc::now();

    let me = match caller.viewer() {
        None => None,
        Some(viewer) => {
            let mut tx = ViewerTx::begin(&state.pool, Some(viewer)).await?;
            let me = build(&mut tx, settings, now).await?;
            tx.commit().await?;
            Some(me.ok_or(Error::Unported(
                "the account's row went away after its session resolved",
            ))?)
        }
    };
    // INFALLIBLE: a struct of strings, numbers and booleans.
    #[allow(clippy::expect_used)]
    let json = serde_json::to_string(&me).expect("Me always serializes");

    // The hash is over the document with any media credential redacted; a
    // hit echoes the token the client sent, which carries its own deadline.
    let content = state::of_payload(&json);
    if let Some(sent) = if_changed
        && state::hit(
            Some(sent),
            &content,
            now.timestamp_millis(),
            state.settings.media_signed_window_seconds,
        )?
    {
        return Ok(unchanged(sent, poll_after_ms, request_id));
    }
    let published = state::published(content, &json)?;
    Ok(ok_polled(&json, &published, poll_after_ms, request_id))
}
