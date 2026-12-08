//! Events. For now one route: `GET /api/v1/events/{id}/host-groups`, the
//! groups behind an event the viewer cannot open, for the page a stranger
//! lands on from its link. From `backend/src/routes/v1/events.ts` (the route)
//! and `hostGroupsForHiddenEvent` in `backend/src/data/events.ts`.
//!
//! Two statements in one transaction as the viewer, as there:
//!   1. the ids, from `app_event_host_groups` (`drizzle/0136`), a definer
//!      function that reads past RLS: the event's live host groups, leaving
//!      out a secret one the viewer is not an active member of and a
//!      members-only sub-group seen from outside its parent, in hosting
//!      order (`event_groups.created_at`, then the id). Nothing for an event
//!      that does not exist or is deleted;
//!   2. their names, under the viewer's own PAGE rule (`groupExists`), in the
//!      function's order.
//!
//! An empty list is the 404, so a missing event, a deleted one and one whose
//! every host is secret to the viewer are told apart by nobody.
//!
//! NOT PORTED: the legacy-id half of the path (`events/:id` in
//! `backend/src/http/legacy-ids.ts`). An id of 1 to 14 digits is left to the
//! original by the wired table (`wired::path_param`), which translates it.
//! Opening the event itself (`GET /events/{id}`) is #34 and builds on this
//! module.

use crate::db::ViewerTx;
use crate::groups::group_exists;
use crate::groups::shell::{GroupSummary, summary};
use crate::problem::{Problem, ok};
use crate::request::Caller;
use crate::{AppState, Error};
use axum::response::Response;
use std::collections::HashMap;

/// `hostGroupsForHiddenEvent`: the groups the viewer of `tx` may be told
/// host `event_id`, in the function's order. Empty is the caller's 404.
pub async fn host_groups(tx: &mut ViewerTx, event_id: i64) -> Result<Vec<GroupSummary>, Error> {
    let ids: Vec<i64> = sqlx::query_scalar("SELECT group_id FROM app_event_host_groups($1)")
        .bind(event_id)
        .fetch_all(tx.conn())
        .await?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let viewer = tx.viewer();
    let rows: Vec<(i64, String)> = sqlx::query_as(&format!(
        "SELECT groups.id, groups.name FROM groups
          WHERE groups.id = ANY($2) AND groups.deleted_at IS NULL AND {}",
        group_exists("groups.id")
    ))
    .bind(viewer)
    .bind(&ids)
    .fetch_all(tx.conn())
    .await?;
    let names: HashMap<i64, String> = rows.into_iter().collect();
    Ok(ids
        .iter()
        .filter_map(|id| names.get(id).map(|name| summary(*id, name)))
        .collect())
}

/// `GET /events/{id}/host-groups` (`viewerScoped`). `raw_id` is the path
/// parameter the wired table admitted: a positive integer of the document's
/// schema, 15 digits or more.
pub async fn get_host_groups(
    state: &AppState,
    caller: Caller,
    raw_id: &str,
) -> Result<Response, Error> {
    let event_id: i64 = raw_id
        .parse()
        .map_err(|_| Error::Unported("an event id the wired table should have refused"))?;
    let mut tx = ViewerTx::begin(&state.pool, caller.viewer()).await?;
    let groups = host_groups(&mut tx, event_id).await?;
    tx.commit().await?;
    if groups.is_empty() {
        return Ok(Problem::NotFound.into_response(caller.locale, &caller.request_id));
    }
    Ok(ok(groups, &caller.request_id))
}
