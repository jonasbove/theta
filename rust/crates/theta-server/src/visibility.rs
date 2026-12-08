//! Who may see a post or an event, as SQL predicates. The text is what the
//! original sends for `postReadable`, `publishedRow` and `eventVisible`
//! (`backend/src/db/visibility.ts`), captured with `log_statement` from the
//! statements of `reactionEmojisByPost`, `findVisiblePost` and
//! `findEventForDiscussionPage`, with every viewer parameter written `$1`:
//! the original binds the viewer once per use, this binds it once.
//!
//! Each takes the SQL that names the row's columns (a table or an alias) and
//! assumes `$1` is the viewer (`bigint`, never NULL here: the routes that use
//! these are signed-in only).

/// `publishedRow`: a post is on anyone's page once published, and on its
/// author's before.
pub(crate) fn published(post: &str) -> String {
    format!("({post}.published_at IS NOT NULL OR {post}.author_id = $1::bigint)")
}

/// `eventPublic` over an event row: listed for anyone through a public group
/// that allows public posts, or groupless.
fn event_public(event: &str) -> String {
    format!(
        "((
    {event}.is_public
    AND NOT {event}.is_private
    AND EXISTS (
      SELECT 1 FROM event_groups epg
        JOIN groups epgg ON epgg.id = epg.group_id
       WHERE epg.event_id = {event}.id
         AND epgg.deleted_at IS NULL
         AND epgg.allow_public_posts
         AND (epgg.parent_id IS NULL OR epgg.audience = 'open')
    )
  ) OR {event}.groupless)"
    )
}

/// The heart of `eventVisible` over an event row `{event}`: through a group,
/// as an attendee, as an invitee, as a groupless event's organiser.
fn event_seen(event: &str) -> String {
    format!(
        "(
    CASE WHEN {event}.is_private
      THEN EXISTS (
    SELECT 1 FROM event_groups eg
    WHERE eg.event_id = {event}.id
      AND EXISTS (
    SELECT 1 FROM effective_memberships em
    WHERE em.group_id = eg.group_id
      AND em.user_id = $1::bigint
      AND em.is_content_visible
  )
  )
      ELSE (EXISTS (
    SELECT 1 FROM event_groups eg
    WHERE eg.event_id = {event}.id
      AND (EXISTS (
    SELECT 1 FROM groups g
    WHERE g.id = eg.group_id
      AND g.deleted_at IS NULL
      AND g.privacy_level = 'public_group'
      AND ((g.parent_id IS NULL OR g.audience = 'open') OR app_user_in_group(g.parent_id, $1::bigint))
  ) OR EXISTS (
    SELECT 1 FROM effective_memberships em
    WHERE em.group_id = eg.group_id
      AND em.user_id = $1::bigint
      AND em.is_content_visible
  ))
  ) OR (EXISTS (
    SELECT 1 FROM event_rsvps ear
    WHERE ear.event_id = {event}.id
      AND ear.user_id = $1::bigint
      AND ear.status IN ('going', 'interested')
  ) AND {public}
    AND NOT EXISTS (SELECT 1 FROM event_removals evr
                      WHERE evr.event_id = {event}.id AND evr.user_id = $1::bigint)))
    END
    OR (({event}.invite_only AND EXISTS (
    SELECT 1 FROM event_invitees evi
      JOIN users eviu ON eviu.id = $1::bigint
     WHERE evi.event_id = {event}.id
       AND evi.email = lower(btrim(eviu.email))
       AND eviu.active
       AND NOT eviu.staged
       AND eviu.deleted_at IS NULL
  )) AND NOT {event}.groupless)
    OR COALESCE({event}.groupless
       AND ({event}.author_id = $1::bigint
            OR (EXISTS (SELECT 1 FROM event_editors evoe
                         WHERE evoe.event_id = {event}.id AND evoe.user_id = $1::bigint)
                AND NOT EXISTS (SELECT 1 FROM event_removals evr
                      WHERE evr.event_id = {event}.id AND evr.user_id = $1::bigint))), false)
  )",
        public = event_public(event)
    )
}

/// `eventVisible` over the events table itself (`findEventRow`'s rule): seen
/// as above, or public.
pub(crate) fn event_visible(event: &str) -> String {
    format!(
        "({event}.deleted_at IS NULL AND ({seen}
    OR {public}))",
        seen = event_seen(event),
        public = event_public(event)
    )
}

/// `postReadable(group_id, container_type, container_id, viewer)` over a post
/// row: `postVisible` (the group's content, or an event discussion's
/// attendee or groupless organiser) and `postContainerVisible`.
pub(crate) fn post_readable(post: &str) -> String {
    format!(
        "(((EXISTS (
    SELECT 1 FROM groups g
    WHERE g.id = {post}.group_id
      AND g.deleted_at IS NULL
      AND g.privacy_level = 'public_group'
      AND ((g.parent_id IS NULL OR g.audience = 'open') OR app_user_in_group(g.parent_id, $1::bigint))
  ) OR EXISTS (
    SELECT 1 FROM effective_memberships em
    WHERE em.group_id = {post}.group_id
      AND em.user_id = $1::bigint
      AND em.is_content_visible
  ))
          OR ({post}.container_type = 'event' AND (EXISTS (
    SELECT 1 FROM event_rsvps ear
      JOIN events eae ON eae.id = ear.event_id
    WHERE ear.event_id = {post}.container_id
      AND ear.user_id = $1::bigint
      AND ear.status IN ('going', 'interested')
      AND ((
    eae.is_public
    AND NOT eae.is_private
    AND EXISTS (
      SELECT 1 FROM event_groups epg
        JOIN groups epgg ON epgg.id = epg.group_id
       WHERE epg.event_id = eae.id
         AND epgg.deleted_at IS NULL
         AND epgg.allow_public_posts
         AND (epgg.parent_id IS NULL OR epgg.audience = 'open')
    )
  ) OR EXISTS (SELECT 1 FROM events evg WHERE evg.id = eae.id AND evg.groupless))
      AND NOT EXISTS (SELECT 1 FROM event_removals evr
                      WHERE evr.event_id = eae.id AND evr.user_id = $1::bigint)
  )
              OR EXISTS (
    SELECT 1 FROM events evo
     WHERE evo.id = {post}.container_id
       AND evo.groupless
       AND (evo.author_id = $1::bigint
            OR (EXISTS (SELECT 1 FROM event_editors evoe
                         WHERE evoe.event_id = evo.id AND evoe.user_id = $1::bigint)
                AND NOT EXISTS (SELECT 1 FROM event_removals evr
                      WHERE evr.event_id = evo.id AND evr.user_id = $1::bigint)))
  )))) AND (
    {post}.container_type = 'group'
    OR EXISTS (
      SELECT 1 FROM events pcv
       WHERE pcv.id = {post}.container_id
         AND pcv.deleted_at IS NULL
         AND {seen}
    )
  ))",
        seen = event_seen("pcv")
    )
}
