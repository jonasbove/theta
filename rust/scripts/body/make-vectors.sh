#!/usr/bin/env bash
# Recomputes the body renderer's vector files from the ORIGINAL (issue #19):
#
#   rust/crates/theta-server/tests/body/vectors.jsonl
#   rust/crates/theta-server/tests/body/sanitizer.jsonl
#
# One command, no arguments. Rerun it whenever the replay snapshot changes
# (every raw body in it is part of the corpus), when corpus/ changes, or when
# upstream changes the renderer; then `cargo test -p theta-server body`.
#
# Needs the replay template database (rust/scripts/replay/setup-template.sh)
# and backend/node_modules. Reads only; writes the two files above.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$here/../replay/env.sh"
out="${BODY_VECTORS_OUT:-$here/../../crates/theta-server/tests/body}"
mkdir -p "$out"

snapshot="$(mktemp)"
trap 'rm -f "$snapshot"' EXIT

# Every raw body the snapshot stores, with the HTML stored beside it (so the
# script can say how many it reproduces), and every account a mention could
# resolve to. ORDER BY everywhere: a rerun over the same snapshot is a no-op.
# A message's body is sealed (`dm1.…`) under its conversation's key; the rows
# go out as stored and make-vectors.mts opens them with the original's own
# code and the published dev key. Group descriptions and the text cards of a
# group's sidebar are rendered on read, so they have no stored HTML. A poll
# option stores only its HTML, so it has no raw body to take.
replay_psql "$REPLAY_TEMPLATE_DB" -At > "$snapshot" <<'SQL'
SELECT json_build_object(
  'bodies', (
    SELECT coalesce(json_agg(json_build_object('source', source, 'raw', raw, 'html', html) ORDER BY source, id), '[]')
    FROM (
      SELECT 'posts' AS source, id, body_raw AS raw, body_html AS html FROM posts WHERE body_raw IS NOT NULL
      UNION ALL
      SELECT 'events', id, description, description_html FROM events WHERE description IS NOT NULL
      UNION ALL
      SELECT 'broadcasts', id, body_raw, NULL FROM broadcasts WHERE body_raw IS NOT NULL
      UNION ALL
      SELECT 'groups.description', id, description, NULL FROM groups WHERE description IS NOT NULL AND btrim(description) <> ''
      UNION ALL
      -- A group's sidebar cards: a card with no `kind` (or `text`) holds markdown.
      SELECT 'groups.sidebar_cards', g.id * 1000 + card.ordinality, card.value->>'body', NULL
      FROM groups g, jsonb_array_elements(g.sidebar_cards) WITH ORDINALITY AS card
      WHERE coalesce(card.value->>'kind', 'text') = 'text' AND card.value->>'body' IS NOT NULL
    ) AS bodies
  ),
  'messages', (
    SELECT coalesce(json_agg(json_build_object(
      'id', m.id, 'conversationId', m.conversation_id, 'raw', m.body_raw, 'html', m.body_html,
      'dekWrapped', c.dek_wrapped) ORDER BY m.id), '[]')
    FROM messages m JOIN conversations c ON c.id = m.conversation_id
    WHERE m.body_raw IS NOT NULL AND m.body_raw <> ''
  ),
  'users', (
    SELECT coalesce(json_agg(json_build_object('id', id, 'name', name, 'deleted', deleted_at IS NOT NULL) ORDER BY id), '[]')
    FROM users
  )
);
SQL

cd "$here/../../../backend"
# The original's config insists on a database URL before it will hand out the
# DM key provider; nothing below connects to it.
export DATABASE_URL="$(replay_app_url "$REPLAY_TEMPLATE_DB")" NODE_ENV=development
THETA_AUDIT_NO_DK= node --experimental-strip-types --no-warnings "$here/make-vectors.mts" "$snapshot" "$out"
