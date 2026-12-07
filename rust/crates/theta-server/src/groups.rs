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
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

/// The columns of `GroupAccessRow` the ported rules read.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct GroupAccess {
    pub group_id: i64,
    pub parent_id: Option<i64>,
    pub privacy_level: String,
    pub audience: String,
    pub viewer_in_parent: bool,
    /// The viewer's own membership status, if any (`active`, `invited`, …).
    pub status: Option<String>,
    /// Inherited admin over a sub-group, through `effective_memberships`.
    pub viewer_parent_admin: bool,
}

const ACCESS_COLUMNS: &str = r#"
    SELECT groups.id AS group_id,
           groups.parent_id AS parent_id,
           groups.privacy_level::text AS privacy_level,
           groups.audience AS audience,
           ($1::bigint IS NOT NULL AND groups.parent_id IS NOT NULL AND EXISTS (
              SELECT 1 FROM effective_memberships em
               WHERE em.group_id = groups.parent_id
                 AND em.user_id = $1::bigint
                 AND em.is_content_visible)) AS viewer_in_parent,
           memberships.status::text AS status,
           ($1::bigint IS NOT NULL AND EXISTS (
              SELECT 1 FROM effective_memberships em
               WHERE em.group_id = groups.id
                 AND em.user_id = $1::bigint
                 AND em.is_inherited)) AS viewer_parent_admin
      FROM groups
      LEFT JOIN memberships
        ON memberships.group_id = groups.id AND memberships.user_id = $1::bigint"#;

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

/// `groupListed`: a slug resolves only for a group the viewer could find in a
/// list, so a secret group's slug is not an oracle for its existence.
const BY_SLUG: &str = r#"
     WHERE lower(groups.legacy_slug) = lower($2)
       AND (EXISTS (
              SELECT 1 FROM groups g
               WHERE g.id = groups.id
                 AND g.deleted_at IS NULL
                 AND g.privacy_level <> 'secret_group'
                 AND (g.parent_id IS NULL OR g.audience = 'open'
                      OR ($1::bigint IS NOT NULL AND app_user_in_group(g.parent_id, $1::bigint))))
            OR ($1::bigint IS NOT NULL AND EXISTS (
              SELECT 1 FROM effective_memberships em
               WHERE em.group_id = groups.id
                 AND em.user_id = $1::bigint
                 AND em.is_content_visible)))"#;

/// `loadGroupAccessByRef`.
pub async fn load_access(
    tx: &mut ViewerTx,
    group: &GroupRef,
) -> Result<Option<GroupAccess>, Error> {
    let viewer = tx.viewer();
    let row = match group {
        GroupRef::Id(id) => {
            sqlx::query_as(&format!(
                "{ACCESS_COLUMNS}\n     WHERE groups.id = $2{GROUP_EXISTS}"
            ))
            .bind(viewer)
            .bind(id)
            .fetch_optional(tx.conn())
            .await?
        }
        GroupRef::Slug(slug) => {
            sqlx::query_as(&format!("{ACCESS_COLUMNS}{BY_SLUG}{GROUP_EXISTS}"))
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
        self.parent_id.is_none() || self.audience == "open" || self.viewer_in_parent
    }

    /// `contentRuleAllows`. No staff arm: see the module comment.
    pub fn content_rule_allows(&self) -> bool {
        (self.privacy_level == "public_group" && self.audience_admits())
            || self.status.as_deref() == Some("active")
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

    fn access(privacy: &str, parent: Option<i64>, audience: &str) -> GroupAccess {
        GroupAccess {
            group_id: 1,
            parent_id: parent,
            privacy_level: privacy.into(),
            audience: audience.into(),
            viewer_in_parent: false,
            status: None,
            viewer_parent_admin: false,
        }
    }

    #[test]
    fn content_rule() {
        assert!(access("public_group", None, "open").content_rule_allows());
        assert!(!access("private_group", None, "open").content_rule_allows());
        assert!(!access("secret_group", None, "open").content_rule_allows());
        // A public members-only sub-group, seen from outside its parent.
        assert!(!access("public_group", Some(2), "members_only").content_rule_allows());
        let mut a = access("public_group", Some(2), "members_only");
        a.viewer_in_parent = true;
        assert!(a.content_rule_allows());
        for status in ["invited", "pending", "expelled"] {
            let mut a = access("private_group", None, "open");
            a.status = Some(status.into());
            assert!(!a.content_rule_allows(), "{status}");
        }
        let mut a = access("private_group", None, "open");
        a.status = Some("active".into());
        assert!(a.content_rule_allows());
        let mut a = access("secret_group", Some(2), "open");
        a.viewer_parent_admin = true;
        assert!(a.content_rule_allows());
    }
}
