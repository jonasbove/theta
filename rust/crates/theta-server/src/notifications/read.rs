//! Reading the viewer's own rows: a page of collapsed groups, the raw rows
//! behind them (with the anonymity re-check and the DM excerpts opened), and
//! the batched lookups a page is assembled from. Ported from
//! `backend/src/data/notifications.ts` and `linkedEventIds` in
//! `backend/src/modules/notifications/serialize.ts`.

use super::sql;
use crate::db::ViewerTx;
use crate::dm_crypto::{self, DmError, FieldRef, is_sealed, open_field};
use crate::groups::Jsonb;
use crate::locale::{Locale, Localized};
use crate::messages::shared::SharedMessage;
use crate::notification_catalogue::{NotificationType, TypeList};
use crate::paging::{Position, keep_page, rows_to_fetch};
use crate::Error;
use chrono::{DateTime, Utc};
use serde_json::{Map, Value};
use std::collections::HashMap;

/// `NOTIFICATION_GROUP_MEMBER_LIMIT`: how many member ids one collapsed row
/// carries, the same number `POST /notifications/read` takes.
pub const MEMBER_LIMIT: i32 = 100;

/// `Number.MAX_SAFE_INTEGER`.
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// The ids of the notification types on one of the original's lists.
pub(crate) fn types_on(list: TypeList) -> Vec<i32> {
    NotificationType::ALL
        .iter()
        .filter(|kind| kind.is_in(list))
        .map(|kind| kind.id())
        .collect()
}

/// `$2`..`$7` of the page and the badge.
fn bind_lists<'q>(
    query: sqlx::query::Query<'q, sqlx::Postgres, sqlx::postgres::PgArguments>,
) -> sqlx::query::Query<'q, sqlx::Postgres, sqlx::postgres::PgArguments> {
    query
        .bind(types_on(TypeList::Bell))
        .bind(types_on(TypeList::Groupable))
        .bind(types_on(TypeList::GroupableByEvent))
        .bind(types_on(TypeList::GroupableByType))
        .bind(types_on(TypeList::GroupableByGroup))
        .bind(types_on(TypeList::GroupableByPost))
}

/// `unreadNotificationCount`: the badge `GET /me` shows, a count of the rows
/// of the bell with something unread. 0 for the anonymous viewer.
pub async fn unread_count(tx: &mut ViewerTx) -> Result<i32, Error> {
    let Some(viewer) = tx.viewer() else {
        return Ok(0);
    };
    use sqlx::Row;
    let text = sql::unread_count();
    let row = bind_lists(sqlx::query(&text).bind(viewer))
        .fetch_one(tx.conn())
        .await?;
    Ok(row.try_get(0)?)
}

/// One collapsed row of the bell (`NotificationGroupRow`).
#[derive(Clone, Debug)]
pub struct GroupRow {
    /// The newest member: the row whose text, link and actor the group shows.
    pub primary_id: i64,
    /// Newest first, at most [`MEMBER_LIMIT`].
    pub member_ids: Vec<i64>,
    pub notification_count: i32,
    pub unread_count: i32,
    /// True only when every member is read.
    pub all_read: bool,
}

/// One page of collapsed rows.
pub struct Page {
    pub rows: Vec<GroupRow>,
    pub has_more: bool,
    pub last: Option<Position>,
}

#[derive(sqlx::FromRow)]
struct PageRow {
    primary_id: i64,
    member_ids: Vec<i64>,
    notification_count: i32,
    unread_count: i32,
    all_read: bool,
    max_created_at_text: String,
}

/// `notificationCollapsedPage` over the bell's types.
pub async fn page(
    tx: &mut ViewerTx,
    unread_only: bool,
    limit: u32,
    after: Option<&Position>,
) -> Result<Page, Error> {
    let Some(viewer) = tx.viewer() else {
        return Ok(Page {
            rows: Vec::new(),
            has_more: false,
            last: None,
        });
    };
    let text = sql::page(after.is_some());
    let mut query = bind_lists(sqlx::query(&text).bind(viewer))
        .bind(MEMBER_LIMIT)
        .bind(rows_to_fetch(limit))
        .bind(unread_only);
    if let Some(after) = after {
        query = query.bind(&after.key).bind(after.id);
    }
    use sqlx::FromRow;
    let rows = query
        .fetch_all(tx.conn())
        .await?
        .iter()
        .map(PageRow::from_row)
        .collect::<Result<Vec<_>, _>>()?;
    let (rows, has_more) = keep_page(rows, limit);
    let last = rows
        .last()
        .map(|row| Position::unpinned(row.max_created_at_text.clone(), row.primary_id));
    Ok(Page {
        rows: rows
            .into_iter()
            .map(|row| GroupRow {
                primary_id: row.primary_id,
                member_ids: row.member_ids,
                notification_count: row.notification_count,
                unread_count: row.unread_count,
                all_read: row.all_read,
            })
            .collect(),
        has_more,
        last,
    })
}

/// A notification as it is read (`NotificationRow`), its identity already
/// resolved and its DM excerpt already opened.
#[derive(Clone, Debug)]
pub struct Row {
    pub id: i64,
    pub type_id: i32,
    pub read: bool,
    /// `None` for a system row, and for one whose post is anonymous NOW.
    pub actor_id: Option<i64>,
    pub group_id: Option<i64>,
    pub root_post_id: Option<i64>,
    pub post_id: Option<i64>,
    pub data: Map<String, Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct RawRow {
    id: i64,
    notification_type: i32,
    read: bool,
    actor_id: Option<i64>,
    group_id: Option<i64>,
    root_post_id: Option<i64>,
    post_id: Option<i64>,
    data: Jsonb<Value>,
    created_at: DateTime<Utc>,
    subject_post_anonymous: Option<bool>,
}

/// `identityIsHidden`: the row names the author of a post that is anonymous
/// now, or that the reader can no longer see (fails closed).
fn identity_is_hidden(
    type_id: i32,
    post_id: Option<i64>,
    subject_post_anonymous: Option<bool>,
    shared_by_hand: bool,
) -> bool {
    let Some(kind) = NotificationType::from_id(i64::from(type_id)) else {
        return false;
    };
    if !kind.is_in(TypeList::PostAuthorIdentity) {
        return false;
    }
    if kind == NotificationType::PostCreated && shared_by_hand {
        return false;
    }
    if post_id.is_none() {
        return false;
    }
    subject_post_anonymous != Some(false)
}

/// `notificationsByIds`, then `openDmExcerpts(…, "drop")`: the viewer's own
/// rows among `ids`, in no particular order.
pub async fn by_ids(tx: &mut ViewerTx, ids: &[i64]) -> Result<Vec<Row>, Error> {
    let Some(viewer) = tx.viewer() else {
        return Ok(Vec::new());
    };
    let mut unique: Vec<i64> = ids.iter().copied().filter(|id| *id > 0).collect();
    unique.sort_unstable();
    unique.dedup();
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let raw: Vec<RawRow> = sqlx::query_as(&sql::by_ids())
        .bind(viewer)
        .bind(&unique)
        .fetch_all(tx.conn())
        .await?;
    let mut rows = Vec::with_capacity(raw.len());
    for raw in raw {
        // A payload that is not an object: the original spreads it as one.
        let Value::Object(mut data) = raw.data.0 else {
            return Err(Error::Unported("a notification payload that is not a JSON object"));
        };
        let shared = data.get("shared") == Some(&Value::Bool(true));
        let hidden = identity_is_hidden(
            raw.notification_type,
            raw.post_id,
            raw.subject_post_anonymous,
            shared,
        );
        if hidden {
            data.insert(
                "display_name".to_owned(),
                Value::String(SharedMessage::Anonymous.render(Locale::Da)),
            );
        }
        rows.push(Row {
            id: raw.id,
            type_id: raw.notification_type,
            read: raw.read,
            actor_id: if hidden { None } else { raw.actor_id },
            group_id: raw.group_id,
            root_post_id: raw.root_post_id,
            post_id: raw.post_id,
            data,
            created_at: raw.created_at,
        });
    }
    open_dm_excerpts(tx, &mut rows).await?;
    Ok(rows)
}

/// `openDmExcerpts(…, "drop")`: a direct message's sealed excerpt, opened.
/// Keys unavailable: the excerpt is left out. A value that will not open: `""`.
async fn open_dm_excerpts(tx: &mut ViewerTx, rows: &mut [Row]) -> Result<(), Error> {
    let sealed = |row: &Row| {
        row.type_id == NotificationType::DirectMessage.id()
            && row
                .data
                .get("excerpt")
                .and_then(Value::as_str)
                .is_some_and(is_sealed)
    };
    if !rows.iter().any(sealed) {
        return Ok(());
    }
    // `Number(data.conversation_id)`: anything but a safe integer finds no key.
    let conversation = |row: &Row| {
        row.data
            .get("conversation_id")
            .and_then(Value::as_i64)
            .filter(|id| (1..=MAX_SAFE_INTEGER).contains(id))
    };
    let ids: Vec<i64> = rows
        .iter()
        .filter(|row| sealed(row))
        .filter_map(conversation)
        .collect();
    let crypto = dm_crypto::shared()?;
    let keys = match crypto.conversation_keys(tx, &ids).await {
        Ok(keys) => Some(keys),
        Err(DmError::KeysUnavailable(_)) => None,
        Err(DmError::Db(e)) => return Err(e.into()),
    };
    for row in rows.iter_mut().filter(|row| sealed(row)) {
        let Some(keys) = &keys else {
            row.data.remove("excerpt");
            continue;
        };
        let stored = row
            .data
            .get("excerpt")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let text = conversation(row)
            .and_then(|id| Some((id, keys.get(&id)?)))
            .and_then(|(id, key)| open_field(key, &FieldRef::excerpt(row.id, id), &stored).ok())
            .unwrap_or_default();
        row.data.insert("excerpt".to_owned(), Value::String(text));
    }
    Ok(())
}

/// What a collapsed row needs from each of its other members
/// (`NotificationMemberActor`), after the same anonymity re-check.
#[derive(Clone, Copy, Debug)]
pub struct Member {
    pub actor_id: Option<i64>,
    pub post_id: Option<i64>,
    pub reply_to_comment: bool,
    pub read: bool,
}

#[derive(sqlx::FromRow)]
struct MemberRow {
    id: i64,
    actor_id: Option<i64>,
    notification_type: i32,
    post_id: Option<i64>,
    reply_to_comment: bool,
    read: bool,
    subject_post_anonymous: Option<bool>,
    shared_by_hand: bool,
}

/// `notificationMemberActorsByIds`.
pub async fn members(tx: &mut ViewerTx, ids: &[i64]) -> Result<HashMap<i64, Member>, Error> {
    let Some(viewer) = tx.viewer() else {
        return Ok(HashMap::new());
    };
    let mut unique: Vec<i64> = ids.iter().copied().filter(|id| *id > 0).collect();
    unique.sort_unstable();
    unique.dedup();
    if unique.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<MemberRow> = sqlx::query_as(&sql::member_actors())
        .bind(viewer)
        .bind(&unique)
        .fetch_all(tx.conn())
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let hidden = identity_is_hidden(
                row.notification_type,
                row.post_id,
                row.subject_post_anonymous,
                row.shared_by_hand,
            );
            let member = Member {
                actor_id: if hidden { None } else { row.actor_id },
                post_id: row.post_id,
                reply_to_comment: row.reply_to_comment,
                read: row.read,
            };
            (row.id, member)
        })
        .collect())
}

/// A group a page names: what the row shows of it.
#[derive(Clone, Debug)]
pub struct GroupFacts {
    pub id: i64,
    pub name: String,
    pub cover_image_id: Option<i64>,
}

/// `visibleGroupSummariesByIds`.
pub async fn group_summaries(
    tx: &mut ViewerTx,
    ids: &[i64],
) -> Result<HashMap<i64, GroupFacts>, Error> {
    let mut unique: Vec<i64> = ids.iter().copied().filter(|id| *id > 0).collect();
    unique.sort_unstable();
    unique.dedup();
    if unique.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(i64, String, Option<i64>)> = sqlx::query_as(&sql::group_summaries())
        .bind(tx.viewer())
        .bind(&unique)
        .fetch_all(tx.conn())
        .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, cover_image_id)| {
            (
                id,
                GroupFacts {
                    id,
                    name,
                    cover_image_id,
                },
            )
        })
        .collect())
}

/// A whole number JavaScript holds exactly, read the way `typeof x ===
/// "number"` reads a payload field: `None` when the field is absent or not a
/// number, `Err` for a number this side would print differently.
pub(crate) fn js_int(data: &Map<String, Value>, key: &str) -> Result<Option<i64>, Error> {
    let Some(Value::Number(n)) = data.get(key) else {
        return Ok(None);
    };
    if let Some(i) = n.as_i64()
        && (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&i)
    {
        return Ok(Some(i));
    }
    Err(Error::Unported(
        "a payload number that is not a whole number JavaScript holds exactly",
    ))
}

/// `linkedEventIds`: the event each row links to, by row id. One lookup by
/// root post for the rows that stored no event, one for the series dates
/// that were deleted; both maps are shared by every row, as there.
pub async fn linked_event_ids(
    tx: &mut ViewerTx,
    rows: &[&Row],
) -> Result<HashMap<i64, i64>, Error> {
    let mut roots = Vec::new();
    let mut series = Vec::new();
    for row in rows {
        if let Some(root) = row.root_post_id
            && !row.data.contains_key("event_id")
        {
            roots.push(root);
        }
        if row.data.contains_key("series_repeat")
            && let Some(event) = js_int(&row.data, "event_id")?
        {
            series.push(event);
        }
    }
    roots.sort_unstable();
    roots.dedup();
    let event_ids: HashMap<i64, i64> = if roots.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, (i64, i64)>(sql::EVENT_IDS_BY_ROOT)
            .bind(&roots)
            .fetch_all(tx.conn())
            .await?
            .into_iter()
            .collect()
    };
    let live: HashMap<i64, i64> = if series.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, (i64, Option<i64>)>(sql::LIVE_SERIES_DATES)
            .bind(&series)
            .fetch_all(tx.conn())
            .await?
            .into_iter()
            .filter_map(|(id, live)| Some((id, live?)))
            .collect()
    };
    let mut out = HashMap::new();
    for row in rows {
        let stored = js_int(&row.data, "event_id")?;
        let looked_up = match row.root_post_id {
            None => stored.and_then(|id| live.get(&id).copied()),
            Some(root) => event_ids.get(&root).copied(),
        };
        if let Some(resolved) = looked_up.or(stored) {
            out.insert(row.id, resolved);
        }
    }
    Ok(out)
}

/// `NOTIFICATION_REACTION_EMOJIS`: at most this many per post.
const REACTION_EMOJIS: usize = 3;

/// `reactionEmojisByPost`: per post, up to three emoji others reacted with,
/// newest first, each with its custom emoji's stored URL.
pub async fn reaction_emojis(
    tx: &mut ViewerTx,
    post_ids: &[i64],
) -> Result<HashMap<i64, Vec<(String, Option<String>)>>, Error> {
    let Some(viewer) = tx.viewer() else {
        return Ok(HashMap::new());
    };
    let mut unique = post_ids.to_vec();
    unique.sort_unstable();
    unique.dedup();
    if unique.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(i64, String, Option<String>)> = sqlx::query_as(&sql::reaction_emojis())
        .bind(viewer)
        .bind(&unique)
        .fetch_all(tx.conn())
        .await?;
    let mut out: HashMap<i64, Vec<(String, Option<String>)>> = HashMap::new();
    for (post, emoji, url) in rows {
        let list = out.entry(post).or_default();
        if list.len() < REACTION_EMOJIS {
            list.push((emoji, url));
        }
    }
    Ok(out)
}
