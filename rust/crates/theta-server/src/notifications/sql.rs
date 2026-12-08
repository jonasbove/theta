//! The statements the bell reads with. Public so that `tests/notifications.rs`
//! can run each one with the viewer's own filter taken out and see the
//! `notifications_select` policy refuse the rows on its own.
//!
//! In every statement here `$1` is the viewer. The page and the badge also
//! share `$2` (the bell's types) and `$3`..`$7` (the collapsing sets), so the
//! collapse key is one text in both.

use crate::groups::group_exists;
use crate::visibility::{post_readable, published};

/// The viewer's own rows, as every statement on `notifications n` filters
/// them. The policy filters by the same column; this is the belt.
pub const OWN: &str = "n.user_id = $1";

/// `collapseKey`: what makes two notifications one row of the bell. `$3` the
/// types collapsed by root post, `$4` by event, `$5` by type, `$6` by group,
/// `$7` by post (within `$3`). One text for the list and for the badge, so
/// the badge counts the rows the list shows.
pub const COLLAPSE_KEY: &str = r#"
        CASE WHEN ((n.root_post_id IS NOT NULL AND n.notification_type = ANY($3)) OR (n.data->>'event_id' IS NOT NULL AND n.notification_type = ANY($4)) OR (n.notification_type = ANY($5)) OR (n.group_id IS NOT NULL AND n.notification_type = ANY($6))) THEN NULL ELSE n.id END,
        CASE WHEN (n.root_post_id IS NOT NULL AND n.notification_type = ANY($3)) THEN n.root_post_id END,
        CASE WHEN ((n.root_post_id IS NOT NULL AND n.notification_type = ANY($3)) OR (n.data->>'event_id' IS NOT NULL AND n.notification_type = ANY($4)) OR (n.notification_type = ANY($5)) OR (n.group_id IS NOT NULL AND n.notification_type = ANY($6))) THEN n.notification_type END,
        CASE WHEN (n.root_post_id IS NOT NULL AND n.notification_type = ANY($3)) AND (n.notification_type = ANY($7)) THEN n.post_id END,
        CASE WHEN (n.data->>'event_id' IS NOT NULL AND n.notification_type = ANY($4)) THEN n.data->>'event_id' END,
        CASE WHEN (n.notification_type = ANY($5)) THEN n.read END,
        CASE WHEN (n.group_id IS NOT NULL AND n.notification_type = ANY($6)) THEN n.group_id END,
        CASE WHEN (n.group_id IS NOT NULL AND n.notification_type = ANY($6)) THEN n.read END"#;

/// `unreadNotificationCount` with its default scope, the bell: the number of
/// ROWS of the list with something unread. `$1`..`$7` as above.
pub fn unread_count() -> String {
    format!(
        r#"
    SELECT count(*)::int AS count
    FROM (
      SELECT 1
      FROM notifications n
      WHERE {OWN}
        AND n.read = false
        AND n.notification_type = ANY($2) AND n.in_bell
      GROUP BY {COLLAPSE_KEY}
    ) g"#
    )
}

/// `notificationCollapsedPage`. `$1`..`$7` as above, `$8` the member ids a
/// row carries (`NOTIFICATION_GROUP_MEMBER_LIMIT`), `$9` the rows to fetch,
/// `$10` `?unreadOnly=true`; after a cursor `$11` and `$12`, its key (the
/// newest member's `created_at` as text) and its id.
pub fn page(after: bool) -> String {
    let keyset = if after {
        "\n    WHERE (g.max_created_at, g.primary_id) < ($11::timestamptz, $12::bigint)"
    } else {
        ""
    };
    format!(
        r#"
    SELECT g.primary_id, g.member_ids, g.notification_count, g.unread_count,
           g.all_read, g.max_created_at_text
    FROM (
      SELECT
        max(n.created_at)                                            AS max_created_at,
        max(n.created_at)::text                                      AS max_created_at_text,
        (array_agg(n.id ORDER BY n.created_at DESC, n.id DESC))[1]   AS primary_id,
        (array_agg(n.id ORDER BY n.created_at DESC, n.id DESC))[1:$8::int]
                                                                     AS member_ids,
        count(*)::int                                                AS notification_count,
        count(*) FILTER (WHERE NOT n.read)::int                      AS unread_count,
        bool_and(n.read)                                             AS all_read
      FROM notifications n
      WHERE {OWN}
        AND n.notification_type = ANY($2)
        AND n.in_bell
        AND (NOT $10::boolean OR n.read = false)
      GROUP BY {COLLAPSE_KEY}
    ) g{keyset}
    ORDER BY g.max_created_at DESC, g.primary_id DESC
    LIMIT $9"#
    )
}

/// `notificationsByIds`: the raw rows, with what the anonymity re-check
/// needs (the subject post's `is_anonymous`, NULL when the viewer cannot see
/// it). `$2` the ids.
pub fn by_ids() -> String {
    format!(
        r#"
    SELECT n.id, n.notification_type, n.read, n.actor_id, n.group_id,
           n.root_post_id, n.post_id, n.data, n.created_at,
           p.is_anonymous AS subject_post_anonymous
      FROM notifications n
      LEFT JOIN posts p ON p.id = n.post_id
     WHERE {OWN} AND n.id = ANY($2)"#
    )
}

/// `notificationMemberActorsByIds`: two integers and three flags per member
/// of a collapsed row. `$2` the ids.
pub fn member_actors() -> String {
    format!(
        r#"
    SELECT n.id, n.actor_id, n.notification_type, n.post_id,
           coalesce((n.data->>'is_reply_to_comment')::boolean, false) AS reply_to_comment,
           n.read,
           p.is_anonymous AS subject_post_anonymous,
           coalesce((n.data->>'shared')::boolean, false) AS shared_by_hand
      FROM notifications n
      LEFT JOIN posts p ON p.id = n.post_id
     WHERE {OWN} AND n.id = ANY($2)"#
    )
}

/// `visibleGroupSummariesByIds`: the groups a page names, under the
/// EXISTENCE rule (`groupExists`). `$2` the ids.
pub(crate) fn group_summaries() -> String {
    format!(
        "SELECT id, name, cover_image_id FROM groups
          WHERE groups.id = ANY($2) AND groups.deleted_at IS NULL AND {}",
        group_exists("groups.id")
    )
}

/// `eventIdsByRootPostIds`: which root posts live in an event's discussion.
/// `$1` the root post ids.
pub(crate) const EVENT_IDS_BY_ROOT: &str = "SELECT id, container_id FROM posts
  WHERE posts.id = ANY($1) AND posts.container_type = 'event'";

/// `liveSeriesDates`: for a deleted date of a series, the series' first
/// remaining date. `$1` the event ids.
pub(crate) const LIVE_SERIES_DATES: &str = "
    SELECT d.id, (SELECT s.id FROM events s
                   WHERE s.series_id = d.series_id AND s.deleted_at IS NULL
                   ORDER BY s.starts_at, s.id LIMIT 1) AS live
      FROM events d
     WHERE d.id = ANY($1)
       AND d.deleted_at IS NOT NULL AND d.series_id IS NOT NULL";

/// `reactionEmojisByPost`: what other people reacted to these posts with,
/// newest first, on posts the viewer may read. `$2` the post ids.
pub(crate) fn reaction_emojis() -> String {
    format!(
        r#"
    SELECT reactions.post_id, reactions.emoji, max(reactions.custom_emoji_url) AS url
      FROM reactions
     WHERE reactions.post_id = ANY($2)
       AND reactions.user_id <> $1
       AND EXISTS (
         SELECT 1 FROM posts p
          WHERE p.id = reactions.post_id
            AND p.deleted_at IS NULL
            AND {published}
            AND {readable})
     GROUP BY reactions.post_id, reactions.emoji
     ORDER BY max(reactions.created_at) DESC, max(reactions.id) DESC"#,
        published = published("p"),
        readable = post_readable("p"),
    )
}
