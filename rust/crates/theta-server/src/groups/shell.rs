//! `GET /api/v1/groups/{ref}`: a group's SHELL, the document its page opens
//! with. From `backend/src/routes/v1/groups.ts`, `findGroupById`, `columnsFor`
//! and `listSidebarCardGroups` in `backend/src/data/groups.ts`,
//! `serializeGroup` in `backend/src/modules/groups/serialize.ts`,
//! `backend/src/lib/group-sidebar-card.ts`, `lookupUserIds` in
//! `backend/src/data/content.ts`, `backend/src/db/follow-rule.ts` and, for the
//! unread count, `postContainerVisible` and `eventListed` in
//! `backend/src/db/visibility.ts`.
//!
//! The steps are the original's, each in its own transaction as there:
//!   1. the group-scope guard under the PAGE rule ([`super::open`]): a
//!      private or secret group's shell is readable by a stranger;
//!   2. the group's row, the tier of its cover and what its description and
//!      cards render with, as the viewer and under row-level security;
//!   3. the document, a pure function of what was read ([`serialize`]).
//!
//! WHAT THE VIEWER IS TOLD follows two rules in one document: the page rule
//! for the group's own description, settings and counts, and the content rule
//! (`can.readContent`) for the greeting. The counts that row-level security
//! filters (documents, emoji, the queues) are counted as the viewer; the
//! member count is a SECURITY DEFINER aggregate, so a stranger deciding
//! whether to apply to a private group sees its real size.
//!
//! LEFT TO THE ORIGINAL (the handler answers `Err`, and the front door passes
//! the request on): a group document while `THETA_INTEROP` is on, because
//! `joinRequirement` then reads the verification rules, which are not ported.

use axum::response::Response;
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::{
    Audience, Capabilities, DocumentUploadPolicy, GroupAccess, InvitePolicy, Jsonb, MemberRole,
    MembershipStatus, ModerationMode, PrivacyLevel, Rule, VIEWER_MEMBERSHIP_JOIN, content_member,
    group_exists, group_listed, group_visible,
};
use crate::body::{Block, RenderOptions, ResolvedMention, mention_ids_in_text, render_body};
use crate::db::ViewerTx;
use crate::media_url::{
    COVER_VARIANT, SQUARE_VARIANT, SQUARE_VARIANT_2X, Signer, THUMB_VARIANT, THUMB_VARIANT_2X,
    public_tier,
};
use crate::problem::{Problem, ok};
use crate::request::Caller;
use crate::{AppState, Error};

/// `groups.custom_emojis_who_can_add` (the `emoji_add_policy` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum EmojiAddPolicy {
    Members,
    AdminsOnly,
}

/// One stored sidebar card (`GroupSidebarCard`, `lib/group-sidebar-card.ts`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct StoredCard {
    /// Absent on a text card.
    #[serde(default)]
    pub kind: Option<String>,
    pub title: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default, rename = "groupIds")]
    pub group_ids: Option<Vec<i64>>,
}

/// An ancestor the viewer may list, with its own depth.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Ancestor {
    pub id: i64,
    pub name: String,
    pub depth: i32,
}

/// The group's row as this viewer reads it (`GroupRow`), minus the viewer's
/// standing, which is the access row's.
#[derive(Clone, Debug, sqlx::FromRow, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupRow {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub privacy_level: PrivacyLevel,
    pub requires_approval: bool,
    /// The description, or nothing when it is blank; resolved in SQL because
    /// `show_welcome` is computed from the same expression.
    pub welcome_greeting: Option<String>,
    pub application_questions: Jsonb<Vec<String>>,
    pub sidebar_cards: Jsonb<Vec<StoredCard>>,
    pub cover_image_id: Option<i64>,
    pub parent_id: Option<i64>,
    /// Only a parent LISTED to the viewer is named.
    pub parent_name: Option<String>,
    #[sqlx(json)]
    pub ancestors: Vec<Ancestor>,
    pub depth: i32,
    pub audience: Audience,
    pub moderation_mode: ModerationMode,
    pub hidden_tabs: Jsonb<Vec<String>>,
    pub allow_anonymous_posts: bool,
    pub allow_public_posts: bool,
    pub share_posts_in_chat: bool,
    pub share_events_in_chat: bool,
    pub custom_emojis_enabled: bool,
    pub custom_emojis_who_can_add: EmojiAddPolicy,
    pub documents_who_can_upload: DocumentUploadPolicy,
    pub who_can_invite: InvitePolicy,
    pub base_location: Option<String>,
    pub location_lat: Option<f64>,
    pub location_lng: Option<f64>,
    pub member_count: i32,
    pub document_count: i32,
    pub custom_emoji_count: i32,
    pub sub_group_count: i32,
    pub pending_flags_count: i32,
    pub pending_requests_count: i32,
    pub pending_spam_reports_count: i32,
    pub is_favourite: bool,
    pub is_following: bool,
    pub unread_count: i32,
    pub show_welcome: bool,
    /// An `invited` row WITH an invitation still open behind it.
    pub viewer_invited: bool,
    pub created_at: DateTime<Utc>,
}

/// `liveFollowSql` over the row `groups`: the viewer follows it (a public
/// group they are not a member of).
const LIVE_FOLLOW: &str = "($1::bigint IS NOT NULL
        AND EXISTS (SELECT 1 FROM group_follows f WHERE f.group_id = groups.id AND f.user_id = $1::bigint)
        AND groups.deleted_at IS NULL AND groups.privacy_level = 'public_group'
        AND (groups.parent_id IS NULL OR groups.audience = 'open')
        AND NOT EXISTS (SELECT 1 FROM memberships fm
                         WHERE fm.group_id = groups.id AND fm.user_id = $1::bigint AND fm.status = 'active'))";

/// `followSince`: since when a follower's unread count runs; NULL for no
/// follow.
fn follow_since() -> String {
    format!(
        "(CASE WHEN {LIVE_FOLLOW} THEN (
            SELECT COALESCE(f.last_visited_at, f.created_at) FROM group_follows f
             WHERE f.group_id = groups.id AND f.user_id = $1::bigint) END)"
    )
}

/// `postContainerVisible(p.container_type, p.container_id, viewer)` for a
/// SIGNED-IN viewer: a post in the group itself, or one in an event the
/// viewer may list (`eventListed` over the row `pcv`). The unread count is
/// the only reader so far, and it runs for a member or a follower only, so
/// the anonymous form is never evaluated.
fn post_container_visible() -> String {
    format!(
        "(p.container_type = 'group'
          OR EXISTS (
            SELECT 1 FROM events pcv
             WHERE pcv.id = p.container_id
               AND pcv.deleted_at IS NULL
               AND (
                 CASE WHEN pcv.is_private
                   THEN EXISTS (
                     SELECT 1 FROM event_groups eg
                      WHERE eg.event_id = pcv.id
                        AND {member})
                   ELSE (EXISTS (
                     SELECT 1 FROM event_groups eg
                      WHERE eg.event_id = pcv.id
                        AND {visible})
                     OR (EXISTS (
                       SELECT 1 FROM event_rsvps ear
                        WHERE ear.event_id = pcv.id
                          AND ear.user_id = $1::bigint
                          AND ear.status IN ('going', 'interested'))
                       AND ((pcv.is_public
                             AND NOT pcv.is_private
                             AND EXISTS (
                               SELECT 1 FROM event_groups epg
                                 JOIN groups epgg ON epgg.id = epg.group_id
                                WHERE epg.event_id = pcv.id
                                  AND epgg.deleted_at IS NULL
                                  AND epgg.allow_public_posts
                                  AND (epgg.parent_id IS NULL OR epgg.audience = 'open')))
                            OR pcv.groupless)
                       AND NOT EXISTS (SELECT 1 FROM event_removals evr
                                        WHERE evr.event_id = pcv.id AND evr.user_id = $1::bigint)))
                 END
                 OR ((pcv.invite_only AND EXISTS (
                       SELECT 1 FROM event_invitees evi
                         JOIN users eviu ON eviu.id = $1::bigint
                        WHERE evi.event_id = pcv.id
                          AND evi.email = lower(btrim(eviu.email))
                          AND eviu.active
                          AND NOT eviu.staged
                          AND eviu.deleted_at IS NULL))
                     AND NOT pcv.groupless)
                 OR COALESCE(pcv.groupless
                      AND (pcv.author_id = $1::bigint
                           OR (EXISTS (SELECT 1 FROM event_editors evoe
                                        WHERE evoe.event_id = pcv.id AND evoe.user_id = $1::bigint)
                               AND NOT EXISTS (SELECT 1 FROM event_removals evr
                                                WHERE evr.event_id = pcv.id AND evr.user_id = $1::bigint))), false))))",
        member = content_member("eg.group_id"),
        visible = group_visible("eg.group_id")
    )
}

/// `unreadCount`: top-level posts by somebody else, published, not seen, and
/// newer than the viewer's last visit (a member's) or their follow's (a
/// follower's). 0 for everybody else, the anonymous viewer included.
fn unread_count() -> String {
    let follow_since = follow_since();
    format!(
        "(CASE WHEN memberships.status = 'active' OR {follow_since} IS NOT NULL
           THEN (
             SELECT count(*)::int FROM posts p
              WHERE p.group_id = groups.id
                AND p.parent_id IS NULL
                AND p.deleted_at IS NULL
                AND p.hidden_at IS NULL
                AND (p.author_id IS NULL OR p.author_id <> $1::bigint)
                AND NOT EXISTS (SELECT 1 FROM post_reads pr WHERE pr.user_id = $1::bigint AND pr.post_id = p.id)
                AND {container}
                AND (p.published_at IS NOT NULL OR p.author_id = $1::bigint)
                AND p.created_at > CASE WHEN memberships.status = 'active'
                      THEN COALESCE(memberships.last_visited_at, memberships.joined_at, memberships.created_at)
                      ELSE {follow_since}
                    END)
           ELSE 0
         END)",
        container = post_container_visible()
    )
}

/// `findGroupById`: `$1` the viewer, `$2` the group. The row is there only
/// under the page rule, and every count in it is counted as the viewer.
fn find_group_sql() -> String {
    format!(
        r#"
    SELECT groups.id AS id,
           groups.name AS name,
           groups.description AS description,
           groups.privacy_level::text AS privacy_level,
           groups.requires_approval AS requires_approval,
           nullif(btrim(groups.description), '') AS welcome_greeting,
           groups.application_questions AS application_questions,
           groups.sidebar_cards AS sidebar_cards,
           groups.cover_image_id AS cover_image_id,
           groups.parent_id AS parent_id,
           (SELECT p.name FROM groups p
             WHERE p.id = groups.parent_id
               AND {parent_listed}) AS parent_name,
           (SELECT coalesce(
                     json_agg(json_build_object('id', p.id, 'name', p.name, 'depth', a.n + 1 - a.distance)
                              ORDER BY a.distance DESC),
                     '[]'::json)
              FROM (SELECT anc.group_id, anc.distance, count(*) OVER () AS n
                      FROM app_group_ancestors(groups.id) anc) a
              JOIN groups p ON p.id = a.group_id
             WHERE p.deleted_at IS NULL
               AND {parent_listed}) AS ancestors,
           app_group_depth(groups.id)::int AS depth,
           groups.audience AS audience,
           groups.moderation_mode::text AS moderation_mode,
           groups.hidden_tabs AS hidden_tabs,
           groups.allow_anonymous_posts AS allow_anonymous_posts,
           groups.allow_public_posts AS allow_public_posts,
           groups.share_posts_in_chat AS share_posts_in_chat,
           groups.share_events_in_chat AS share_events_in_chat,
           groups.custom_emojis_enabled AS custom_emojis_enabled,
           groups.custom_emojis_who_can_add::text AS custom_emojis_who_can_add,
           groups.documents_who_can_upload::text AS documents_who_can_upload,
           groups.who_can_invite::text AS who_can_invite,
           groups.base_location AS base_location,
           groups.location_lat AS location_lat,
           groups.location_lng AS location_lng,
           app_group_member_count(groups.id)::int AS member_count,
           (SELECT count(*)::int FROM documents d WHERE d.group_id = groups.id) AS document_count,
           (SELECT count(*)::int FROM custom_emojis ce WHERE ce.group_id = groups.id) AS custom_emoji_count,
           (SELECT count(*)::int FROM groups sg
             WHERE sg.parent_id = groups.id AND sg.deleted_at IS NULL
               AND {sub_group_listed}) AS sub_group_count,
           (SELECT count(*)::int FROM moderation_flags f
             WHERE (f.group_id = groups.id OR EXISTS (
                      SELECT 1 FROM posts qp
                        JOIN event_groups qeg ON qeg.event_id = qp.container_id
                       WHERE qp.id = f.post_id
                         AND qp.container_type = 'event'
                         AND qeg.group_id = groups.id))
               AND f.status = 'pending') AS pending_flags_count,
           (SELECT count(*)::int FROM memberships m
             WHERE m.group_id = groups.id AND m.status = 'pending') AS pending_requests_count,
           (CASE WHEN $1::bigint IS NULL THEN 0 ELSE (
              SELECT count(*)::int FROM dm_reports r
               WHERE r.group_id = groups.id
                 AND r.status = 'pending'
                 AND r.reported_user_id IS DISTINCT FROM $1::bigint) END) AS pending_spam_reports_count,
           COALESCE(memberships.status = 'active' AND memberships.is_favourite, false) AS is_favourite,
           {LIVE_FOLLOW} AS is_following,
           {unread_count} AS unread_count,
           COALESCE(
             nullif(btrim(groups.description), '') IS NOT NULL
             AND memberships.status = 'active'
             AND memberships.welcome_dismissed_at IS NULL
             AND memberships.joined_at >= groups.created_at, false) AS show_welcome,
           COALESCE((memberships.status = 'invited' AND EXISTS (
             SELECT 1 FROM invites i
              WHERE i.group_id = groups.id AND i.user_id = memberships.user_id
                AND i.accepted_at IS NULL AND i.declined_at IS NULL)), false) AS viewer_invited,
           groups.created_at AS created_at
      FROM groups
      {VIEWER_MEMBERSHIP_JOIN}
     WHERE groups.id = $2
       AND groups.deleted_at IS NULL
       AND {exists}
     LIMIT 1"#,
        parent_listed = group_listed("p.id"),
        sub_group_listed = group_listed("sg.id"),
        unread_count = unread_count(),
        exists = group_exists("groups.id"),
    )
}

/// `findGroupById`.
pub async fn find_group(tx: &mut ViewerTx, group_id: i64) -> Result<Option<GroupRow>, Error> {
    let viewer = tx.viewer();
    Ok(sqlx::query_as(&find_group_sql())
        .bind(viewer)
        .bind(group_id)
        .fetch_optional(tx.conn())
        .await?)
}

/// A group a list card may name: listed to the viewer, and not deleted.
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardGroup {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
}

/// What the document renders on read beyond the row (`GroupRender`).
#[derive(Clone, Debug, Default)]
pub struct Render {
    /// The accounts the description and the cards mention, as far as they
    /// resolve (`groupMentions`).
    pub mentions: Vec<ResolvedMention>,
    /// The groups the list cards may name (`listSidebarCardGroups`).
    pub card_groups: Vec<CardGroup>,
}

/// A stored card's kind; a card without one is a text card (`cardKind`).
fn card_kind(card: &StoredCard) -> &str {
    card.kind.as_deref().unwrap_or("text")
}

/// `groupRender`: at most two reads, and none for a group whose description
/// mentions nobody and has no list card.
async fn load_render(tx: &mut ViewerTx, row: &GroupRow) -> Result<Render, Error> {
    let texts = row
        .description
        .as_deref()
        .into_iter()
        .chain(row.sidebar_cards.0.iter().filter_map(|c| c.body.as_deref()));
    let mentioned = mention_ids_in_text(texts);
    let mentions = if mentioned.is_empty() {
        Vec::new()
    } else {
        // `lookupUserIds`: a live account by id.
        let rows: Vec<(i64, Option<String>)> =
            sqlx::query_as("SELECT id, name FROM users WHERE id = ANY($1) AND deleted_at IS NULL")
                .bind(&mentioned)
                .fetch_all(tx.conn())
                .await?;
        rows.into_iter()
            .map(|(id, name)| ResolvedMention { id, name })
            .collect()
    };

    let mut ids: Vec<i64> = Vec::new();
    let mut parents: Vec<i64> = Vec::new();
    for card in &row.sidebar_cards.0 {
        match card_kind(card) {
            "subgroups" => parents.push(row.id),
            "groups" => ids.extend(card.group_ids.iter().flatten()),
            _ => {}
        }
    }
    let card_groups = if ids.is_empty() && parents.is_empty() {
        Vec::new()
    } else {
        let viewer = tx.viewer();
        sqlx::query_as(&format!(
            "SELECT groups.id AS id, groups.name AS name, groups.parent_id AS parent_id
               FROM groups
              WHERE groups.deleted_at IS NULL
                AND {listed}
                AND (groups.id = ANY($2) OR groups.parent_id = ANY($3))
              ORDER BY groups.name ASC, groups.id ASC",
            listed = group_listed("groups.id")
        ))
        .bind(viewer)
        .bind(&ids)
        .bind(&parents)
        .fetch_all(tx.conn())
        .await?
    };
    Ok(Render {
        mentions,
        card_groups,
    })
}

// ------------------------------------------------------------ the document

/// `groupSummary`: the only way a group is embedded. `slug` is the id as a
/// string (deprecated; clients route with it).
#[derive(Clone, Debug, Serialize)]
pub struct GroupSummary {
    pub id: i64,
    pub slug: String,
    pub name: String,
}

pub fn summary(id: i64, name: &str) -> GroupSummary {
    GroupSummary {
        id,
        slug: id.to_string(),
        name: name.to_owned(),
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct AncestorSummary {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub depth: i32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SidebarCard {
    pub kind: String,
    pub title: String,
    pub body: String,
    pub body_html: String,
    pub body_blocks: Vec<Block>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<GroupSummary>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_ids: Option<Vec<i64>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Point {
    pub lat: JsNumber,
    pub lng: JsNumber,
}

/// A double as JavaScript prints it in JSON: a whole number has no `.0`.
#[derive(Clone, Copy, Debug)]
pub struct JsNumber(pub f64);

impl Serialize for JsNumber {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // 2^53: below it every whole double is an exact integer.
        if self.0.fract() == 0.0 && self.0.abs() < 9_007_199_254_740_992.0 {
            #[allow(clippy::cast_possible_truncation)]
            return serializer.serialize_i64(self.0 as i64);
        }
        serializer.serialize_f64(self.0)
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerMembership {
    pub status: MembershipStatus,
    pub role: MemberRole,
    /// Present, and true, only for an inherited admin with no row here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_inherited: bool,
    pub is_favourite: bool,
    pub show_welcome: bool,
    pub suspended_until: Option<String>,
    pub suspension_reason: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingCounts {
    pub requests: i32,
    pub flags: i32,
    pub spam_reports: i32,
}

/// The `Group` of the OpenAPI document, in its schema's key order (the
/// original's response serializer writes the keys in that order).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub description_html: Option<String>,
    pub description_blocks: Option<Vec<Block>>,
    pub sidebar_cards: Vec<SidebarCard>,
    pub privacy_level: PrivacyLevel,
    pub welcome_greeting: Option<String>,
    pub requires_approval: bool,
    pub application_questions: Vec<String>,
    pub member_count: i32,
    pub member_count_basis: &'static str,
    pub cover_image_url: Option<String>,
    pub cover_thumb_url: Option<String>,
    #[serde(rename = "coverThumbUrl2x")]
    pub cover_thumb_url_2x: Option<String>,
    pub cover_square_url: Option<String>,
    #[serde(rename = "coverSquareUrl2x")]
    pub cover_square_url_2x: Option<String>,
    pub base_location: Option<String>,
    pub point: Option<Point>,
    pub parent_group: Option<GroupSummary>,
    pub ancestors: Vec<AncestorSummary>,
    pub depth: i32,
    pub audience: Option<Audience>,
    pub sub_group_count: i32,
    pub moderation_mode: ModerationMode,
    pub allow_anonymous_posts: bool,
    pub allow_public_posts: bool,
    pub share_posts_in_chat: bool,
    pub share_events_in_chat: bool,
    pub custom_emojis_enabled: bool,
    pub custom_emojis_who_can_add: EmojiAddPolicy,
    pub documents_who_can_upload: DocumentUploadPolicy,
    pub who_can_invite: InvitePolicy,
    pub document_count: i32,
    pub custom_emoji_count: i32,
    pub is_favourite: bool,
    pub is_following: bool,
    pub unread_count: i32,
    pub hidden_tabs: Vec<String>,
    pub viewer_membership: Option<ViewerMembership>,
    pub can: Capabilities,
    pub pending_counts: Option<PendingCounts>,
    /// Always null here: see the module comment.
    pub join_requirement: Option<()>,
    pub created_at: String,
}

/// `Date.prototype.toISOString`: UTC, milliseconds.
fn iso(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn unported(_: crate::body::Declined) -> Error {
    Error::Unported("a description or card the body renderer declines")
}

/// A group's name is text, not markup (`escapeMarkdown`).
fn escape_markdown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(
            c,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '~' | '|'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// `renderSidebarCards`: a text card is rendered like the description; a list
/// card is a list of links to the groups THIS viewer may see, and is left out
/// when there are none, except for the group's administrators, who edit it.
fn sidebar_cards(row: &GroupRow, render: &Render, admin: bool) -> Result<Vec<SidebarCard>, Error> {
    let mut cards = Vec::new();
    for card in &row.sidebar_cards.0 {
        let kind = card_kind(card);
        if kind == "text" {
            let body = card.body.clone().unwrap_or_default();
            let rendered = render_body(
                &body,
                &RenderOptions {
                    mentions: &render.mentions,
                    ..RenderOptions::default()
                },
            )
            .map_err(unported)?;
            cards.push(SidebarCard {
                kind: kind.to_owned(),
                title: card.title.clone(),
                body,
                body_html: rendered.body_html,
                body_blocks: rendered.body_blocks,
                groups: None,
                group_ids: None,
            });
            continue;
        }
        let listed: Vec<&CardGroup> = match kind {
            "subgroups" => render
                .card_groups
                .iter()
                .filter(|g| g.parent_id == Some(row.id))
                .collect(),
            "groups" => card
                .group_ids
                .iter()
                .flatten()
                .flat_map(|id| render.card_groups.iter().filter(move |g| g.id == *id))
                .collect(),
            // The schema's enum has three kinds; the original cannot
            // serialize a fourth.
            _ => return Err(Error::Unported("a sidebar card of an unknown kind")),
        };
        if listed.is_empty() && !admin {
            continue;
        }
        let markdown = listed
            .iter()
            .map(|g| format!("- [{}](/grupper/{})", escape_markdown(&g.name), g.id))
            .collect::<Vec<_>>()
            .join("\n");
        let rendered = render_body(&markdown, &RenderOptions::default()).map_err(unported)?;
        cards.push(SidebarCard {
            kind: kind.to_owned(),
            title: card.title.clone(),
            body: String::new(),
            body_html: rendered.body_html,
            body_blocks: rendered.body_blocks,
            groups: Some(listed.iter().map(|g| summary(g.id, &g.name)).collect()),
            group_ids: (admin && kind == "groups")
                .then(|| card.group_ids.clone().unwrap_or_default()),
        });
    }
    Ok(cards)
}

/// `serializeGroup`: the document, from the row, the access row and what was
/// resolved for them. Pure: nothing here reads the database or the clock
/// (`signer` carries the instant the URLs are minted at).
///
/// `cover_is_public` comes from [`public_tier`], never from the privacy
/// level this function happens to hold.
pub fn serialize(
    row: &GroupRow,
    access: &GroupAccess,
    cover_is_public: bool,
    render: &Render,
    signer: &Signer<'_>,
) -> Result<Group, Error> {
    // THE CAPABILITY, not a rule asked directly: every field below that reads
    // it is a surface a client draws, and it must agree with the `can` block.
    let can = access.capabilities();
    let cover =
        |variant: &str| signer.variant_url_or_null(row.cover_image_id, variant, cover_is_public);

    let (description_html, description_blocks) = match row.description.as_deref() {
        Some(text) if !crate::body::is_empty(text) => {
            let rendered = render_body(
                text,
                &RenderOptions {
                    mentions: &render.mentions,
                    ..RenderOptions::default()
                },
            )
            .map_err(unported)?;
            (Some(rendered.body_html), Some(rendered.body_blocks))
        }
        _ => (None, None),
    };

    let viewer_membership = access
        .current_membership()
        // An `invited` row whose invitation is gone is no invitation: the
        // page offers a plain join.
        .filter(|m| m.status != MembershipStatus::Invited || row.viewer_invited)
        .map(|m| ViewerMembership {
            status: m.status,
            role: m.role,
            is_inherited: m.is_inherited,
            is_favourite: row.is_favourite,
            show_welcome: row.show_welcome,
            suspended_until: access.suspended_until.map(iso),
            suspension_reason: access.suspension_reason.clone(),
        });

    Ok(Group {
        id: row.id,
        slug: row.id.to_string(),
        name: row.name.clone(),
        description: row.description.clone(),
        description_html,
        description_blocks,
        sidebar_cards: sidebar_cards(row, render, can.administer)?,
        privacy_level: row.privacy_level,
        // A members' surface: it follows the content rule, not the page rule.
        welcome_greeting: if can.read_content {
            row.welcome_greeting.clone()
        } else {
            None
        },
        requires_approval: row.requires_approval,
        application_questions: row.application_questions.0.clone(),
        member_count: row.member_count,
        member_count_basis: "live",
        cover_image_url: cover(COVER_VARIANT),
        cover_thumb_url: cover(THUMB_VARIANT),
        cover_thumb_url_2x: cover(THUMB_VARIANT_2X),
        cover_square_url: cover(SQUARE_VARIANT),
        cover_square_url_2x: cover(SQUARE_VARIANT_2X),
        base_location: row.base_location.clone(),
        point: match (row.location_lat, row.location_lng) {
            (Some(lat), Some(lng)) => Some(Point {
                lat: JsNumber(lat),
                lng: JsNumber(lng),
            }),
            _ => None,
        },
        parent_group: match (row.parent_id, row.parent_name.as_deref()) {
            (Some(id), Some(name)) => Some(summary(id, name)),
            _ => None,
        },
        ancestors: row
            .ancestors
            .iter()
            .map(|a| AncestorSummary {
                id: a.id,
                slug: a.id.to_string(),
                name: a.name.clone(),
                depth: a.depth,
            })
            .collect(),
        depth: row.depth,
        audience: row.parent_id.map(|_| row.audience),
        sub_group_count: row.sub_group_count,
        moderation_mode: row.moderation_mode,
        allow_anonymous_posts: row.allow_anonymous_posts,
        allow_public_posts: row.allow_public_posts,
        share_posts_in_chat: row.share_posts_in_chat,
        share_events_in_chat: row.share_events_in_chat,
        custom_emojis_enabled: row.custom_emojis_enabled,
        custom_emojis_who_can_add: row.custom_emojis_who_can_add,
        documents_who_can_upload: row.documents_who_can_upload,
        who_can_invite: row.who_can_invite,
        document_count: row.document_count,
        custom_emoji_count: row.custom_emoji_count,
        is_favourite: row.is_favourite,
        is_following: row.is_following,
        unread_count: row.unread_count,
        // For every viewer: hiding a tab hides it for everyone.
        hidden_tabs: row.hidden_tabs.0.clone(),
        viewer_membership,
        can,
        // The queues' sizes, for the viewers who can open them.
        pending_counts: can.moderate.then_some(PendingCounts {
            requests: row.pending_requests_count,
            flags: row.pending_flags_count,
            spam_reports: row.pending_spam_reports_count,
        }),
        join_requirement: None,
        created_at: iso(row.created_at),
    })
}

/// The shell of the group `access` was opened for, as its viewer; `None` when
/// the row went away between the guard's transaction and this one.
pub async fn load(
    pool: &PgPool,
    access: &GroupAccess,
    signer: &Signer<'_>,
) -> Result<Option<Group>, Error> {
    let mut tx = ViewerTx::begin(pool, access.viewer).await?;
    let Some(row) = find_group(&mut tx, access.group_id).await? else {
        tx.commit().await?;
        return Ok(None);
    };
    let cover_is_public = match row.cover_image_id {
        Some(cover) => public_tier(&mut tx, &[cover]).await?.contains(&cover),
        None => false,
    };
    let render = load_render(&mut tx, &row).await?;
    tx.commit().await?;
    serialize(&row, access, cover_is_public, &render, signer).map(Some)
}

/// The handler. `raw_ref` is the DECODED `{ref}` path segment; `caller` is
/// who `request::answer` let in.
pub async fn get_group(state: &AppState, caller: Caller, raw_ref: &str) -> Result<Response, Error> {
    let viewer = caller.viewer();
    let not_found = || Problem::NotFound.into_response(caller.locale, &caller.request_id);

    if state.settings.interop {
        return Err(Error::Unported(
            "a group's joinRequirement while THETA_INTEROP is on",
        ));
    }
    let Some(access) = super::open(&state.pool, viewer, raw_ref, Rule::Exists).await? else {
        return Ok(not_found());
    };
    match load(&state.pool, &access, &Signer::now(state)).await? {
        Some(group) => Ok(ok(group, &caller.request_id)),
        None => Ok(not_found()),
    }
}
