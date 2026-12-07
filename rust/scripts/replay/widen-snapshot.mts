/**
 * Widens a freshly seeded database (backend/tools/seed-local) into the world
 * the replay snapshot needs: a persona for every place a person can stand
 * relative to a group or to the platform, groups reachable by slug, and the
 * rows the next slices read (rules, a pinned post, a broadcast, custom emoji).
 *
 * FORK-ONLY, and it leaves backend/tools/seed-local alone: that seed is
 * upstream's and is for a laptop's feed; this is for the port's recording.
 *
 * TWO KINDS OF STEP, as in the seed:
 *   - what the app has an operation for goes through the real `/api/v1`,
 *     in-process (`app.inject`): roles, bans, suspensions, expulsions,
 *     invitations, applications, rules, pins, the broadcast. The app then
 *     writes its own companion rows (invites, notifications, the broadcast's
 *     posts), which a hand-written INSERT would have to guess.
 *   - what it has no operation for is SQL: the accounts (signing up needs a
 *     mailbox), active memberships (as the seed does), legacy slugs and ids
 *     (only the import wrote them), a suspended, a deleted and an unactivated
 *     account, a soft-deleted group, and the custom emoji (an upload needs
 *     bytes; the snapshot holds metadata only).
 *
 * EVERY DATE THAT DECIDES SOMETHING IS ABSOLUTE (2099, or a fixed day in the
 * past), never relative to the day of seeding: a suspension that ran out
 * would silently change what the recording means.
 *
 * Run by make-snapshot.sh from backend/, after the seed and before
 * make-fixtures.mts (which gives the personas their sessions).
 */
import { createHash, pbkdf2Sync, randomBytes } from "node:crypto";
import { createRequire } from "node:module";
import { FAR, PERSONAS, emailOf } from "./personas.mts";

const backend = new URL("../../../backend/", import.meta.url);
const postgres = createRequire(new URL("package.json", backend))("postgres");
const { buildServer } = await import(new URL("src/server.ts", backend).href);
const { hashPassword } = await import(new URL("src/auth/password.ts", backend).href);
const { PASSWORD } = await import(new URL("tools/seed-local/data.ts", backend).href);

const PAST = "2026-11-01T00:00:00Z";

const admin = postgres(process.env.DATABASE_ADMIN_URL!, { max: 1, prepare: false, onnotice: () => {} });
const app = await buildServer();
await app.ready();

const scalar = async (query: string, args: unknown[] = []): Promise<number> => {
  const rows = await admin.unsafe(query, args as never[]);
  if (rows.length !== 1) throw new Error(`expected one row, got ${rows.length}: ${query} ${JSON.stringify(args)}`);
  return Number(Object.values(rows[0]!)[0]);
};
const userId = (key: string) => scalar("select id from users where email = $1", [emailOf(key)]);
const groupId = (name: string) => scalar("select id from groups where name = $1", [name]);

/* ── the accounts ─────────────────────────────────────────────────────── */
const hash = await hashPassword(PASSWORD);
for (const p of PERSONAS.filter((p) => !p.seeded)) {
  await admin`
    INSERT INTO users (first_name, last_name, email, active, admin,
                       password_algorithm, password_hash, password_changed_at)
    VALUES (${p.first}, ${p.last}, ${emailOf(p.key)}, ${p.key !== "ulla"}, false,
            'argon2id', ${hash}, now())`;
}
// Platform staff who is in no group: a site MODERATOR (karin is a site admin).
await admin`UPDATE users SET moderator = true WHERE email = ${emailOf("stig")}`;
// The same password as everyone's, stored the way the import stored it:
// PBKDF2-SHA256 over the salt's ASCII text (backend/src/auth/password.ts).
// Signing in upgrades the row to argon2id; nothing in the recording has yet.
const legacySalt = "0f1e2d3c4b5a69788796a5b4c3d2e1f0";
await admin`
  UPDATE users SET password_algorithm = 'pbkdf2_sha256', legacy_password_salt = ${legacySalt},
                   legacy_password_iterations = 600000,
                   password_hash = ${pbkdf2Sync(PASSWORD, Buffer.from(legacySalt, "utf8"), 600_000, 32, "sha256").toString("hex")}
   WHERE email = ${emailOf("gorm")}`;

/* ── the API, as a signed-in person ───────────────────────────────────── */
const cookies = new Map<string, string>();
async function cookieOf(key: string): Promise<string> {
  let cookie = cookies.get(key);
  if (!cookie) {
    const res = await app.inject({
      method: "POST",
      url: "/api/v1/sessions",
      headers: { "x-theta-client": "theta-replay-fixtures/1.0", "content-type": "application/json" },
      payload: { login: emailOf(key), password: PASSWORD },
    });
    const c = res.cookies.find((c: { name: string }) => c.name === "_t");
    if (!c) throw new Error(`could not sign in as ${key}: ${res.statusCode} ${res.body}`);
    cookie = `_t=${c.value}`;
    cookies.set(key, cookie);
  }
  return cookie;
}
async function call<T = { id: number }>(who: string, method: string, url: string, payload?: object): Promise<T> {
  const headers: Record<string, string> = {
    "x-theta-client": "theta-replay-fixtures/1.0",
    "idempotency-key": randomBytes(16).toString("hex"),
    cookie: await cookieOf(who),
  };
  if (payload !== undefined) headers["content-type"] = "application/json";
  const res = await app.inject({ method: method as "POST", url: `/api/v1${url}`, headers, ...(payload !== undefined ? { payload } : {}) });
  if (res.statusCode >= 300) throw new Error(`${who}: ${method} ${url} answered ${res.statusCode}: ${res.body}`);
  return res.body ? ((res.json() as { data: T }).data) : (undefined as T);
}

/* ── groups: two more sub-groups, and one that is gone ─────────────────── */
const have = await groupId("Haveklubben Østerbro"); // public; mette is its admin
const frivillige = await groupId("Digitale frivillige"); // private; karin
const sommerfest = await groupId("Planlægning af sommerfesten"); // secret; karin
const bestyrelse = await groupId("Bestyrelsen"); // private, members-only, under have

// With `bestyrelse` these make every audience under one parent: an OPEN
// public sub-group anyone may read, and a MEMBERS-ONLY public one that is
// public only to the parent's members.
const kompost = (await call("mette", "POST", "/groups", {
  name: "Kompostholdet",
  description: "Åben undergruppe: vi vender kompostbunkerne den første søndag i måneden.",
  privacyLevel: "public_group",
  parentGroupId: have,
  audience: "open",
  hiddenTabs: ["begivenheder", "medier"], // the one group that hides tabs
})).id;
const noegle = (await call("mette", "POST", "/groups", {
  name: "Nøgleholdet",
  description: "Kun for haveklubbens medlemmer: hvem har nøglen til redskabsskuret.",
  privacyLevel: "public_group",
  parentGroupId: have,
  audience: "members_only",
})).id;
const nedlagt = (await call("anne", "POST", "/groups", {
  name: "Nedlagt forening",
  description: "Denne gruppe er nedlagt.",
  privacyLevel: "public_group",
})).id;

/* ── memberships ──────────────────────────────────────────────────────── */
// Active rows are written directly, as the seed writes them: a private or
// secret group would otherwise need an application and an approval each.
const active: [number, string[]][] = [
  [have, ["mads", "asta", "susanne", "bent", "erik", "kasper", "dorte", "ulla", "emma", "nuka", "gorm"]],
  [frivillige, ["mads", "susanne", "bent", "erik", "kasper", "dorte", "ulla"]],
  [sommerfest, ["mads", "susanne", "bent", "erik"]],
  [kompost, ["anne"]],
  [noegle, ["jens"]],
];
for (const [group, members] of active) {
  for (const member of members) {
    await admin`
      INSERT INTO memberships (user_id, group_id, status, role, joined_at)
      VALUES (${await userId(member)}, ${group}, 'active', 'member', now())`;
  }
}

// From here on the app decides. Each status persona stands in a group of
// every privacy level; `adminOf` is who administers that group.
const perPrivacyLevel: [number, string][] = [[have, "mette"], [frivillige, "karin"], [sommerfest, "karin"]];
for (const [group, adminOf] of perPrivacyLevel) {
  const member = async (key: string) => `/groups/${group}/members/${await userId(key)}`;
  await call(adminOf, "PATCH", await member("mads"), { role: "moderator" });
  // With `untilDays` a ban is a SUSPENSION: still an active member, read-only.
  await call(adminOf, "POST", `${await member("susanne")}/ban`, { reason: "Tonen i kommentarerne", untilDays: 30 });
  await call(adminOf, "POST", `${await member("bent")}/ban`, { reason: "Gentagne reklamer" });
  await call(adminOf, "POST", `${await member("erik")}/expel`, { reason: "Kom aldrig til møderne" });
  await call(adminOf, "POST", `/groups/${group}/invites`, { email: "ida@theta.test" });
}
// An application: a non-public group answers a join with a PENDING membership.
for (const group of [frivillige, sommerfest]) await call("pernille", "PUT", `/groups/${group}/membership`, {});
// An admin of the PARENT only: their admin role over every sub-group of
// `have` is inherited, with no membership row in any of them.
await call("mette", "PATCH", `/groups/${have}/members/${await userId("asta")}`, { role: "admin" });

/* ── what groups hold ─────────────────────────────────────────────────── */
const rules: [number, string, [string, string | null][]][] = [
  [have, "mette", [
    ["Tal pænt til hinanden", "Vi er naboer. Uenighed er fint; personangreb er ikke."],
    ["Ingen reklamer", null],
    ["Ryd op efter dig i haven", "Redskaber tilbage i skuret, og affald i de rigtige spande."],
    ["Spørg før du høster", null],
    ["Hunde i snor", "Også de små."],
  ]],
  [frivillige, "karin", [["Del aldrig et medlems oplysninger", "Heller ikke i et skærmbillede."], ["Svar inden for et døgn", null]]],
  [sommerfest, "karin", [["Ikke et ord til resten af klubben", null]]],
  [bestyrelse, "mette", [["Referater er fortrolige", null]]],
  [noegle, "mette", [["Nøglen afleveres samme dag", null]]],
];
for (const [group, who, list] of rules) {
  for (const [title, body] of list) await call(who, "POST", `/groups/${group}/rules`, { title, ...(body ? { body } : {}) });
}

const firstPost = (group: number) =>
  scalar("select id from posts where group_id = $1 and parent_id is null and deleted_at is null order by created_at limit 1", [group]);
await call("mette", "POST", `/posts/${await firstPost(have)}/pin`);
await call("karin", "POST", `/posts/${await firstPost(frivillige)}/pin`);

// One broadcast from the parent into all three sub-groups. The fan-out is a
// job; in this process it runs on the next tick, so wait for it to finish.
const broadcast = await call("mette", "POST", `/groups/${have}/broadcasts`, {
  title: "Generalforsamling i april",
  bodyMarkdown: "Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og @[" + (await userId("jens")) + "] tager imod forslag.",
  targetGroupIds: [bestyrelse, kompost, noegle],
});
for (let i = 0; ; i++) {
  const status = (await admin`select status::text as status from broadcasts where id = ${broadcast.id}`)[0]!.status;
  if (status === "completed") break;
  if (status === "failed" || i > 100) throw new Error(`the broadcast is ${status}`);
  await new Promise((r) => setTimeout(r, 100));
}

/* ── what only SQL can say ────────────────────────────────────────────── */
// Legacy slugs: lowercase ASCII, so a slug in a path needs no percent-escape.
for (const [group, slug] of [
  [have, "haveklubben-oesterbro"],
  [frivillige, "digitale-frivillige"],
  [sommerfest, "sommerfesten"],
  [bestyrelse, "bestyrelsen"],
  [kompost, "kompostholdet"],
  [noegle, "noegleholdet"],
  [nedlagt, "nedlagt-forening"],
] as const) {
  await admin`UPDATE groups SET legacy_slug = ${slug} WHERE id = ${group}`;
}
// The numbers these rows had before the ids became random (the legacy-id
// shim, backend/src/http/legacy-ids.ts): short, so they cannot collide.
for (const [entity, oldId, newId] of [
  ["groups", 4201, have],
  ["groups", 4202, frivillige],
  ["groups", 4203, sommerfest],
  ["users", 4301, await userId("mette")],
  ["posts", 4401, await firstPost(have)],
] as const) {
  await admin`INSERT INTO legacy_ids (entity, old_id, new_id) VALUES (${entity}, ${oldId}, ${newId})`;
}
// `groups.deleted_at` is written by nothing today (DELETE is a hard delete),
// but every visibility predicate reads it, so one row has it set.
await admin`UPDATE groups SET deleted_at = ${PAST} WHERE id = ${nedlagt}`;

// The suspensions end in 2099, not thirty days after the day of seeding; and
// so does the date the member was told.
await admin`UPDATE memberships SET suspended_until = ${FAR} WHERE suspended_until IS NOT NULL`;
await admin`
  UPDATE notifications SET data = jsonb_set(data, '{until}', to_jsonb(${new Date(FAR).toISOString()}::text))
   WHERE data ? 'until' AND user_id = ${await userId("susanne")}`;
// Accounts: suspended, deleted, and two with a stored language.
await admin`UPDATE users SET suspended_at = ${PAST}, suspended_till = ${FAR} WHERE email = 'kasper@theta.test'`;
await admin`UPDATE users SET deleted_at = ${PAST} WHERE email = 'dorte@theta.test'`;
await admin`UPDATE users SET locale = 'en' WHERE email = 'emma@theta.test'`;
await admin`UPDATE users SET locale = 'kl' WHERE email = 'nuka@theta.test'`;

// A custom emoji per privacy level, under the shortcode the recording asks
// for (`gulerod`; a standard emoji's name, like `tada`, would answer as the
// standard one). The upload rows are metadata only; no bytes are served.
for (const [group, who, shortcode] of [
  [have, "mette", "gulerod"],
  [have, "mette", "vandkande"],
  [frivillige, "karin", "gulerod"],
  [sommerfest, "karin", "gulerod"],
] as const) {
  const file = `replay-emoji-${group}-${shortcode}.png`;
  await admin`
    WITH up AS (
      INSERT INTO uploads (user_id, sha1, original_filename, url, extension, content_type, filesize, width, height)
      VALUES (${await userId(who)}, ${createHash("sha1").update(file).digest("hex")}, ${`${shortcode}.png`},
              ${`/uploads/replay/${file}`}, 'png', 'image/png', 2048, 64, 64)
      RETURNING id)
    INSERT INTO custom_emojis (group_id, created_by_id, shortcode, upload_id)
    SELECT ${group}, ${await userId(who)}, ${shortcode}, up.id FROM up`;
}

// A cover for the public group (the shell reads it); metadata only, as above.
await admin`
  WITH up AS (
    INSERT INTO uploads (user_id, sha1, original_filename, url, extension, content_type, filesize, width, height)
    VALUES (${await userId("mette")}, ${createHash("sha1").update("replay-cover-have.jpg").digest("hex")}, 'faelleshaven.jpg',
            '/uploads/replay/replay-cover-have.jpg', 'jpg', 'image/jpeg', 180000, 1600, 600)
    RETURNING id)
  UPDATE groups SET cover_image_id = up.id FROM up WHERE groups.id = ${have}`;

// Sign this script's own sessions out again; the personas' recorded sessions
// are made by make-fixtures.mts and have never been seen.
await admin`DELETE FROM sessions WHERE user_id IN (
  SELECT id FROM users WHERE email = ANY(${[...cookies.keys()].map(emailOf)}))`;

await app.close();
await admin.end();
console.error(`widened: ${PERSONAS.filter((p) => !p.seeded).length} more people, 3 more groups`);
process.exit(0);
