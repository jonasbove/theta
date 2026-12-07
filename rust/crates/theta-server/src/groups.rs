//! The group a request is scoped to, and whether this viewer may read what is
//! in it. Ported from `backend/src/http/group-scope.ts`,
//! `backend/src/modules/groups/{ref,access}.ts`, `loadGroupAccessByRef` in
//! `backend/src/data/groups.ts` and the predicates in
//! `backend/src/db/visibility.ts`.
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupRef {
    Id(i64),
    Slug(String),
}

/// `Number.MAX_SAFE_INTEGER`: the largest id the original can address.
pub(crate) const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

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
        // More than 16 significant digits cannot be a safe integer.
        let digits = r.trim_start_matches('0');
        if digits.is_empty() || digits.len() > 16 {
            return None;
        }
        return digits
            .parse::<i64>()
            .ok()
            .filter(|id| *id <= MAX_SAFE_INTEGER)
            .map(GroupRef::Id);
    }
    Some(GroupRef::Slug(r.to_owned()))
}

/// `String.prototype.trim`: Unicode White_Space plus U+FEFF, minus U+0085
/// (which Rust counts as whitespace and JavaScript does not).
pub(crate) fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

/// `groups.privacy_level` (the `privacy_level` enum). A value this side does
/// not know fails to decode, and the request goes to the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum PrivacyLevel {
    PublicGroup,
    PrivateGroup,
    SecretGroup,
}

/// `groups.audience`: who a sub-group is open to (`groups_audience_valid`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum Audience {
    Open,
    MembersOnly,
}

/// `memberships.status` (the `membership_status` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum MembershipStatus {
    Active,
    Pending,
    Banned,
    Invited,
    Expelled,
}

/// The columns of `GroupAccessRow` the ported rules read.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct GroupAccess {
    pub group_id: i64,
    pub parent_id: Option<i64>,
    pub privacy_level: PrivacyLevel,
    pub audience: Audience,
    pub viewer_in_parent: bool,
    /// The viewer's own membership, if any.
    pub status: Option<MembershipStatus>,
    /// Inherited admin over a sub-group, through `effective_memberships`.
    pub viewer_parent_admin: bool,
}

// THE PREDICATES OF `backend/src/db/visibility.ts`, each written once. Every
// statement that uses them binds the viewer as `$1` (NULL when anonymous), and
// every viewer-dependent arm is guarded by `$1::bigint IS NOT NULL`.
// What is spliced in is program text only (a column name, another fragment);
// a value from a request is always a bind parameter.

/// The viewer has an effective membership of `group` that shows its content.
fn content_member(group: &str) -> String {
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
fn group_listed(group: &str) -> String {
    listed_or_member(group, "g.privacy_level <> 'secret_group'")
}

/// `groupExists`: the page rule.
const GROUP_EXISTS: &str = r#"
       AND groups.deleted_at IS NULL
       AND EXISTS (
         SELECT 1 FROM groups g
          WHERE g.id = groups.id
            AND g.deleted_at IS NULL
            AND (g.parent_id IS NULL OR g.audience = 'open'
                 OR ($1::bigint IS NOT NULL AND EXISTS (
                      SELECT 1 FROM effective_memberships xem
                       WHERE xem.user_id = $1::bigint
                         AND xem.group_id IN (g.id, g.parent_id)
                         AND xem.is_content_visible))
                 OR ($1::bigint IS NOT NULL AND EXISTS (
                      SELECT 1 FROM users su
                       WHERE su.id = $1::bigint AND (su.admin OR su.moderator) AND su.deleted_at IS NULL))))
     LIMIT 1"#;

/// The access row of the group selected by `selector` (a WHERE clause over
/// `groups`, with the ref as `$2`), if it passes the page rule.
fn access_query(selector: &str) -> String {
    format!(
        r#"
    SELECT groups.id AS group_id,
           groups.parent_id AS parent_id,
           groups.privacy_level::text AS privacy_level,
           groups.audience AS audience,
           (groups.parent_id IS NOT NULL AND {viewer_in_parent}) AS viewer_in_parent,
           memberships.status::text AS status,
           ($1::bigint IS NOT NULL AND EXISTS (
              SELECT 1 FROM effective_memberships em
               WHERE em.group_id = groups.id
                 AND em.user_id = $1::bigint
                 AND em.is_inherited)) AS viewer_parent_admin
      FROM groups
      LEFT JOIN memberships
        ON memberships.group_id = groups.id AND memberships.user_id = $1::bigint
     WHERE {selector}{GROUP_EXISTS}"#,
        viewer_in_parent = content_member("groups.parent_id")
    )
}

/// `loadGroupAccessByRef`.
pub async fn load_access(
    tx: &mut ViewerTx,
    group: &GroupRef,
) -> Result<Option<GroupAccess>, Error> {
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
            viewer_in_parent: false,
            status: None,
            viewer_parent_admin: false,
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
