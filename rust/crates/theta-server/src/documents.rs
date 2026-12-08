//! A group's documents: the read side of its document tab. From
//! `backend/src/routes/v1/documents.ts`, `backend/src/data/documents.ts`,
//! `serializeDocument` and `documentCapabilities` in
//! `backend/src/modules/documents/`.
//!
//!   GET /groups/{ref}/documents/folders   the shelf: one row per folder (slice 0)
//!   GET /groups/{ref}/documents           the files, newest first, cursor-paged,
//!                                         `?q=` on the title, `?folderId=` (#8)
//!   GET /documents/{id}                   one file at its permanent address (#8)
//!
//! The group-scoped reads take the original's steps, each in its own
//! transaction as there:
//!   1. resolve the session (as the anonymous viewer) and count the request
//!      against the caller's allowance: `request::answer`, before this
//!      handler, for every wired route (`wired::Route::answer`);
//!   2. the group-scope guard: resolve `{ref}` and apply the CONTENT rule,
//!      as the viewer; a miss and a denial are the same 404;
//!   3. (the list) the cursor, read only once the group is known to be
//!      readable: a bad cursor on a group the viewer may not read is the 404;
//!   4. the rows, as the viewer, carrying the content predicate in their own
//!      WHERE clause and running under the RLS policies.
//!
//! `GET /documents/{id}` has no `{ref}`: the group comes from the row, and the
//! row, the group's access row and the media tier are one transaction. The
//! content predicate in its WHERE clause is what makes a document of a group
//! the viewer may not read a 404, byte-identical to one that does not exist:
//! the `documents` policy lets platform staff read every row, the content
//! rule does not.
//!
//! A file's `url` is signed when nothing public shows its upload
//! (`media_url::public_tier`, one statement per page) and plain otherwise.
//! The byte route that honours the signature stays the original's.
//!
//! The guard decides the status code; the predicate and RLS decide the rows.

use crate::db::ViewerTx;
use crate::group_rules::iso_millis;
use crate::groups::{self, GroupAccess, Rule, group_visible};
use crate::media_url::{self, Signer};
use crate::paging::{Cursors, Part, Position, keep_page, limit_of, ok_page, rows_to_fetch};
use crate::problem::{Problem, ok};
use crate::request::Caller;
use crate::users::UserSummary;
use crate::{AppState, Error};
use axum::response::Response;
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::collections::HashSet;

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

    let Some(access) = groups::open(&state.pool, viewer, raw_ref, Rule::Content).await? else {
        return Ok(not_found());
    };

    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let folders = list_folders(&mut tx, access.group_id).await?;
    tx.commit().await?;
    Ok(ok(folders, &caller.request_id))
}

// ------------------------------------------------------------ the documents

/// `Document` on the wire, in the serializer's key order.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: i64,
    pub title: String,
    pub upload_id: i64,
    pub filename: String,
    /// Lowercased, no dot; `None` on a file that never had one.
    pub extension: Option<String>,
    pub filesize: i64,
    /// The media URL of the `full` rendition: signed unless public tier.
    pub url: String,
    /// `None` when the account that published it is gone.
    pub uploaded_by: Option<UserSummary>,
    pub folder: Option<FolderRef>,
    #[serde(serialize_with = "iso_millis")]
    pub created_at: DateTime<Utc>,
    pub can: DocumentCapabilities,
}

/// `DocumentDetail`: a document at its own address carries its group, after
/// everything else (`{...serializeDocument(row), group}`).
#[derive(Debug, Serialize)]
pub struct DocumentDetail {
    #[serde(flatten)]
    pub document: Document,
    pub group: GroupSummary,
}

/// `GroupSummary` (`groupSummary`): the slug is the id as a string.
#[derive(Debug, Serialize)]
pub struct GroupSummary {
    pub id: i64,
    pub slug: String,
    pub name: String,
}

/// `DocumentFolderRef`: one level, the id and the name.
#[derive(Debug, Serialize)]
pub struct FolderRef {
    pub id: i64,
    pub name: String,
}

/// `DocumentCapabilities`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DocumentCapabilities {
    pub delete: bool,
}

/// `documentCapabilities`, THE SAME PREDICATE `DELETE /documents/{id}`
/// enforces (D11): the uploader, or a moderator or admin of the group
/// (`canModerate`). Platform staff are no arm of it, and the anonymous viewer
/// may delete nothing; a missing uploader matches nobody.
pub fn document_capabilities(
    uploaded_by: Option<i64>,
    access: &GroupAccess,
) -> DocumentCapabilities {
    let Some(viewer) = access.viewer else {
        return DocumentCapabilities { delete: false };
    };
    let is_uploader = uploaded_by == Some(viewer);
    DocumentCapabilities {
        delete: is_uploader || access.can_moderate(),
    }
}

/// `MEDIA RENDITION full`: a document is served whole.
const FULL: &str = "full";

/// One row of `documents` with what its wire shape is made from (`DocumentRow`).
#[derive(sqlx::FromRow)]
struct Row {
    id: i64,
    title: String,
    filename: String,
    extension: Option<String>,
    filesize: i64,
    upload_id: i64,
    /// The JOINED uploader: `None` when the account is deleted.
    uploader_id: Option<i64>,
    uploader_name: Option<String>,
    uploader_avatar_upload_id: Option<i64>,
    folder_id: Option<i64>,
    folder_name: Option<String>,
    created_at: DateTime<Utc>,
    /// `created_at::text`: microseconds, for the cursor.
    sort_key: String,
}

/// The columns and joins every document read selects (`columns`,
/// `uploaderJoin`, `folderJoin`). The uploader join carries the
/// `deleted_at` test: a deleted member's name is not served.
const SELECT_DOCUMENTS: &str = r#"
    SELECT documents.id AS id,
           documents.title AS title,
           uploads.original_filename AS filename,
           uploads.extension AS extension,
           uploads.filesize AS filesize,
           documents.upload_id AS upload_id,
           users.id AS uploader_id,
           users.name AS uploader_name,
           users.avatar_upload_id AS uploader_avatar_upload_id,
           documents.folder_id AS folder_id,
           document_folders.name AS folder_name,
           documents.created_at AS created_at,
           documents.created_at::text AS sort_key"#;

const FROM_DOCUMENTS: &str = r#"
      FROM documents
      JOIN uploads ON uploads.id = documents.upload_id"#;

const JOIN_UPLOADER_AND_FOLDER: &str = r#"
      LEFT JOIN users ON users.id = documents.uploaded_by_id AND users.deleted_at IS NULL
      LEFT JOIN document_folders ON document_folders.id = documents.folder_id"#;

impl Row {
    /// `serializeDocument`. `uploaded_by` is who the PERMISSION reads
    /// (`uploadedById ?? uploaderId`).
    fn document(
        self,
        uploaded_by: Option<i64>,
        access: &GroupAccess,
        signer: &Signer<'_>,
        public: &HashSet<i64>,
    ) -> Document {
        let can = document_capabilities(uploaded_by.or(self.uploader_id), access);
        Document {
            url: signer.variant_url(self.upload_id, FULL, public.contains(&self.upload_id)),
            uploaded_by: self.uploader_id.map(|id| {
                // A bot never uploads a document in v1.
                UserSummary::new(
                    id,
                    self.uploader_name.as_deref(),
                    self.uploader_avatar_upload_id,
                    false,
                )
            }),
            folder: match (self.folder_id, self.folder_name) {
                (Some(id), Some(name)) => Some(FolderRef { id, name }),
                _ => None,
            },
            id: self.id,
            title: self.title,
            upload_id: self.upload_id,
            filename: self.filename,
            extension: self.extension,
            filesize: self.filesize,
            created_at: self.created_at,
            can,
        }
    }
}

/// `?folderId=`, THREE STATES (OSO-587, by id since OSO-716).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderFilter {
    /// Omitted: every file, wherever it is filed.
    All,
    /// `?folderId=`: the loose files, in no folder.
    Unfiled,
    /// `?folderId=12`: that folder. One this group does not have matches
    /// nothing: an empty page, not a 404.
    Named(i64),
}

impl FolderFilter {
    /// `folderFilter` after the query schema: `.trim()`, `^\d*$`, then an
    /// id that is a safe integer above zero. `None` is a value the original
    /// refuses with its own 422.
    pub fn parse(raw: Option<&str>) -> Option<Self> {
        let Some(raw) = raw else {
            return Some(Self::All);
        };
        let raw = groups::js_trim(raw);
        if raw.is_empty() {
            return Some(Self::Unfiled);
        }
        if !raw.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        // `Number(raw)`: leading zeros are nothing; past 16 digits it is no
        // safe integer.
        let digits = raw.trim_start_matches('0');
        if digits.is_empty() || digits.len() > 16 {
            return None;
        }
        digits
            .parse::<i64>()
            .ok()
            .filter(|id| *id <= MAX_SAFE_INTEGER)
            .map(Self::Named)
    }

    /// The fingerprint's two parts: the mode from a closed set, and the id.
    fn parts(self) -> (&'static str, String) {
        match self {
            Self::All => ("all", String::new()),
            Self::Unfiled => ("unfiled", String::new()),
            Self::Named(id) => ("named", id.to_string()),
        }
    }
}

/// `Number.MAX_SAFE_INTEGER`.
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// The list's query parameters as the request wrote them, already through
/// the operation's query schema (`wired::Route::accept`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ListQuery<'a> {
    pub q: Option<&'a str>,
    pub folder_id: Option<&'a str>,
    pub limit: Option<&'a str>,
    pub cursor: Option<&'a str>,
}

/// `listDocumentsPage`: one page, keyset-paged on `(created_at DESC, id
/// DESC)`, with `group_visible` in the WHERE clause.
async fn list_documents_page(
    tx: &mut ViewerTx,
    group_id: i64,
    search: Option<&str>,
    folder: FolderFilter,
    limit: u32,
    after: Option<&Position>,
) -> Result<(Vec<Row>, bool, Option<Position>), Error> {
    let viewer = tx.viewer();
    let built = build_list_sql(search.is_some(), folder, after.is_some());
    let mut q = sqlx::query_as::<_, Row>(&built)
        .bind(viewer)
        .bind(group_id)
        .bind(rows_to_fetch(limit));
    if let Some(search) = search {
        // `"%" + search.toLowerCase() + "%"`, unescaped, as the original
        // sends it.
        q = q.bind(format!("%{}%", search.to_lowercase()));
    }
    if let FolderFilter::Named(id) = folder {
        q = q.bind(id);
    }
    if let Some(after) = after {
        q = q.bind(after.key.clone()).bind(after.id);
    }
    let (rows, has_more) = keep_page(q.fetch_all(tx.conn()).await?, limit);
    let last = rows
        .last()
        .map(|row| Position::unpinned(row.sort_key.clone(), row.id));
    Ok((rows, has_more, last))
}

/// The list's statement: `$1` the viewer, `$2` the group, `$3` one row more
/// than the page, then in order the ones the request has: the search
/// pattern, the folder id, the cursor's key and id.
fn build_list_sql(search: bool, folder: FolderFilter, after: bool) -> String {
    let mut next = 4;
    let mut param = || {
        let p = format!("${next}");
        next += 1;
        p
    };
    let mut filters = String::new();
    if search {
        filters.push_str(&format!(
            "\n       AND lower(documents.title) LIKE {}",
            param()
        ));
    }
    match folder {
        FolderFilter::All => {}
        FolderFilter::Unfiled => filters.push_str("\n       AND documents.folder_id IS NULL"),
        FolderFilter::Named(_) => {
            filters.push_str(&format!("\n       AND documents.folder_id = {}", param()));
        }
    }
    if after {
        let key = param();
        let id = param();
        filters.push_str(&format!(
            "\n       AND (documents.created_at, documents.id) < ({key}::timestamptz, {id})"
        ));
    }
    format!(
        "{SELECT_DOCUMENTS}{FROM_DOCUMENTS}{JOIN_UPLOADER_AND_FOLDER}
     WHERE documents.group_id = $2
       AND {visible}{filters}
     ORDER BY documents.created_at DESC, documents.id DESC
     LIMIT $3",
        visible = group_visible("documents.group_id"),
    )
}

/// `GET /groups/{ref}/documents`. `raw_ref` is the DECODED `{ref}`.
pub async fn get_documents(
    state: &AppState,
    caller: Caller,
    raw_ref: &str,
    query: ListQuery<'_>,
) -> Result<Response, Error> {
    // What the original's query schema refuses with its own 422 beyond what
    // the document publishes (`.trim()` before `min(1)`; the folder id's
    // `.refine`): its words, so its answer.
    let search = match query.q {
        None => None,
        Some(raw) => match groups::js_trim(raw) {
            "" => return Err(Error::Unported("a `q` that is empty once trimmed")),
            trimmed => Some(trimmed),
        },
    };
    let Some(folder) = FolderFilter::parse(query.folder_id) else {
        return Err(Error::Unported("a `folderId` that is no safe id"));
    };

    let viewer = caller.viewer();
    let request_id = caller.request_id;
    let locale = caller.locale;
    let refuse = |problem: Problem| problem.into_response(locale, &request_id);

    let Some(access) = groups::open(&state.pool, viewer, raw_ref, Rule::Content).await? else {
        return Ok(refuse(Problem::NotFound));
    };

    let limit = limit_of(query.limit);
    let (mode, folder_part) = folder.parts();
    let cursors = Cursors::of(
        &state.keys,
        &[
            "documents".into(),
            access.group_id.into(),
            Part::Text(search.unwrap_or_default()),
            mode.into(),
            folder_part.as_str().into(),
        ],
    );
    // An empty `?cursor=` is no cursor, as in the original.
    let after = match query.cursor.filter(|raw| !raw.is_empty()) {
        None => None,
        Some(raw) => match cursors.decode(raw) {
            Ok(position) => Some(position),
            Err(problem) => return Ok(refuse(problem)),
        },
    };

    let signer = Signer::now(state);
    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let (rows, has_more, last) = list_documents_page(
        &mut tx,
        access.group_id,
        search,
        folder,
        limit,
        after.as_ref(),
    )
    .await?;
    // ONE tier query for the whole page.
    let uploads: Vec<i64> = rows.iter().map(|row| row.upload_id).collect();
    let public = media_url::public_tier(&mut tx, &uploads).await?;
    tx.commit().await?;

    let documents: Vec<Document> = rows
        .into_iter()
        .map(|row| row.document(None, &access, &signer, &public))
        .collect();
    Ok(ok_page(
        &documents,
        &cursors.page(limit, has_more, last.as_ref()),
        &request_id,
    ))
}

/// `findDocumentById`: one document by id alone, with its group, under the
/// content predicate.
#[derive(sqlx::FromRow)]
struct DetailRow {
    #[sqlx(flatten)]
    row: Row,
    group_id: i64,
    group_name: String,
    /// The RAW column, for the permission: it outlives a deleted account.
    uploaded_by_id: Option<i64>,
}

fn find_document_sql() -> String {
    format!(
        "{SELECT_DOCUMENTS},
           documents.group_id AS group_id,
           groups.name AS group_name,
           documents.uploaded_by_id AS uploaded_by_id{FROM_DOCUMENTS}
      JOIN groups ON groups.id = documents.group_id{JOIN_UPLOADER_AND_FOLDER}
     WHERE documents.id = $2
       AND {visible}
     LIMIT 1",
        visible = group_visible("documents.group_id"),
    )
}

/// `GET /documents/{id}`. `raw_id` has been through the path schema (a
/// plain decimal from 1 to `MAX_SAFE_INTEGER`, 15 digits or more: a shorter
/// one may be a legacy id and is the original's).
pub async fn get_document(
    state: &AppState,
    caller: Caller,
    raw_id: &str,
) -> Result<Response, Error> {
    let Ok(id) = raw_id.parse::<i64>() else {
        return Err(Error::Unported("a document id that is not one"));
    };
    let viewer = caller.viewer();
    let not_found = || Problem::NotFound.into_response(caller.locale, &caller.request_id);

    let signer = Signer::now(state);
    let mut tx = ViewerTx::begin(&state.pool, viewer).await?;
    let found: Option<DetailRow> = sqlx::query_as(&find_document_sql())
        .bind(viewer)
        .bind(id)
        .fetch_optional(tx.conn())
        .await?;
    // Absent, or in a group whose content this viewer may not read: one
    // answer for both (D7).
    let Some(found) = found else {
        tx.commit().await?;
        return Ok(not_found());
    };
    let Some(access) = groups::access_by_id(&mut tx, found.group_id).await? else {
        tx.commit().await?;
        return Ok(not_found());
    };
    let public = media_url::public_tier(&mut tx, &[found.row.upload_id]).await?;
    tx.commit().await?;

    let detail = DetailRow::into_detail(found, &access, &signer, &public);
    Ok(ok(detail, &caller.request_id))
}

impl DetailRow {
    fn into_detail(
        self,
        access: &GroupAccess,
        signer: &Signer<'_>,
        public: &HashSet<i64>,
    ) -> DocumentDetail {
        DocumentDetail {
            document: self
                .row
                .document(self.uploaded_by_id, access, signer, public),
            group: GroupSummary {
                id: self.group_id,
                slug: self.group_id.to_string(),
                name: self.group_name,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_filter_reads_as_the_original_coerces_it() {
        assert_eq!(FolderFilter::parse(None), Some(FolderFilter::All));
        assert_eq!(FolderFilter::parse(Some("")), Some(FolderFilter::Unfiled));
        assert_eq!(
            FolderFilter::parse(Some("12")),
            Some(FolderFilter::Named(12))
        );
        assert_eq!(
            FolderFilter::parse(Some("0012")),
            Some(FolderFilter::Named(12))
        );
        assert_eq!(
            FolderFilter::parse(Some("9007199254740991")),
            Some(FolderFilter::Named(MAX_SAFE_INTEGER))
        );
        for refused in ["0", "000", "9007199254740992", "99999999999999999999", "1a"] {
            assert_eq!(FolderFilter::parse(Some(refused)), None, "{refused:?}");
        }
    }

    #[test]
    fn each_filter_has_its_parameter_and_nothing_else() {
        let plain = build_list_sql(false, FolderFilter::All, false);
        assert!(!plain.contains("$4") && !plain.contains("folder_id IS NULL"));
        let loose = build_list_sql(false, FolderFilter::Unfiled, false);
        assert!(loose.contains("AND documents.folder_id IS NULL") && !loose.contains("$4"));
        let all = build_list_sql(true, FolderFilter::Named(1), true);
        assert!(all.contains("lower(documents.title) LIKE $4"));
        assert!(all.contains("documents.folder_id = $5"));
        assert!(all.contains("(documents.created_at, documents.id) < ($6::timestamptz, $7)"));
        for sql in [&plain, &loose, &all] {
            assert!(sql.contains("ORDER BY documents.created_at DESC, documents.id DESC"));
            assert!(
                sql.contains("em.group_id = documents.group_id"),
                "the content predicate"
            );
        }
    }
}
