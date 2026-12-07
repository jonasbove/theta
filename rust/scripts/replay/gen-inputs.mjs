#!/usr/bin/env node
/**
 * Writes rust/app-cases/inputs.jsonl: the requests `app record` sends.
 *
 * Built from two sources so it stays broad without being hand-kept:
 *   - backend/openapi.json: every GET operation, as each persona;
 *   - the replay snapshot (the template database): real ids to put in the
 *     path, read by NAME, because the seed draws random ids.
 * plus three hand-written sections: the slice routes' edge cases (`s…`), the
 * session edge cases (`a…`) and a set of writes with their side effects (`w…`).
 *
 * Cases run in NAME order against one server, so the names are the schedule:
 * `a` auth, `r` reads, `s` slice edges. The `w` writes go to a recording of
 * their own (rust/writes), where a write cannot change what a read recorded
 * and the recorder can wait for the job queue after each one.
 *
 *   node rust/scripts/replay/gen-inputs.mjs        (needs setup-template.sh run)
 */
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
const openapi = JSON.parse(readFileSync(join(repo, "backend/openapi.json"), "utf8"));
const tokens = JSON.parse(
  execFileSync("node", ["--experimental-strip-types", join(here, "make-fixtures.mts"), "--tokens"], {
    encoding: "utf8",
  }),
);

const env = (k, d) => process.env[k] ?? d;
function sql(query) {
  return execFileSync(
    "psql",
    ["-X", "-q", "-At", "-v", "ON_ERROR_STOP=1", "-h", env("REPLAY_PGHOST", "127.0.0.1"), "-p", env("REPLAY_PGPORT", "5432"),
      "-U", env("REPLAY_ADMIN_USER", "theta"), "-d", env("REPLAY_TEMPLATE_DB", "theta_replay_template"), "-c", query],
    { encoding: "utf8", env: { ...process.env, PGPASSWORD: env("REPLAY_ADMIN_PASSWORD", "theta") } },
  ).trim();
}
const one = (query) => sql(query).split("\n")[0] || "1";

const group = (name) => one(`select id from groups where name = '${name}'`);
const user = (email) => one(`select id from users where email = '${email}'`);
const ids = {
  groups: {
    public: group("Haveklubben Østerbro"),
    private: group("Digitale frivillige"),
    secret: group("Planlægning af sommerfesten"),
    child: group("Bestyrelsen"), // private, members-only, under the public one
  },
  users: { mette: user("mette@theta.test"), ole: user("ole@theta.test") },
};
const inGroup = (table, g, extra = "") =>
  one(`select id from ${table} where group_id = ${g} ${extra} order by id limit 1`);
const resources = {
  posts: [
    inGroup("posts", ids.groups.public, "and parent_id is null and deleted_at is null"),
    inGroup("posts", ids.groups.private, "and parent_id is null and deleted_at is null"),
  ],
  events: sql("select id from events order by id limit 2").split("\n"),
  conversations: sql("select id from conversations order by id limit 2").split("\n"),
  messages: [one("select id from messages order by id limit 1")],
  users: [ids.users.mette, ids.users.ole],
  members: [ids.users.mette],
  notifications: [one(`select id from notifications where user_id = ${ids.users.mette} order by id limit 1`)],
  documents: [inGroup("documents", ids.groups.public), inGroup("documents", ids.groups.private)],
  uploads: [one("select id from uploads order by id limit 1")],
  media: [one("select id from uploads order by id limit 1")],
};
const placeholders = {
  token: "replay-not-a-token", shortcode: "tada", kind: "group", old: "1", slug: "mitid", letter: "M",
  colour: "4", file: "48.png", a: "0", b: "0", rendition: "small", videoId: "aaaaaaaaaaa", "*": "index.m3u8",
};
const requiredQuery = {
  "/search": "q=have", "/admin/users/lookup": "q=mette", "/groups/{ref}/audience-preview": "audience=open",
  "/conversations/search": "q=hej", "/conversations/with": `userIds=${ids.users.ole}`,
};
/**
 * NOT RECORDED, each for a reason a replay cannot fix: the handler calls a
 * third party (the recorder's proxy sink does not catch undici), streams, or
 * starts an OIDC round trip. They stay `fastify` in PARITY.md until a slice
 * records them against a canned `--effect-response`.
 */
const skip = [/^\/link-previews/, /^\/places\//, /^\/news/, /^\/media\/\{id\}\/(hls|mp4|poster)/,
  /^\/me\/verifications\/\{slug\}\//, /^\/me\/data-exports\/\{id\}\/download/];

const personas = ["anon", "mette", "ole", "karin"];
const auth = (persona) => (persona === "anon" ? {} : { Cookie: `_t=${tokens[persona]}` });
const slug = (s) => s.replace(/[{}*]/g, "").replace(/[^a-zA-Z0-9]+/g, "-").replace(/^-|-$/g, "").toLowerCase();

const cases = [];
const add = (name, method, path, headers = {}, body) => {
  const c = { name, method, path };
  if (Object.keys(headers).length) c.headers = headers;
  if (body !== undefined) {
    c.body = JSON.stringify(body);
    c.headers = { "Content-Type": "application/json", ...c.headers };
  }
  cases.push(c);
};

/* r: every GET, as every persona ------------------------------------------ */
let n = 0;
for (const [path, methods] of Object.entries(openapi.paths).sort(([a], [b]) => a.localeCompare(b))) {
  if (!methods.get || skip.some((re) => re.test(path))) continue;
  n += 1;
  // Expand the path once per choice of its variable segments.
  let variants = [{ path: "", tag: "" }];
  const segs = path.split("/").slice(1);
  segs.forEach((seg, i) => {
    const m = /^\{(.+)\}$/.exec(seg);
    let choices;
    if (!m) choices = [[seg, ""]];
    else if (m[1] === "ref") choices = Object.entries(ids.groups).map(([k, v]) => [v, `-${k}`]);
    else if (resources[segs[i - 1]]) choices = resources[segs[i - 1]].map((v, j) => [v, `-${j + 1}`]);
    else if (m[1] === "postId") choices = [[resources.posts[0], ""]];
    else if (m[1] === "userId") choices = [[ids.users.mette, ""]];
    else choices = [[placeholders[m[1]] ?? "1", ""]];
    variants = variants.flatMap((v) => choices.map(([val, tag]) => ({ path: `${v.path}/${val}`, tag: v.tag + tag })));
  });
  const query = requiredQuery[path] ? `?${requiredQuery[path]}` : "";
  for (const v of variants) {
    for (const persona of personas) {
      add(`r${String(n).padStart(3, "0")}-${slug(path)}${v.tag}-${persona}`, "GET", `/api/v1${v.path}${query}`, auth(persona));
    }
  }
}

/* a: the session edge cases — who the request is ---------------------------- */
const me = "/api/v1/me";
add("a01-me-bearer", "GET", me, { Authorization: `Bearer ${tokens.ole}` });
add("a02-me-bearer-lowercase-scheme", "GET", me, { Authorization: `bearer ${tokens.ole}` });
add("a03-me-bearer-beats-cookie", "GET", me, { Authorization: `Bearer ${tokens.ole}`, Cookie: `_t=${tokens.mette}` });
add("a04-me-bad-bearer-does-not-fall-back-to-cookie", "GET", me, { Authorization: "Bearer k1.nope", Cookie: `_t=${tokens.mette}` });
add("a05-me-basic-auth-falls-back-to-cookie", "GET", me, { Authorization: "Basic abc", Cookie: `_t=${tokens.mette}` });
add("a06-me-revoked", "GET", me, { Cookie: `_t=${tokens["jens-revoked"]}` });
add("a07-me-expired", "GET", me, { Cookie: `_t=${tokens["soeren-expired"]}` });
add("a08-me-unknown-kid", "GET", me, { Cookie: `_t=k9.${tokens.mette.slice(3)}` });
add("a09-me-no-kid", "GET", me, { Cookie: `_t=${tokens.mette.slice(3)}` });
add("a10-me-cookie-among-others", "GET", me, { Cookie: `theme=dark; _t=${tokens.mette}; other=1` });
add("a11-me-service-worker-client", "GET", me, { Cookie: `_t=${tokens.anne}`, "X-Theta-Client": "theta-web-sw/1.0" });
add("a12-me-anonymous-english", "GET", me, { Cookie: "theta_locale=en" });

/* s: the slice-0 route, at its edges ---------------------------------------- */
const folders = (ref) => `/api/v1/groups/${ref}/documents/folders`;
const g = ids.groups;
add("s01-folders-anne-public", "GET", folders(g.public), auth("anne"));
add("s02-folders-anne-child-parent-member-only", "GET", folders(g.child), auth("anne"));
add("s03-folders-bearer-private-member", "GET", folders(g.private), { Authorization: `Bearer ${tokens.mette}` });
add("s04-folders-revoked-private", "GET", folders(g.private), { Cookie: `_t=${tokens["jens-revoked"]}` });
add("s05-folders-expired-private", "GET", folders(g.private), { Cookie: `_t=${tokens["soeren-expired"]}` });
add("s06-folders-missing-group", "GET", folders("999999999999"), auth("mette"));
add("s07-folders-unknown-slug", "GET", folders("ingen-saadan-gruppe"), auth("mette"));
add("s08-folders-ref-zero", "GET", folders("0"), auth("mette"));
add("s09-folders-ref-negative", "GET", folders("-1"), auth("mette"));
add("s10-folders-ref-huge", "GET", folders("99999999999999999999999999"), auth("mette"));
add("s11-folders-ref-too-long", "GET", folders("a".repeat(300)), auth("mette"));
add("s12-folders-ref-leading-zero", "GET", folders(`0${g.public}`), auth("mette"));
add("s13-folders-ref-encoded", "GET", folders("%C3%B8sterbro"), auth("mette"));
add("s14-folders-unknown-query", "GET", `${folders(g.public)}?limit=1`, auth("mette"));
add("s15-folders-empty-query", "GET", `${folders(g.public)}?`, auth("mette"));
add("s16-folders-trailing-slash", "GET", `${folders(g.public)}/`, auth("mette"));
add("s17-folders-head", "HEAD", folders(g.public), auth("mette"));
// The locale is the account's, then the `theta_locale` cookie, then Danish;
// Accept-Language is NOT read (backend/src/http/locale.ts), and s18 pins that.
add("s18-folders-missing-accept-language-ignored", "GET", folders(g.private), { "Accept-Language": "en" });
add("s19-folders-missing-cookie-english", "GET", folders(g.private), { Cookie: "theta_locale=en" });
add("s20-folders-missing-cookie-greenlandic", "GET", folders(g.private), { Cookie: "theta_locale=kl" });
add("s21-folders-missing-cookie-unknown-locale", "GET", folders(g.private), { Cookie: "theta_locale=fr" });
add("s27-folders-stranger-cookie-english", "GET", folders(g.private), { Cookie: `theta_locale=en; _t=${tokens.ole}` });
add("s28-folders-unrouted-under-api", "GET", "/api/v1/groups/1/documents/folders/nope", { Cookie: "theta_locale=en" });
add("s22-folders-origin-header", "GET", folders(g.public), { Origin: "http://localhost:3000" });
add("s23-folders-request-id-header", "GET", folders(g.public), { "X-Request-Id": "abc-123" });
add("s24-folders-options", "OPTIONS", folders(g.public), {});
add("s25-folders-uppercase-path", "GET", `/API/V1/groups/${g.public}/documents/folders`, {});
add("s26-folders-double-slash", "GET", `/api/v1/groups//documents/folders`, {});

/* w: writes, with what they send and store ---------------------------------- */
const client = { "X-Theta-Client": "theta-replay/1.0" };
const as = (persona) => ({ ...client, ...auth(persona) });
add("w01-login-wrong-password", "POST", "/api/v1/sessions", client, { login: "mette@theta.test", password: "wrong-password-1234" });
add("w02-login-no-client-header", "POST", "/api/v1/sessions", {}, { login: "mette@theta.test", password: "theta-test-1234" });
add("w03-login-browser-origin", "POST", "/api/v1/sessions", { ...client, Origin: "http://localhost:3000" }, { login: "mette@theta.test", password: "theta-test-1234" });
add("w04-signup-request", "POST", "/api/v1/signup-requests", client, { email: "ny@theta.test", firstName: "Ny", lastName: "Person", password: "theta-test-5678" });
add("w05-password-reset", "POST", "/api/v1/password-resets", client, { login: "ole@theta.test" });
add("w06-login-code", "POST", "/api/v1/login-codes", client, { email: "anne@theta.test" });
add("w07-create-folder-member", "POST", folders(g.public), as("mette"), { name: "Nye referater" });
add("w08-create-folder-stranger", "POST", folders(g.private), as("ole"), { name: "Må ikke" });
add("w09-folders-after-create", "GET", folders(g.public), auth("mette"));
add("w10-post-in-group", "POST", `/api/v1/groups/${g.public}/posts`, as("mette"), { bodyMarkdown: "Hej fra optagelsen" });
add("w11-post-as-stranger", "POST", `/api/v1/groups/${g.private}/posts`, as("ole"), { bodyMarkdown: "Må ikke" });
add("w12-comment", "POST", `/api/v1/posts/${resources.posts[0]}/comments`, as("ole"), { bodyMarkdown: "En kommentar" });
add("w13-rsvp", "PUT", `/api/v1/events/${resources.events[0]}/rsvp`, as("ole"), { status: "going" });
add("w14-message", "POST", `/api/v1/conversations/${resources.conversations[0]}/messages`, as("mette"), { bodyMarkdown: "Hej igen" });
add("w15-notifications-read", "POST", "/api/v1/notifications/read", as("mette"), {});
add("w16-patch-me", "PATCH", "/api/v1/me", as("ole"), { locale: "en" });
add("w17-me-after-patch", "GET", me, auth("ole"));
add("w18-rule-as-admin", "POST", `/api/v1/groups/${g.public}/rules`, as("mette"), { title: "Tal pænt" });
add("w19-rule-as-member", "POST", `/api/v1/groups/${g.public}/rules`, as("ole"), { title: "Min regel" });
add("w20-logout", "DELETE", "/api/v1/sessions/current", as("anne"));
add("w21-me-after-logout", "GET", me, auth("anne"));

cases.sort((x, y) => (x.name < y.name ? -1 : 1));
const names = new Set(cases.map((c) => c.name));
if (names.size !== cases.length) throw new Error("duplicate case names");
// Two recordings (see record.sh): the reads, and the paced writes.
for (const [file, keep] of [
  ["rust/app-cases/inputs.jsonl", (c) => !c.name.startsWith("w")],
  ["rust/writes/inputs.jsonl", (c) => c.name.startsWith("w")],
]) {
  const subset = cases.filter(keep);
  writeFileSync(join(repo, file), subset.map((c) => JSON.stringify(c)).join("\n") + "\n");
  console.log(`${subset.length} cases -> ${file}`);
}
