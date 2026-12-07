//! `GET /api/v1/groups/{ref}/documents/folders`: the first ported operation.
//! From `backend/src/routes/v1/documents.ts` and `listDocumentFolders` in
//! `backend/src/data/documents.ts`.
//!
//! The steps are the original's, each in its own transaction as there:
//!   1. resolve the session (as the anonymous viewer);
//!   2. the group-scope guard: resolve `{ref}` and apply the CONTENT rule,
//!      as the viewer; a miss and a denial are the same 404;
//!   3. the list, as the viewer, carrying the content predicate in its own
//!      WHERE clause and running under the RLS policies.
//!
//! The guard decides the status code; the predicate and RLS decide the rows.

use crate::db::ViewerTx;
use crate::groups::{load_access, parse_group_ref};
use crate::http::cookie;
use crate::locale::{LOCALE_COOKIE, request_locale};
use crate::problem::{Problem, new_request_id, ok};
use crate::session::{self, viewer_id};
use crate::{AppState, Error};
use axum::http::HeaderMap;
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

/// `groupVisible(document_folders.group_id, viewer)` inline: public and
/// admitted by the audience, or an effective member.
const LIST_FOLDERS: &str = r#"
    SELECT document_folders.id AS id,
           document_folders.name AS name,
           count(documents.id)::int AS document_count
      FROM document_folders
      LEFT JOIN documents ON document_folders.id = documents.folder_id
     WHERE document_folders.group_id = $2
       AND (EXISTS (
              SELECT 1 FROM groups g
               WHERE g.id = document_folders.group_id
                 AND g.deleted_at IS NULL
                 AND g.privacy_level = 'public_group'
                 AND (g.parent_id IS NULL OR g.audience = 'open'
                      OR ($1::bigint IS NOT NULL AND app_user_in_group(g.parent_id, $1::bigint))))
            OR ($1::bigint IS NOT NULL AND EXISTS (
              SELECT 1 FROM effective_memberships em
               WHERE em.group_id = document_folders.group_id
                 AND em.user_id = $1::bigint
                 AND em.is_content_visible)))
     GROUP BY document_folders.id, document_folders.name
     ORDER BY lower(btrim(document_folders.name))
     LIMIT $3"#;

pub async fn list_folders(
    tx: &mut ViewerTx,
    viewer: Option<i64>,
    group_id: i64,
) -> Result<Vec<DocumentFolder>, Error> {
    Ok(sqlx::query_as(LIST_FOLDERS)
        .bind(viewer)
        .bind(group_id)
        .bind(MAX_FOLDERS)
        .fetch_all(tx.conn())
        .await?)
}

/// The whole operation. `raw_ref` is the DECODED `{ref}` path segment.
pub async fn get_folders(
    state: &AppState,
    headers: &HeaderMap,
    raw_ref: &str,
) -> Result<Response, Error> {
    let request_id = new_request_id();
    let session = session::resolve(state, headers).await?;
    let viewer = viewer_id(session.as_ref());
    let locale = request_locale(
        session.as_ref().and_then(|s| s.locale),
        cookie(headers, LOCALE_COOKIE).as_deref(),
    );
    let not_found = || Problem::NotFound.into_response(locale, &request_id);

    let Some(group) = parse_group_ref(raw_ref) else {
        return Ok(not_found());
    };
    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let access = load_access(&mut tx, viewer, &group).await?;
    tx.commit().await?;
    let Some(access) = access.filter(|a| a.content_rule_allows()) else {
        return Ok(not_found());
    };

    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let folders = list_folders(&mut tx, viewer, access.group_id).await?;
    tx.commit().await?;
    Ok(ok(folders, &request_id))
}
