//! A person, as the API names them. Ported from
//! `backend/src/modules/users/display-name.ts`.
//!
//! NOT PORTED: `localDisplayName` and `localStoredName`, the same label in
//! the reader's own language for mail and push. They come with the first
//! slice that writes either.

use crate::avatar::{Avatar, avatar};
use crate::db::ViewerTx;
use crate::groups::js_trim;
use crate::locale::{Locale, Localized};
use crate::messages::shared::SharedMessage;
use crate::Error;
use serde::Serialize;
use std::collections::HashMap;

/// `displayName`: the one place a person's label is decided (ruling O-21).
/// The stored name, trimmed; a missing or blank one is `Bruger {id}`. That
/// label is Danish for every reader: it is what the API calls the person,
/// not a sentence written for one viewer.
pub fn display_name(id: i64, name: Option<&str>) -> String {
    match name.map(js_trim).filter(|trimmed| !trimmed.is_empty()) {
        Some(trimmed) => trimmed.to_owned(),
        None => SharedMessage::UnnamedUser { id }.render(Locale::Da),
    }
}

/// `UserSummary`: a person as every other resource names them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserSummary {
    pub id: i64,
    /// `displayName`: never empty.
    pub name: String,
    pub avatar: Avatar,
    pub is_bot: bool,
}

/// `userSummariesByIds` (`backend/src/data/users.ts`): the live accounts
/// among `ids`, in one statement. A deleted account is absent.
pub async fn summaries_by_ids(
    tx: &mut ViewerTx,
    ids: &[i64],
) -> Result<HashMap<i64, UserSummary>, Error> {
    let mut unique: Vec<i64> = ids.iter().copied().filter(|id| *id > 0).collect();
    unique.sort_unstable();
    unique.dedup();
    if unique.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(i64, Option<String>, Option<i64>, bool)> = sqlx::query_as(
        "SELECT id, name, avatar_upload_id, is_bot FROM users
          WHERE users.id = ANY($1) AND users.deleted_at IS NULL",
    )
    .bind(&unique)
    .fetch_all(tx.conn())
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, upload, is_bot)| {
            let name = display_name(id, name.as_deref());
            let summary = UserSummary {
                id,
                avatar: avatar(&name, upload),
                name,
                is_bot,
            };
            (id, summary)
        })
        .collect())
}

/// `lookupUserIds` then `displayName`: the labels `mentionLabelsFor` gives a
/// text's `@[id]` tokens. A deleted account has none, so its token stays.
pub async fn mention_labels(
    tx: &mut ViewerTx,
    ids: &[i64],
) -> Result<HashMap<i64, String>, Error> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(i64, Option<String>)> = sqlx::query_as(
        "SELECT id, name FROM users WHERE users.id = ANY($1) AND users.deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_all(tx.conn())
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name)| (id, display_name(id, name.as_deref())))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_always_has_a_label() {
        assert_eq!(display_name(7, Some("  Mette Jensen ")), "Mette Jensen");
        assert_eq!(display_name(7, None), "Bruger 7");
        assert_eq!(display_name(7, Some("")), "Bruger 7");
        assert_eq!(display_name(7, Some(" \u{a0}\t")), "Bruger 7");
    }
}
