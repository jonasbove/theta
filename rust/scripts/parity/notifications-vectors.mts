/**
 * The ORIGINAL's bell, as vectors: what `GET /notifications`,
 * `GET /notifications/{id}` and `GET /notifications/{id}/mute-options` answer
 * for every person in the replay snapshot who has notifications, in Danish,
 * English and Greenlandic, at the default page size and at a page of two
 * (every cursor followed to the end), with and without `?unreadOnly=true`.
 * `rust/crates/theta-server/tests/notifications.rs` holds the Rust port
 * (`theta-server/src/notifications.rs`) to it, document for document: the
 * items, the `page` (the cursors are the original's, minted under the
 * published dev key ring) and the state token.
 *
 * Nothing here restates the original: each document is what the original's
 * own repository and serializer functions returned, called the way the route
 * handlers call them (backend/src/routes/v1/notifications.ts). The recording
 * proves the three routes for the default request in Danish; these are the
 * languages and the page boundaries it does not reach.
 *
 * Needs a database holding the replay snapshot, and reads it only: a clone of
 * the template (rust/scripts/replay/setup-template.sh), as the unprivileged
 * role. Run it from `backend/` so the imports resolve `node_modules`:
 *
 *   createdb -T theta_replay_template theta_vectors   # any clone
 *   cd backend && DATABASE_URL=postgres://theta_app:theta_app@127.0.0.1:5432/theta_vectors \
 *     DATABASE_ADMIN_URL=postgres://theta:theta@127.0.0.1:5432/theta_vectors \
 *     node --experimental-strip-types --no-warnings ../rust/scripts/parity/notifications-vectors.mts --write
 *
 * Without `--write` it prints. The committed file is
 * `rust/crates/theta-server/tests/vectors/notifications.json`; a new
 * snapshot means running this again.
 */
import { writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const backend = resolve(here, "../../../backend");
const src = async (path: string) => import(pathToFileURL(resolve(backend, "src", path)).href);

// The published dev key ring mints the cursors, as in the replay.
process.env.NODE_ENV = "development";
process.env.HOST = "127.0.0.1";
if (!process.env.DATABASE_URL) throw new Error("DATABASE_URL: a clone of the replay template");

const { withData } = await src("data/context.ts");
const { notificationsRepo } = await src("data/index.ts");
const { serializeNotificationPage } = await src("modules/notifications/serialize.ts");
const { readMuteOptions } = await src("modules/notifications/mute-options.ts");
const { BELL_TYPE_IDS } = await src("modules/notifications/types.ts");
const { cursorFingerprint, decodeCursor, pageInfo } = await src("http/cursor.ts");
const { stateOfPayload, stateWithMedia } = await src("http/state.ts");
const { withLocale } = await src("lib/i18n.ts");
const { Problem } = await src("http/problems.ts");
const { adminClient } = await src("db/client.ts");
// Who has notifications and their ids: read past RLS (DATABASE_ADMIN_URL), never by the routes.
const admin = adminClient().sql;

const LOCALES = ["da", "en", "kl"] as const;
const LIMITS = [20, 2];

/** The people with notifications, and whether each is platform staff (the viewer's `isStaff`). */
const people: { email: string; id: string; staff: boolean }[] = await admin`
  SELECT u.email, u.id::text AS id, (u.admin OR u.moderator) AS staff
    FROM users u
   WHERE EXISTS (SELECT 1 FROM notifications n WHERE n.user_id = u.id)
   ORDER BY u.email`;

const problemOf = (e: unknown) => {
  if (e instanceof Problem) return { problem: (e as { code: string }).code };
  throw e;
};

/** `GET /notifications`, every page, as the handler builds each. */
async function pages(viewer: { id: number; isStaff: boolean }, unreadOnly: boolean, limit: number) {
  const fingerprint = cursorFingerprint("notifications", unreadOnly);
  const out = [];
  let cursor: string | null = null;
  do {
    const after = cursor ? decodeCursor(cursor, fingerprint) : null;
    const result = await withData(viewer, async (ctx: unknown) => {
      const page = await notificationsRepo.notificationCollapsedPage(ctx, {
        types: BELL_TYPE_IDS,
        unreadOnly,
        limit,
        after,
      });
      return { page, items: await serializeNotificationPage(ctx, page.rows) };
    });
    const state = stateOfPayload({ items: result.items, hasMore: result.page.hasMore });
    const page = pageInfo({ limit, hasMore: result.page.hasMore, fingerprint, last: result.page.last });
    out.push({
      cursor,
      data: result.items,
      page,
      state: stateWithMedia(state, result.items, { hashesTheDocument: true }),
    });
    cursor = page.nextCursor;
  } while (cursor);
  return out;
}

const lists = [];
const single = [];
for (const person of people) {
  const persona = person.email.split("@")[0];
  const viewer = { id: Number(person.id), isStaff: person.staff };
  const ids: { id: string }[] = await admin`
    SELECT id::text AS id FROM notifications WHERE user_id = ${person.id} ORDER BY id`;
  for (const locale of LOCALES) {
    for (const unreadOnly of [false, true]) {
      for (const limit of LIMITS) {
        lists.push({
          persona,
          locale,
          unreadOnly,
          limit,
          pages: await withLocale(locale, () => pages(viewer, unreadOnly, limit)),
        });
      }
    }
    for (const { id } of ids) {
      const one = await withLocale(locale, () =>
        withData(viewer, async (ctx: unknown) => {
          const [row] = await notificationsRepo.notificationsByIds(ctx, [Number(id)]);
          if (!row) return { problem: "notFound" };
          const [document] = await serializeNotificationPage(ctx, [
            {
              primaryId: row.id,
              memberIds: [row.id],
              notificationCount: 1,
              unreadCount: row.read ? 0 : 1,
              allRead: row.read,
              maxCreatedAt: row.createdAt.toISOString(),
            },
          ]);
          return document ?? { problem: "notFound" };
        }),
      );
      const muteOptions = await withLocale(locale, () =>
        withData(viewer, (ctx: unknown) => readMuteOptions(ctx, Number(id))).catch(problemOf),
      );
      single.push({ persona, locale, id: Number(id), one, muteOptions });
    }
  }
}

const text = `${JSON.stringify({ lists, single }, null, 1)}\n`;
if (process.argv.includes("--write")) {
  writeFileSync(resolve(here, "../../crates/theta-server/tests/vectors/notifications.json"), text);
} else {
  process.stdout.write(text);
}
process.exit(0);
