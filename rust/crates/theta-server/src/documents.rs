//! `GET /api/v1/groups/{ref}/documents/folders`: the first ported operation.
//! From `backend/src/routes/v1/documents.ts` and `listDocumentFolders` in
//! `backend/src/data/documents.ts`.
//!
//! The steps are the original's, each in its own transaction as there:
//!   1. resolve the session (as the anonymous viewer) and count the request
//!      against the caller's allowance: `request::answer`, before this
//!      handler, for every wired route (`wired::Route::answer`);
//!   2. the group-scope guard: resolve `{ref}` and apply the CONTENT rule,
//!      as the viewer; a miss and a denial are the same 404;
//!   3. the list, as the viewer, carrying the content predicate in its own
//!      WHERE clause and running under the RLS policies.
//!
//! The guard decides the status code; the predicate and RLS decide the rows.

use crate::db::ViewerTx;
use crate::groups::{group_visible, load_access, parse_group_ref};
use crate::problem::{Problem, ok};
use crate::request::Caller;
use crate::{AppState, Error};
use axum::response::Response;
use serde::Serialize;

/// `MAX_FOLDERS`: capped, not paged.
const MAX_FOLDERS: i64 = 200;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct DocumentFolder {
    pub id: i64,
    pub name: String,
    #[serde(rename = "documentCount")]
    #[sqlx(rename = "document_count")]
    pub document_count: i32,
}

/// The list carries the content predicate (`groupVisible`) in its own WHERE
/// clause: `$1` the viewer, `$2` the group, `$3` the cap.
fn list_folders_sql() -> String {
    format!(
        r#"
    SELECT document_folders.id AS id,
           document_folders.name AS name,
           count(documents.id)::int AS document_count
      FROM document_folders
      LEFT JOIN documents ON document_folders.id = documents.folder_id
     WHERE document_folders.group_id = $2
       AND {visible}
     GROUP BY document_folders.id, document_folders.name
     ORDER BY lower(btrim(document_folders.name))
     LIMIT $3"#,
        visible = group_visible("document_folders.group_id")
    )
}

pub async fn list_folders(tx: &mut ViewerTx, group_id: i64) -> Result<Vec<DocumentFolder>, Error> {
    let viewer = tx.viewer();
    Ok(sqlx::query_as(&list_folders_sql())
        .bind(viewer)
        .bind(group_id)
        .bind(MAX_FOLDERS)
        .fetch_all(tx.conn())
        .await?)
}

/// The handler. `raw_ref` is the DECODED `{ref}` path segment; `caller` is
/// who `request::answer` let in.
pub async fn get_folders(
    state: &AppState,
    caller: Caller,
    raw_ref: &str,
) -> Result<Response, Error> {
    let viewer = caller.viewer();
    let not_found = || Problem::NotFound.into_response(caller.locale, &caller.request_id);

    let Some(group) = parse_group_ref(raw_ref) else {
        return Ok(not_found());
    };
    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let access = load_access(&mut tx, &group).await?;
    tx.commit().await?;
    let Some(access) = access.filter(|a| a.content_rule_allows()) else {
        return Ok(not_found());
    };

    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let folders = list_folders(&mut tx, access.group_id).await?;
    tx.commit().await?;
    Ok(ok(folders, &caller.request_id))
}
