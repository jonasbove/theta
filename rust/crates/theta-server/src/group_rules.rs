//! `GET /api/v1/groups/{ref}/rules`: a group's numbered rules, the first
//! cursor-paged collection. From `backend/src/routes/v1/group-rules.ts`,
//! `listGroupRulesPage` in `backend/src/data/group-rules.ts`,
//! `serializeGroupRule` in `backend/src/modules/groups/serialize.ts` and
//! `canAdminister` in `backend/src/modules/groups/access.ts`.
//!
//! READ UNDER THE PAGE RULE (`group:exists`), not the content rule: the rules
//! are what a prospective member reads before applying, so a stranger reads a
//! private group's. What the page rule hides stays hidden with the group, and
//! the 404 is the one a missing group gets: a members-only sub-group seen
//! from outside its parent, a deleted group, and a secret group's slug for
//! anyone who is not in it.
//!
//! The steps are the original's, each in its own transaction as there:
//!   1. resolve the session (as the anonymous viewer);
//!   2. the group-scope guard: resolve `{ref}` under the page rule, as the
//!      viewer; a miss and a denial are the same 404;
//!   3. the cursor, which is only read once the group is known to exist for
//!      this viewer: a bad cursor on a group the page rule refuses is the
//!      404, not a 400;
//!   4. the list, as the viewer, under the `group_rules_select` policy. It
//!      has no predicate of its own beyond the group, as in the original:
//!      the guard decides the status code, the policy decides the rows.
//!
//! `can` on a rule follows the ADMIN line (`canAdminister`): the viewer's own
//! active `admin` row, or the admin role inherited from a group above. A
//! moderator may cite a rule and may not rewrite the list; platform staff are
//! not an arm of it.

use crate::db::ViewerTx;
use crate::groups::{GroupAccess, MembershipStatus, load_access, parse_group_ref};
use crate::http::cookie;
use crate::locale::{LOCALE_COOKIE, request_locale};
use crate::paging::{Cursors, Position, keep_page, limit_of, ok_page, rows_to_fetch};
use crate::problem::{Problem, new_request_id};
use crate::session;
use crate::{AppState, Error};
use axum::http::HeaderMap;
use axum::response::Response;
use chrono::{DateTime, Utc};
use serde::{Serialize, Serializer};

/// `GroupRule` on the wire, in the serializer's key order.
#[derive(Debug, Serialize)]
pub struct GroupRule {
    pub id: i64,
    /// 1..N within the group, without gaps.
    pub position: i32,
    pub title: String,
    pub body: Option<String>,
    #[serde(rename = "createdAt", serialize_with = "iso_millis")]
    pub created_at: DateTime<Utc>,
    pub can: GroupRuleCapabilities,
}

/// What this viewer may do with a rule. Title, body and position are one
/// predicate, and deleting is the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct GroupRuleCapabilities {
    pub edit: bool,
    pub delete: bool,
}

/// `Date.prototype.toISOString`: UTC, milliseconds (cut, not rounded), `Z`.
fn iso_millis<S: Serializer>(at: &DateTime<Utc>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&at.format("%Y-%m-%dT%H:%M:%S%.3fZ"))
}

#[derive(sqlx::FromRow)]
struct Row {
    id: i64,
    position: i32,
    title: String,
    body: Option<String>,
    created_at: DateTime<Utc>,
}

/// One page, keyset-paged on `(position ASC, id ASC)`: `$1` the group, `$2`
/// one row more than the page, and with a cursor `$3` and `$4`, the position
/// (text in the cursor, cast here) and id of the row it follows.
fn list_rules_sql(after: bool) -> String {
    format!(
        r#"
    SELECT group_rules.id AS id,
           group_rules.position AS position,
           group_rules.title AS title,
           group_rules.body AS body,
           group_rules.created_at AS created_at
      FROM group_rules
     WHERE group_rules.group_id = $1{keyset}
     ORDER BY group_rules.position ASC, group_rules.id ASC
     LIMIT $2"#,
        keyset = if after {
            "\n       AND (group_rules.position, group_rules.id) > ($3::int, $4)"
        } else {
            ""
        }
    )
}

/// `listGroupRulesPage`: the rows of one page, whether more follow, and the
/// position of the last row kept.
async fn list_rules_page(
    tx: &mut ViewerTx,
    group_id: i64,
    limit: u32,
    after: Option<&Position>,
) -> Result<(Vec<Row>, bool, Option<Position>), Error> {
    let sql = list_rules_sql(after.is_some());
    let mut query = sqlx::query_as(&sql)
        .bind(group_id)
        .bind(rows_to_fetch(limit));
    if let Some(after) = after {
        query = query.bind(&after.key).bind(after.id);
    }
    let (rows, has_more): (Vec<Row>, bool) = keep_page(query.fetch_all(tx.conn()).await?, limit);
    let last = rows
        .last()
        .map(|row| Position::unpinned(row.position.to_string(), row.id));
    Ok((rows, has_more, last))
}

/// `canAdminister(access)`: an effective admin. The viewer's own row must be
/// active AND an admin's; the role inherited from a group above counts
/// whatever their own row here says.
///
/// The access row of `groups.rs` does not carry the viewer's role yet (the
/// group shell, #7, brings the whole capability set), so the one column this
/// needs is read here, in the guard's transaction like the row itself.
async fn viewer_administers(tx: &mut ViewerTx, access: &GroupAccess) -> Result<bool, Error> {
    if access.viewer_parent_admin {
        return Ok(true);
    }
    let Some(viewer) = tx.viewer() else {
        return Ok(false);
    };
    if access.status != Some(MembershipStatus::Active) {
        return Ok(false);
    }
    let admin: Option<bool> = sqlx::query_scalar(
        "SELECT memberships.role = 'admin' FROM memberships
          WHERE memberships.group_id = $1 AND memberships.user_id = $2",
    )
    .bind(access.group_id)
    .bind(viewer)
    .fetch_optional(tx.conn())
    .await?;
    Ok(admin == Some(true))
}

/// The whole operation. `raw_ref` is the DECODED `{ref}` path segment;
/// `limit` and `cursor` are the query parameters as the request wrote them,
/// already through the operation's query schema.
pub async fn get_rules(
    state: &AppState,
    headers: &HeaderMap,
    raw_ref: &str,
    limit: Option<&str>,
    cursor: Option<&str>,
) -> Result<Response, Error> {
    let request_id = new_request_id();
    let session = session::resolve(state, headers).await?;
    let viewer = session.as_ref().map(|s| s.user_id);
    let locale = request_locale(
        session.as_ref().and_then(|s| s.locale),
        cookie(headers, LOCALE_COOKIE).as_deref(),
    );
    let refuse = |problem: Problem| problem.into_response(locale, &request_id);

    let Some(group) = parse_group_ref(raw_ref) else {
        return Ok(refuse(Problem::NotFound));
    };
    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let Some(access) = load_access(&mut tx, &group).await? else {
        tx.commit().await?;
        return Ok(refuse(Problem::NotFound));
    };
    let administers = viewer_administers(&mut tx, &access).await?;
    tx.commit().await?;

    let limit = limit_of(limit);
    let cursors = Cursors::of(&state.keys, &["groupRules".into(), access.group_id.into()]);
    // An empty `?cursor=` is no cursor, as in the original.
    let after = match cursor.filter(|raw| !raw.is_empty()) {
        None => None,
        Some(raw) => match cursors.decode(raw) {
            Ok(position) => Some(position),
            Err(problem) => return Ok(refuse(problem)),
        },
    };

    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let (rows, has_more, last) =
        list_rules_page(&mut tx, access.group_id, limit, after.as_ref()).await?;
    tx.commit().await?;

    let can = GroupRuleCapabilities {
        edit: administers,
        delete: administers,
    };
    let rules: Vec<GroupRule> = rows
        .into_iter()
        .map(|row| GroupRule {
            id: row.id,
            position: row.position,
            title: row.title,
            body: row.body,
            created_at: row.created_at,
            can,
        })
        .collect();
    Ok(ok_page(
        &rules,
        &cursors.page(limit, has_more, last.as_ref()),
        &request_id,
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn the_keyset_is_only_in_the_query_that_has_a_cursor() {
        let first = list_rules_sql(false);
        let next = list_rules_sql(true);
        assert!(!first.contains("$3") && !first.contains("$4"));
        assert!(next.contains("(group_rules.position, group_rules.id) > ($3::int, $4)"));
        for sql in [&first, &next] {
            assert!(sql.contains("ORDER BY group_rules.position ASC, group_rules.id ASC"));
            // The rows are the policy's to decide: no visibility predicate here.
            assert!(!sql.contains("effective_memberships") && !sql.contains("privacy_level"));
        }
    }

    #[test]
    fn created_at_is_written_as_javascript_writes_a_date() {
        let rule = GroupRule {
            id: 7,
            position: 1,
            title: "Tal pænt".into(),
            body: None,
            // Microseconds in the column; the wire has milliseconds, cut.
            created_at: DateTime::from_timestamp_micros(1_796_660_660_893_999).unwrap(),
            can: GroupRuleCapabilities {
                edit: false,
                delete: false,
            },
        };
        assert_eq!(
            serde_json::to_string(&rule).unwrap(),
            r#"{"id":7,"position":1,"title":"Tal pænt","body":null,"createdAt":"2026-12-07T16:24:20.893Z","can":{"edit":false,"delete":false}}"#
        );
    }
}
