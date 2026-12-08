//! The group a request is scoped to, and whether this viewer may read what is
//! in it. Ported from `backend/src/http/group-scope.ts`,
//! `backend/src/modules/groups/{ref,access,tree}.ts`, `loadGroupAccessByRef`
//! and `isGroupListed` in `backend/src/data/groups.ts`, the predicates in
//! `backend/src/db/visibility.ts`, and the group half of the legacy-id shim
//! (`backend/src/http/legacy-ids.ts`, `backend/src/lib/legacy-id.ts`).
//!
//! TWO RULES, and the difference is the privacy model:
//!   exists   the PAGE rule: a private or secret group's shell is readable by
//!            a stranger, because that is how they apply to join it.
//!   content  public, or an effective member: everything beneath the shell.
//! So a private group answers 200 on its page and 404 on its content, and the
//! 404 is the same document a missing group gets (D7).
//!
//! THE CONTENT RULE HAS NO STAFF ARM. Platform staff are not members; the RLS
//! policies would let them through (`OR app_is_staff()`), the rule does not.
//!
//! The original builds a different SQL text for an anonymous viewer. Here it
//! is one statement with a nullable `$1`: every viewer-dependent arm is
//! guarded by `$1::bigint IS NOT NULL`, which is what the anonymous text omits.

use crate::Error;
use crate::db::ViewerTx;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

pub mod shell;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupRef {
    Id(i64),
    Slug(String),
}

/// `Number.MAX_SAFE_INTEGER`: the largest id the original can address.
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// `parseGroupRef`. `None` is a 404, never a 400: a malformed ref is a guess
/// at an address and must not answer differently from a good-looking miss.
pub fn parse_group_ref(raw: &str) -> Option<GroupRef> {
    let r = js_trim(raw);
    // JS string length counts UTF-16 code units.
    let len = r.encode_utf16().count();
    if len == 0 || len > 200 {
        return None;
    }
    if r.bytes().all(|b| b.is_ascii_digit()) {
        return safe_id(r).map(GroupRef::Id);
    }
    Some(GroupRef::Slug(r.to_owned()))
}

/// `Number(digits)` for a string of ASCII digits, when it is a safe integer
/// above zero (`Number.isSafeInteger(n) && n > 0`): leading zeros are
/// nothing, and more than 16 significant digits is no safe integer.
pub(crate) fn safe_id(digits: &str) -> Option<i64> {
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let significant = digits.trim_start_matches('0');
    if significant.is_empty() || significant.len() > 16 {
        return None;
    }
    significant
        .parse::<i64>()
        .ok()
        .filter(|id| *id <= MAX_SAFE_INTEGER)
}

/// `String.prototype.trim`: Unicode White_Space plus U+FEFF, minus U+0085
/// (which Rust counts as whitespace and JavaScript does not).
pub(crate) fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

/// `groups.privacy_level` (the `privacy_level` enum). A value this side does
/// not know fails to decode, and the request goes to the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum PrivacyLevel {
    PublicGroup,
    PrivateGroup,
    SecretGroup,
}

/// `groups.audience`: who a sub-group is open to (`groups_audience_valid`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    Open,
    MembersOnly,
}

/// `memberships.status` (the `membership_status` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum MembershipStatus {
    Active,
    Pending,
    Banned,
    Invited,
    Expelled,
}

/// `memberships.role` (the `membership_role` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
    Member,
    Moderator,
    Admin,
}

/// `groups.moderation_mode` (the `moderation_mode` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ModerationMode {
    FlagMode,
    ApprovalMode,
}

/// `groups.documents_who_can_upload` (the `document_upload_policy` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum DocumentUploadPolicy {
    Members,
    ModeratorsOnly,
}

/// `groups.who_can_invite` (the `group_invite_policy` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum InvitePolicy {
    Members,
    Moderators,
    Admins,
}

/// A `jsonb` column as the original's Drizzle reads it (`PgJsonb`'s
/// `mapFromDriverValue`): a value that is itself a JSON STRING is parsed once
/// more. Rows written with an already-serialized value hold their array as a
/// string, and the original serves them as the array.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Jsonb<T>(pub T);

impl<T: serde::de::DeserializeOwned> TryFrom<serde_json::Value> for Jsonb<T> {
    type Error = serde_json::Error;

    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        let value = match value {
            serde_json::Value::String(text) => match serde_json::from_str(&text) {
                Ok(parsed) => parsed,
                Err(_) => serde_json::Value::String(text),
            },
            other => other,
        };
        serde_json::from_value(value).map(Self)
    }
}

impl<T> sqlx::Type<sqlx::Postgres> for Jsonb<T> {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <serde_json::Value as sqlx::Type<sqlx::Postgres>>::type_info()
    }

    fn compatible(ty: &sqlx::postgres::PgTypeInfo) -> bool {
        <serde_json::Value as sqlx::Type<sqlx::Postgres>>::compatible(ty)
    }
}

impl<'r, T: serde::de::DeserializeOwned> sqlx::Decode<'r, sqlx::Postgres> for Jsonb<T> {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let value = <serde_json::Value as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        Ok(Self::try_from(value)?)
    }
}

/// `MAX_GROUP_DEPTH` (`modules/groups/tree.ts`): a group at this depth has no
/// sub-groups.
pub const MAX_GROUP_DEPTH: i32 = 3;

/// THE ACCESS ROW (`GroupAccessRow`): everything a permission decision about
/// one group and one viewer is made from, loaded once by [`open`]. Every rule
/// below is a pure function of it, so two of them cannot disagree about what
/// they read.
#[derive(Clone, Debug, sqlx::FromRow, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupAccess {
    pub group_id: i64,
    pub parent_id: Option<i64>,
    pub privacy_level: PrivacyLevel,
    /// For what is NAMED after the group (the member CSV's filename).
    pub name: String,
    pub requires_approval: bool,
    pub application_questions: Jsonb<Vec<String>>,
    pub moderation_mode: ModerationMode,
    pub documents_who_can_upload: DocumentUploadPolicy,
    /// Read only for a private or secret group (`can_invite`).
    pub who_can_invite: InvitePolicy,
    /// Meaningless when `parent_id` is null.
    pub audience: Audience,
    /// 1 for a top-level group.
    pub depth: i32,
    /// The viewer is an effective member of the DIRECT parent.
    pub viewer_in_parent: bool,
    /// Platform staff: may move a group they can open, and nothing else here.
    pub viewer_is_staff: bool,
    /// The viewer's own membership, if any.
    pub status: Option<MembershipStatus>,
    pub role: Option<MemberRole>,
    /// Inherited admin over a sub-group, through `effective_memberships`.
    #[serde(rename = "parentAdmin")]
    pub viewer_parent_admin: bool,
    /// When the viewer's suspension ends; `None` when none is in force.
    pub suspended_until: Option<DateTime<Utc>>,
    pub suspension_reason: Option<String>,
    /// Who the row was loaded for; `None` is the anonymous viewer. The
    /// original passes this beside the row (`groupCapabilities(access,
    /// viewerId)`); here the row carries it, so a capability cannot be asked
    /// for somebody else.
    #[serde(default)]
    pub viewer: Option<i64>,
}

// THE PREDICATES OF `backend/src/db/visibility.ts`, each written once. Every
// statement that uses them binds the viewer as `$1` (NULL when anonymous), and
// every viewer-dependent arm is guarded by `$1::bigint IS NOT NULL`.
// What is spliced in is program text only (a column name, another fragment);
// a value from a request is always a bind parameter.

/// The viewer has an effective membership of `group` that shows its content.
pub(crate) fn content_member(group: &str) -> String {
    format!(
        "($1::bigint IS NOT NULL AND EXISTS (
            SELECT 1 FROM effective_memberships em
             WHERE em.group_id = {group}
               AND em.user_id = $1::bigint
               AND em.is_content_visible))"
    )
}

/// `audienceAdmits` over the row `g`: a sub-group that is members-only
/// admits the members of its parent.
const AUDIENCE_ADMITS: &str = "(g.parent_id IS NULL OR g.audience = 'open'
            OR ($1::bigint IS NOT NULL AND app_user_in_group(g.parent_id, $1::bigint)))";

/// A live group `g` that is `group`, passes `privacy` (a condition on `g`)
/// and admits the viewer by its audience; or one the viewer is a member of.
fn listed_or_member(group: &str, privacy: &str) -> String {
    format!(
        "(EXISTS (
            SELECT 1 FROM groups g
             WHERE g.id = {group}
               AND g.deleted_at IS NULL
               AND {privacy}
               AND {AUDIENCE_ADMITS})
          OR {member})",
        member = content_member(group)
    )
}

/// `groupVisible(group, viewer)`, the CONTENT rule as a predicate: public and
/// admitted by the audience, or an effective member. For a list query, so the
/// rows are decided by the same rule as the guard's status code.
pub(crate) fn group_visible(group: &str) -> String {
    listed_or_member(group, "g.privacy_level = 'public_group'")
}

/// `groupListed(group, viewer)`: a group the viewer could find in a list.
/// Everything but a secret group, or one the viewer is a member of.
pub(crate) fn group_listed(group: &str) -> String {
    listed_or_member(group, "g.privacy_level <> 'secret_group'")
}

/// The viewer is platform staff (`viewerIsStaffExpr`).
pub(crate) const VIEWER_IS_STAFF: &str = "($1::bigint IS NOT NULL AND EXISTS (
            SELECT 1 FROM users su
             WHERE su.id = $1::bigint AND (su.admin OR su.moderator) AND su.deleted_at IS NULL))";

/// `groupExists(group, viewer)`, the PAGE rule as a predicate: a live group
/// that is top-level or open, or a members-only sub-group seen by a member of
/// it or of its parent, or by platform staff.
pub(crate) fn group_exists(group: &str) -> String {
    format!(
        "EXISTS (
            SELECT 1 FROM groups g
             WHERE g.id = {group}
               AND g.deleted_at IS NULL
               AND (g.parent_id IS NULL OR g.audience = 'open'
                    OR ($1::bigint IS NOT NULL AND EXISTS (
                         SELECT 1 FROM effective_memberships xem
                          WHERE xem.user_id = $1::bigint
                            AND xem.group_id IN (g.id, g.parent_id)
                            AND xem.is_content_visible))
                    OR {VIEWER_IS_STAFF}))"
    )
}

/// The viewer inherits admin over `group` from an ancestor (`parentAdminExpr`).
pub(crate) fn inherited_admin(group: &str) -> String {
    format!(
        "($1::bigint IS NOT NULL AND EXISTS (
            SELECT 1 FROM effective_memberships em
             WHERE em.group_id = {group}
               AND em.user_id = $1::bigint
               AND em.is_inherited))"
    )
}

/// The viewer is an effective member of the group's DIRECT parent
/// (`viewerInParentExpr`), over the row `groups`.
pub(crate) fn viewer_in_parent() -> String {
    format!(
        "(groups.parent_id IS NOT NULL AND {})",
        content_member("groups.parent_id")
    )
}

/// `suspensionInForce` over the viewer's joined `memberships` row.
pub(crate) const SUSPENSION_IN_FORCE: &str = "(memberships.status = 'active' AND memberships.suspended_until IS NOT NULL AND memberships.suspended_until > now())";

/// The viewer's own membership row, joined to `groups`
/// (`viewerMembershipCondition`): no row for the anonymous viewer.
pub(crate) const VIEWER_MEMBERSHIP_JOIN: &str = "LEFT JOIN memberships
        ON memberships.group_id = groups.id AND memberships.user_id = $1::bigint";

/// The access row of the group selected by `selector` (a WHERE clause over
/// `groups`, with the ref as `$2`), if it passes the page rule
/// (`loadAccessWhere`).
fn access_query(selector: &str) -> String {
    format!(
        r#"
    SELECT groups.id AS group_id,
           groups.parent_id AS parent_id,
           groups.privacy_level::text AS privacy_level,
           groups.name AS name,
           groups.requires_approval AS requires_approval,
           groups.application_questions AS application_questions,
           groups.moderation_mode::text AS moderation_mode,
           groups.documents_who_can_upload::text AS documents_who_can_upload,
           groups.who_can_invite::text AS who_can_invite,
           groups.audience AS audience,
           app_group_depth(groups.id)::int AS depth,
           {viewer_in_parent} AS viewer_in_parent,
           {VIEWER_IS_STAFF} AS viewer_is_staff,
           memberships.status::text AS status,
           memberships.role::text AS role,
           {inherited_admin} AS viewer_parent_admin,
           CASE WHEN {SUSPENSION_IN_FORCE} THEN memberships.suspended_until END AS suspended_until,
           CASE WHEN {SUSPENSION_IN_FORCE} THEN memberships.suspension_reason END AS suspension_reason,
           $1::bigint AS viewer
      FROM groups
      {VIEWER_MEMBERSHIP_JOIN}
     WHERE {selector}
       AND groups.deleted_at IS NULL
       AND {exists}
     LIMIT 1"#,
        viewer_in_parent = viewer_in_parent(),
        inherited_admin = inherited_admin("groups.id"),
        exists = group_exists("groups.id"),
    )
}

/// `loadGroupAccessByRef`.
async fn load_access(tx: &mut ViewerTx, group: &GroupRef) -> Result<Option<GroupAccess>, Error> {
    let viewer = tx.viewer();
    let row = match group {
        GroupRef::Id(id) => {
            sqlx::query_as(&access_query("groups.id = $2"))
                .bind(viewer)
                .bind(id)
                .fetch_optional(tx.conn())
                .await?
        }
        // A slug resolves only for a listed group, so a secret group's slug
        // is not an oracle for its existence.
        GroupRef::Slug(slug) => {
            sqlx::query_as(&access_query(&format!(
                "lower(groups.legacy_slug) = lower($2) AND {}",
                group_listed("groups.id")
            )))
            .bind(viewer)
            .bind(slug)
            .fetch_optional(tx.conn())
            .await?
        }
    };
    Ok(row)
}

/// `loadGroupAccess`: the access row of the group with this id, in the
/// caller's transaction, if it passes the page rule. For a route whose group
/// comes from a row rather than from a `{ref}` (`GET /documents/{id}`): no
/// ref to parse and no legacy-id shim.
pub async fn access_by_id(tx: &mut ViewerTx, group_id: i64) -> Result<Option<GroupAccess>, Error> {
    load_access(tx, &GroupRef::Id(group_id)).await
}

/// `LEGACY_ID_LIMIT` (`backend/src/lib/legacy-id.ts`): an id below it is one
/// from before every wire-visible key became a random fifteen-digit number.
const LEGACY_ID_LIMIT: i64 = 100_000_000_000_000;

/// THE LEGACY-ID SHIM, for a group (`backend/src/http/legacy-ids.ts`): a path
/// id of 1 to 14 digits is an OLD id, and is rewritten to the id the group
/// has now before anything else looks at it. Two reads, as there: the mapping
/// as the ANONYMOUS viewer, then whether the group is LISTED to this viewer
/// (`isGroupListed`), because an old number is a guessable address and a
/// secret group opens by one for its own members only. Anything else (no
/// mapping, not listed) leaves the number as it is, and it 404s at the rule
/// like a number nothing ever had.
///
/// Only the `groups` entity is translated here. The lookup route
/// (`GET /legacy-ids/{kind}/{old}`) and the other entities are #18's.
async fn current_group_id(
    pool: &PgPool,
    viewer: Option<i64>,
    raw: &str,
    old: i64,
) -> Result<Option<i64>, Error> {
    // `/^[0-9]{1,14}$/` on the parameter as it arrived.
    let is_old =
        (1..=14).contains(&raw.len()) && raw.bytes().all(|b| b.is_ascii_digit()) && old > 0;
    if !is_old || old >= LEGACY_ID_LIMIT {
        return Ok(None);
    }
    let mut tx = ViewerTx::begin(pool, None).await?;
    let new_id: Option<i64> = sqlx::query_scalar(
        "SELECT new_id FROM legacy_ids WHERE entity = 'groups' AND old_id = $1 LIMIT 1",
    )
    .bind(old)
    .fetch_optional(tx.conn())
    .await?;
    tx.commit().await?;
    let Some(new_id) = new_id else {
        return Ok(None);
    };
    let mut tx = ViewerTx::begin(pool, viewer).await?;
    let listed: Option<i64> = sqlx::query_scalar(&format!(
        "SELECT groups.id FROM groups
          WHERE groups.id = $2 AND groups.deleted_at IS NULL AND {}
          LIMIT 1",
        group_listed("groups.id")
    ))
    .bind(viewer)
    .bind(new_id)
    .fetch_optional(tx.conn())
    .await?;
    tx.commit().await?;
    if listed.is_some() {
        // `legacyIdHit`: upstream deletes the shim when this goes quiet, so a
        // hit Rust answers must still be heard (on stderr, as this side logs).
        eprintln!("legacy id in path: {{\"legacyIdHit\":{{\"entity\":\"groups\"}}}}");
    }
    Ok(listed)
}

/// Which rule a route declares for its group (`x-theta-visibility`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The PAGE rule (`group:exists`): the shell, readable by a stranger.
    Exists,
    /// The CONTENT rule (`group:content`): public, or an effective member.
    Content,
}

/// THE GROUP-SCOPE GUARD (`enforceGroupScope`), and the one way from a
/// `{ref}` to an access row: load this group as this viewer.
///
/// `raw_ref` is the decoded path segment. `None` is the 404, and it is the
/// same for a malformed ref, a group that does not exist, a deleted one, a
/// secret group's slug or old number seen from outside, and (under
/// [`Rule::Content`]) a group whose content the viewer may not read.
///
/// It runs in its own transactions, as the original's guard does: the guard
/// decides the status code, and the reads after it carry their own predicate.
pub async fn open(
    pool: &PgPool,
    viewer: Option<i64>,
    raw_ref: &str,
    rule: Rule,
) -> Result<Option<GroupAccess>, Error> {
    let group = match parse_group_ref(raw_ref) {
        None => return Ok(None),
        Some(GroupRef::Id(id)) => match current_group_id(pool, viewer, raw_ref, id).await? {
            Some(current) => GroupRef::Id(current),
            None => GroupRef::Id(id),
        },
        Some(slug) => slug,
    };
    let mut tx = ViewerTx::begin(pool, viewer).await?;
    let access = load_access(&mut tx, &group).await?;
    tx.commit().await?;
    Ok(access.filter(|a| rule == Rule::Exists || a.content_rule_allows()))
}

/// THE CAPABILITIES (`GroupCapabilities`): the `can` block on the wire, from
/// the same rules the routes apply, so a button a client draws and an
/// operation the API permits cannot diverge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub read_content: bool,
    pub create_post: bool,
    pub comment: bool,
    pub react: bool,
    pub join: bool,
    pub leave: bool,
    pub withdraw: bool,
    pub upload_document: bool,
    pub invite: bool,
    pub moderate: bool,
    pub administer: bool,
    pub create_sub_group: bool,
    #[serde(rename = "move")]
    pub move_group: bool,
}

/// `currentUserMembership`: the viewer's membership as the wire shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentMembership {
    pub status: MembershipStatus,
    /// Elevated to admin for an inherited admin.
    pub role: MemberRole,
    /// No membership row: the viewer administers it from a group above.
    pub is_inherited: bool,
}

// THE RULES of `backend/src/modules/groups/access.ts`. PLATFORM STAFF ARE AN
// ARM OF NONE OF THEM but `move`: a site admin is an ordinary user in every
// group they hold no role in.
impl GroupAccess {
    /// `audienceAdmits`.
    pub fn audience_admits(&self) -> bool {
        self.parent_id.is_none() || self.audience == Audience::Open || self.viewer_in_parent
    }

    /// `contentRuleAllows`. No staff arm: see the module comment.
    pub fn content_rule_allows(&self) -> bool {
        (self.privacy_level == PrivacyLevel::PublicGroup && self.audience_admits())
            || self.status == Some(MembershipStatus::Active)
            || self.viewer_parent_admin
    }

    fn active(&self) -> bool {
        self.status == Some(MembershipStatus::Active)
    }

    /// `effectiveRole`: the viewer's own role, elevated to admin when they
    /// administer a group above.
    pub fn effective_role(&self) -> Option<MemberRole> {
        if self.viewer_parent_admin {
            return Some(MemberRole::Admin);
        }
        if self.active() { self.role } else { None }
    }

    /// `canAdminister`: the rule `app_is_group_admin()` applies in the write
    /// policies.
    pub fn can_administer(&self) -> bool {
        self.effective_role() == Some(MemberRole::Admin)
    }

    /// `canModerate`.
    pub fn can_moderate(&self) -> bool {
        matches!(
            self.effective_role(),
            Some(MemberRole::Admin | MemberRole::Moderator)
        )
    }

    /// `isSuspended`: still a member, and may not take part.
    pub fn is_suspended(&self) -> bool {
        self.active() && self.suspended_until.is_some()
    }

    /// `canParticipate`: an active membership row that is not suspended.
    pub fn can_participate(&self) -> bool {
        self.active() && !self.is_suspended()
    }

    /// `canUploadDocument`.
    pub fn can_upload_document(&self) -> bool {
        self.can_moderate()
            || (self.documents_who_can_upload == DocumentUploadPolicy::Members
                && self.can_participate())
    }

    /// `canInvite`.
    pub fn can_invite(&self) -> bool {
        if self.can_administer() {
            return true;
        }
        // A members-only sub-group stays with its admins: accepting its
        // invitation also joins the parents.
        if self.parent_id.is_some() && self.audience == Audience::MembersOnly {
            return false;
        }
        if self.privacy_level == PrivacyLevel::PublicGroup
            || self.who_can_invite == InvitePolicy::Members
        {
            return self.can_participate();
        }
        self.who_can_invite == InvitePolicy::Moderators && self.can_moderate()
    }

    /// `groupCapabilities`. WRITING NEEDS AN ACTIVE MEMBERSHIP ROW: an
    /// inherited admin may moderate a sub-group they never joined and may not
    /// post in it, which is the distinction the write policies draw.
    pub fn capabilities(&self) -> Capabilities {
        let signed_in = self.viewer.is_some();
        let participates = signed_in && self.can_participate();
        let administers = signed_in && self.can_administer();
        Capabilities {
            read_content: self.content_rule_allows(),
            create_post: participates,
            comment: participates,
            react: participates,
            // An expelled member may apply again, a banned one may not, a
            // pending one already has; a members-only sub-group is joined by
            // its parent's members only.
            join: signed_in
                && self.audience_admits()
                && matches!(
                    self.status,
                    None | Some(MembershipStatus::Expelled | MembershipStatus::Invited)
                ),
            leave: signed_in && self.active(),
            withdraw: signed_in && self.status == Some(MembershipStatus::Pending),
            upload_document: signed_in && self.can_upload_document(),
            invite: signed_in && self.can_invite(),
            moderate: signed_in && self.can_moderate(),
            administer: administers,
            create_sub_group: administers && self.depth < MAX_GROUP_DEPTH,
            move_group: signed_in && (self.can_administer() || self.viewer_is_staff),
        }
    }

    /// `currentUserMembership`: `None` for a viewer with no relationship to
    /// the group, the anonymous one included.
    pub fn current_membership(&self) -> Option<CurrentMembership> {
        if let (Some(status), Some(role)) = (self.status, self.role) {
            let role = if self.viewer_parent_admin {
                MemberRole::Admin
            } else {
                role
            };
            return Some(CurrentMembership {
                status,
                role,
                is_inherited: false,
            });
        }
        self.viewer_parent_admin.then_some(CurrentMembership {
            status: MembershipStatus::Active,
            role: MemberRole::Admin,
            is_inherited: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refs() {
        assert_eq!(
            parse_group_ref("760154783278244"),
            Some(GroupRef::Id(760154783278244))
        );
        assert_eq!(parse_group_ref(" 0042 "), Some(GroupRef::Id(42)));
        assert_eq!(
            parse_group_ref("9007199254740991"),
            Some(GroupRef::Id(MAX_SAFE_INTEGER))
        );
        assert_eq!(
            parse_group_ref("9007199254740992"),
            None,
            "past MAX_SAFE_INTEGER"
        );
        assert_eq!(parse_group_ref("99999999999999999999999999"), None);
        assert_eq!(parse_group_ref("0"), None);
        assert_eq!(parse_group_ref("000"), None);
        assert_eq!(parse_group_ref(""), None);
        assert_eq!(parse_group_ref("   "), None);
        assert_eq!(parse_group_ref(&"a".repeat(201)), None);
        assert_eq!(
            parse_group_ref(&"a".repeat(200)),
            Some(GroupRef::Slug("a".repeat(200)))
        );
        assert_eq!(parse_group_ref("-1"), Some(GroupRef::Slug("-1".into())));
        assert_eq!(parse_group_ref("1e3"), Some(GroupRef::Slug("1e3".into())));
        assert_eq!(
            parse_group_ref("østerbro"),
            Some(GroupRef::Slug("østerbro".into()))
        );
        // 101 astral characters are 202 UTF-16 units.
        assert_eq!(parse_group_ref(&"😀".repeat(101)), None);
    }

    fn access(privacy: PrivacyLevel, parent: Option<i64>, audience: Audience) -> GroupAccess {
        GroupAccess {
            group_id: 1,
            parent_id: parent,
            privacy_level: privacy,
            audience,
            name: "x".into(),
            requires_approval: false,
            application_questions: Jsonb(Vec::new()),
            moderation_mode: ModerationMode::FlagMode,
            documents_who_can_upload: DocumentUploadPolicy::ModeratorsOnly,
            who_can_invite: InvitePolicy::Admins,
            depth: 1,
            viewer_in_parent: false,
            viewer_is_staff: false,
            status: None,
            role: None,
            viewer_parent_admin: false,
            suspended_until: None,
            suspension_reason: None,
            viewer: None,
        }
    }

    #[test]
    fn content_rule() {
        use Audience::{MembersOnly, Open};
        use PrivacyLevel::{PrivateGroup, PublicGroup, SecretGroup};
        assert!(access(PublicGroup, None, Open).content_rule_allows());
        assert!(!access(PrivateGroup, None, Open).content_rule_allows());
        assert!(!access(SecretGroup, None, Open).content_rule_allows());
        // A public members-only sub-group, seen from outside its parent.
        assert!(!access(PublicGroup, Some(2), MembersOnly).content_rule_allows());
        let mut a = access(PublicGroup, Some(2), MembersOnly);
        a.viewer_in_parent = true;
        assert!(a.content_rule_allows());
        for status in [
            MembershipStatus::Invited,
            MembershipStatus::Pending,
            MembershipStatus::Expelled,
            MembershipStatus::Banned,
        ] {
            let mut a = access(PrivateGroup, None, Open);
            a.status = Some(status);
            assert!(!a.content_rule_allows(), "{status:?}");
        }
        let mut a = access(PrivateGroup, None, Open);
        a.status = Some(MembershipStatus::Active);
        assert!(a.content_rule_allows());
        let mut a = access(SecretGroup, Some(2), Open);
        a.viewer_parent_admin = true;
        assert!(a.content_rule_allows());
    }

    /// The content predicate and the listed predicate differ in the privacy
    /// condition only, and neither has a staff arm.
    #[test]
    fn the_predicates_are_composed_from_the_same_parts() {
        let visible = group_visible("document_folders.group_id");
        let listed = group_listed("document_folders.group_id");
        assert!(visible.contains("g.privacy_level = 'public_group'"));
        assert!(listed.contains("g.privacy_level <> 'secret_group'"));
        assert_eq!(
            visible.replace("= 'public_group'", "<> 'secret_group'"),
            listed
        );
        for sql in [&visible, &listed] {
            assert!(sql.contains(AUDIENCE_ADMITS));
            assert!(sql.contains("em.group_id = document_folders.group_id"));
            assert!(!sql.contains("su.admin") && !sql.contains("app_is_staff"));
        }
    }
}
