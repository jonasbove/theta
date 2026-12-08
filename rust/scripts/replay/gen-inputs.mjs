#!/usr/bin/env node
/**
 * Writes rust/app-cases/inputs.jsonl: the requests `app record` sends.
 *
 * Built from two sources so it stays broad without being hand-kept:
 *   - backend/openapi.json: every GET operation, as each base persona, and
 *     every group-scoped one as each persona where they stand (`scoped`);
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
/** The first row. A miss THROWS: a request built on a made-up id records a 404 that proves nothing. */
const one = (query) => {
  const row = sql(query).split("\n")[0];
  if (!row) throw new Error(`gen-inputs: no row for: ${query} (is the template built from the current snapshot?)`);
  return row;
};

const group = (name) => one(`select id from groups where name = '${name}'`);
const user = (email) => one(`select id from users where email = '${email}'`);
const ids = {
  groups: {
    public: group("Haveklubben Østerbro"),
    private: group("Digitale frivillige"),
    secret: group("Planlægning af sommerfesten"),
    child: group("Bestyrelsen"), // private, members-only, under the public one
    open: group("Kompostholdet"), // public, open, under the public one
    membersonly: group("Nøgleholdet"), // public, members-only, under the public one
    deleted: group("Nedlagt forening"), // soft-deleted
  },
  // The legacy slugs widen-snapshot.mts gave them.
  slugs: {
    public: "haveklubben-oesterbro", private: "digitale-frivillige", secret: "sommerfesten",
    child: "bestyrelsen", deleted: "nedlagt-forening",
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
  documents: [inGroup("documents", ids.groups.public), inGroup("documents", ids.groups.private), inGroup("documents", ids.groups.secret)],
  broadcasts: [one(`select id from broadcasts where parent_group_id = ${ids.groups.public}`)],
  uploads: [one("select id from uploads order by id limit 1")],
  media: [one("select id from uploads order by id limit 1")],
};
const placeholders = {
  token: "replay-not-a-token", shortcode: "gulerod", kind: "group", old: "1", slug: "mitid", letter: "M",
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
const token = (persona) => {
  if (!tokens[persona]) throw new Error(`gen-inputs: no session for persona "${persona}" (personas.mts)`);
  return tokens[persona];
};
// `<persona>-bearer` is the same session by the app's carrier instead of the browser's.
const auth = (persona) =>
  persona === "anon" ? {}
    : persona.endsWith("-bearer") ? { Authorization: `Bearer ${token(persona.slice(0, -7))}` }
    : { Cookie: `_t=${token(persona)}` };

/**
 * WHO ASKS FOR WHICH GROUP, on every group-scoped read (`/groups/{ref}/…`).
 * The four base personas ask everywhere, as before. The rest ask where their
 * standing is (personas.mts), so the matrix grows by what it can show and
 * not by its full product: a replay runs every case, four times in CI.
 */
const standing = ["pernille", "ida", "bent", "erik", "susanne", "mads", "asta"]; // a status or a role in the group
const localised = ["emma", "nuka"]; // a stored language: the refusal is in it
const accountStates = ["kasper", "dorte", "ulla"]; // the account is suspended, deleted, unactivated
// Seen from outside the parent, and from each way of not being in it.
const outsideParent = ["pernille", "ida", "bent", "stig"];
const scoped = [
  // by id, at each privacy level; and once by the bearer carrier
  ["public", ids.groups.public, [...personas, ...standing, "emma", "ulla", "stig", "mette-bearer"]],
  ["private", ids.groups.private, [...personas, ...standing, ...localised, ...accountStates, "stig", "mette-bearer"]],
  ["secret", ids.groups.secret, [...personas, ...standing, "stig", "mette-bearer"]],
  // the sub-groups, one per audience (`child` is the private members-only one):
  // the parent's member, its admin (inherited here), a moderator of the parent
  ["child", ids.groups.child, [...personas, "anne", "asta", "mads", ...outsideParent, "mette-bearer"]],
  ["open", ids.groups.open, [...personas, "asta", "pernille", "stig", "mette-bearer"]],
  ["membersonly", ids.groups.membersonly, [...personas, "asta", "susanne", ...outsideParent, "mette-bearer"]],
  // by slug: the LISTED rule. A secret group's slug resolves for its active members only.
  ["public-slug", ids.slugs.public, personas],
  ["private-slug", ids.slugs.private, personas],
  ["secret-slug", ids.slugs.secret, [...personas, "pernille", "ida", "bent", "erik", "susanne", "stig", "mette-bearer"]],
  ["child-slug", ids.slugs.child, [...personas, "asta"]],
];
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
  let variants = [{ path: "", tag: "", who: personas }];
  const segs = path.split("/").slice(1);
  segs.forEach((seg, i) => {
    const m = /^\{(.+)\}$/.exec(seg);
    let choices;
    if (!m) choices = [[seg, ""]];
    else if (m[1] === "ref") choices = scoped.map(([k, v, who]) => [v, `-${k}`, who]);
    else if (resources[segs[i - 1]]) choices = resources[segs[i - 1]].map((v, j) => [v, `-${j + 1}`]);
    else if (m[1] === "postId") choices = [[resources.posts[0], ""]];
    else if (m[1] === "userId") choices = [[ids.users.mette, ""]];
    else choices = [[placeholders[m[1]] ?? "1", ""]];
    variants = variants.flatMap((v) =>
      choices.map(([val, tag, who]) => ({ path: `${v.path}/${val}`, tag: v.tag + tag, who: who ?? v.who })));
  });
  const query = requiredQuery[path] ? `?${requiredQuery[path]}` : "";
  for (const v of variants) {
    for (const persona of v.who) {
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
// Every persona's own state, by both carriers (#6): who am I, and which
// sessions do I hold. `tokens` has one entry per session, the two dead ones too.
for (const session of Object.keys(tokens)) {
  add(`a20-me-as-${session}-cookie`, "GET", me, auth(session));
  add(`a21-me-as-${session}-bearer`, "GET", me, auth(`${session}-bearer`));
  add(`a22-sessions-as-${session}-cookie`, "GET", "/api/v1/sessions", auth(session));
  add(`a23-sessions-as-${session}-bearer`, "GET", "/api/v1/sessions", auth(`${session}-bearer`));
}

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
// Slice 0 again, over the widened snapshot (#4): what the matrix above does
// not reach. The slug compares case-insensitively; a soft-deleted group is
// gone for its own admin, by id and by slug; an old short id is the
// original's to answer (the legacy-id shim), also when it names a real group.
add("s30-folders-slug-uppercase", "GET", folders("Haveklubben-Oesterbro"), {});
add("s31-folders-deleted-group-its-admin", "GET", folders(g.deleted), auth("anne"));
add("s32-folders-deleted-group-slug-its-admin", "GET", folders(ids.slugs.deleted), auth("anne"));
add("s33-folders-legacy-id-member", "GET", folders("4201"), auth("mette"));
add("s34-folders-legacy-id-private-stranger", "GET", folders("4202"), auth("ole"));
add("s35-folders-legacy-id-secret-anonymous", "GET", folders("4203"), {});
add("s36-folders-private-slug-bearer-member", "GET", folders(ids.slugs.private), auth("mette-bearer"));
add("s37-folders-secret-slug-bearer-suspended-member", "GET", folders(ids.slugs.secret), auth("susanne-bearer"));
add("s38-folders-secret-slug-bearer-banned", "GET", folders(ids.slugs.secret), auth("bent-bearer"));
add("s39-folders-private-bearer-suspended-account", "GET", folders(g.private), auth("kasper-bearer"));
// The account's language beats the cookie's (emma's is `en`, nuka's `kl`).
add("s40-folders-private-stored-english-beats-cookie", "GET", folders(g.private), { Cookie: `theta_locale=kl; _t=${token("emma")}` });
add("s41-folders-private-stored-greenlandic-beats-cookie", "GET", folders(g.private), { Cookie: `theta_locale=en; _t=${token("nuka")}` });
// The shell and the rules of the group that is gone, for the next slices (#5, #7).
add("s42-shell-deleted-group-its-admin", "GET", `/api/v1/groups/${g.deleted}`, auth("anne"));
add("s43-shell-deleted-group-slug-anonymous", "GET", `/api/v1/groups/${ids.slugs.deleted}`, {});
add("s44-rules-deleted-group-its-admin", "GET", `/api/v1/groups/${g.deleted}/rules`, auth("anne"));
add("s45-shell-legacy-id-member", "GET", "/api/v1/groups/4201", auth("mette"));
// The sub-groups' own slugs, from inside and outside the parent.
add("s46-folders-open-subgroup-slug-anonymous", "GET", folders("kompostholdet"), {});
add("s47-folders-members-only-subgroup-slug-anonymous", "GET", folders("noegleholdet"), {});
add("s48-folders-members-only-subgroup-slug-parent-member", "GET", folders("noegleholdet"), auth("ole"));
add("s49-folders-members-only-subgroup-slug-staff-outside", "GET", folders("noegleholdet"), auth("stig"));
add("s50-folders-secret-slug-suspended-account", "GET", folders(ids.slugs.secret), auth("kasper"));
add("s51-folders-secret-slug-admin-elsewhere", "GET", folders(ids.slugs.secret), auth("asta"));
// A page smaller than the list, for the first cursor-paged slice (#5).
add("s52-rules-first-page-of-two", "GET", `/api/v1/groups/${g.public}/rules?limit=2`, {});
add("s53-rules-first-page-of-two-member", "GET", `/api/v1/groups/${ids.slugs.public}/rules?limit=2`, auth("mette"));
// A document by its id, for platform staff outside its group (#8).
add("s54-document-private-staff-outside", "GET", `/api/v1/documents/${resources.documents[1]}`, auth("stig"));
add("s55-document-secret-staff-outside", "GET", `/api/v1/documents/${resources.documents[2]}`, auth("stig"));
add("s56-document-secret-suspended-member", "GET", `/api/v1/documents/${resources.documents[2]}`, auth("susanne"));
add("s57-document-secret-banned", "GET", `/api/v1/documents/${resources.documents[2]}`, auth("bent"));
// The list's filters and paging, and who may delete a file (#8). Every file in
// the snapshot shares one `created_at`, so `limit=1` pins the id tiebreak and
// the cursor's text key; a folder of another group is an empty page.
const docs = (ref, query) => `/api/v1/groups/${ref}/documents?${query}`;
const folderOf = (g, name) => one(`select id from document_folders where group_id = ${g} and name = '${name}'`);
const referater = folderOf(g.public, "Referater");
const vagtplaner = folderOf(g.private, "Vagtplaner");
add("s58-documents-first-page-of-two", "GET", docs(g.public, "limit=1"), auth("ole"));
add("s59-documents-first-page-of-two-anonymous", "GET", docs(ids.slugs.public, "limit=1"), {});
add("s60-documents-loose-files", "GET", docs(g.public, "folderId="), auth("ole"));
add("s61-documents-one-folder", "GET", docs(g.public, `folderId=${referater}`), auth("ole"));
add("s62-documents-one-folder-leading-zero", "GET", docs(g.public, `folderId=0${referater}`), auth("ole"));
add("s63-documents-another-groups-folder", "GET", docs(g.public, `folderId=${vagtplaner}`), auth("mette"));
add("s64-documents-private-folder-member", "GET", docs(g.private, `folderId=${vagtplaner}`), auth("mette"));
add("s65-documents-private-folder-stranger", "GET", docs(g.private, `folderId=${vagtplaner}`), auth("ole"));
add("s66-documents-search", "GET", docs(g.public, "q=REFERATER-2"), auth("ole"));
add("s67-documents-search-no-match", "GET", docs(g.public, "q=budget"), auth("ole"));
add("s68-documents-search-in-folder-paged", "GET", docs(g.public, `q=referat&folderId=${referater}&limit=1`), auth("mette"));
add("s69-documents-folder-zero", "GET", docs(g.public, "folderId=0"), auth("ole"));
add("s70-documents-folder-not-safe", "GET", docs(g.public, "folderId=99999999999999999999"), auth("ole"));
add("s71-documents-bad-cursor", "GET", docs(g.public, "cursor=nope"), auth("ole"));
add("s72-documents-bad-cursor-private-stranger", "GET", docs(g.private, "cursor=nope"), auth("ole"));
add("s73-documents-empty-cursor", "GET", docs(g.public, "cursor="), auth("ole"));
add("s74-document-public-moderator", "GET", `/api/v1/documents/${resources.documents[0]}`, auth("mads"));
add("s75-document-private-moderator", "GET", `/api/v1/documents/${resources.documents[1]}`, auth("mads"));
add("s76-document-public-plain-member", "GET", `/api/v1/documents/${resources.documents[0]}`, auth("gorm"));
add("s77-document-missing", "GET", "/api/v1/documents/999999999999999", auth("mette"));
add("s78-document-legacy-length-id", "GET", "/api/v1/documents/12345", auth("mette"));
// One document by id, as each standing the list matrix has and the four base
// personas do not show, over a file of each privacy level and of both
// members-only sub-groups (`resources.documents` covers the top-level three).
{
  const files = [
    ["public", resources.documents[0]], ["private", resources.documents[1]], ["secret", resources.documents[2]],
    ["child", inGroup("documents", g.child)], ["membersonly", inGroup("documents", g.membersonly)],
  ];
  const who = ["pernille", "ida", "erik", "asta", "anne", "kasper", "dorte", "ulla", "emma", "nuka", "mette-bearer"];
  for (const [tag, file] of files) {
    for (const persona of who) add(`s82-document-${tag}-${persona}`, "GET", `/api/v1/documents/${file}`, auth(persona));
  }
}
// A cursor PRESENTED (no recorded case did before): minted by the original's
// own `encodeCursor` under the published development key, for the page after
// the public group's newest file; then the same cursor under another group.
const mintCursor = (parts, position) =>
  execFileSync("node", ["--experimental-strip-types", "--input-type=module", "-e", `
    process.env.DATABASE_URL ??= "postgres://cursor@127.0.0.1:1/cursor";
    process.env.NODE_ENV = "development";
    const c = await import("./src/http/cursor.ts");
    const [parts, position] = JSON.parse(process.argv[1]);
    process.stdout.write(c.encodeCursor(c.cursorFingerprint(...parts), position));
  `, JSON.stringify([parts, position])], { cwd: join(repo, "backend"), encoding: "utf8", env: { ...process.env, NODE_NO_WARNINGS: "1" } });
{
  const [newest, key] = one(`select id || '|' || created_at::text from documents where group_id = ${g.public} order by created_at desc, id desc limit 1`).split("|");
  const cursor = mintCursor(["documents", Number(g.public), "", "all", ""], { unpinned: true, key, id: Number(newest) });
  add("s79-documents-second-page-by-cursor", "GET", docs(g.public, `limit=1&cursor=${cursor}`), {});
  add("s80-documents-cursor-of-another-group", "GET", docs(g.private, `limit=1&cursor=${cursor}`), auth("mette"));
  add("s81-documents-cursor-of-another-filter", "GET", docs(g.public, `limit=1&folderId=&cursor=${cursor}`), auth("ole"));
}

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
// The widened snapshot (#4): the accounts that may not sign in (#10), and who
// may put a folder on a group's shelf (#12), by id and by slug.
const login = (persona, password = "theta-test-1234") => ({ login: `${persona}@theta.test`, password });
add("w22-login-suspended-account", "POST", "/api/v1/sessions", client, login("kasper"));
add("w23-login-deleted-account", "POST", "/api/v1/sessions", client, login("dorte"));
add("w24-login-unactivated-account", "POST", "/api/v1/sessions", client, login("ulla"));
add("w25-login-wrong-password-stored-english", "POST", "/api/v1/sessions", client, login("emma", "wrong-password-1234"));
add("w26-create-folder-moderator", "POST", folders(g.private), as("mads"), { name: "Fra en moderator" });
add("w27-create-folder-suspended-member", "POST", folders(g.private), as("susanne"), { name: "Fra en suspenderet" });
add("w28-create-folder-banned", "POST", folders(g.public), as("bent"), { name: "Fra en udelukket" });
add("w29-create-folder-by-slug-inherited-admin", "POST", folders(ids.slugs.child), as("asta"), { name: "Fra overgruppens administrator" });
add("w30-login-unknown-account", "POST", "/api/v1/sessions", client, login("ingen"));
add("w31-login-legacy-password-hash", "POST", "/api/v1/sessions", client, login("gorm"));
add("w32-create-folder-plain-member", "POST", folders(g.public), as("ole"), { name: "Fra et medlem" });
add("w33-create-folder-staff-outside", "POST", folders(g.private), as("stig"), { name: "Fra en platformsmoderator" });

/* w4x, w50: what the two processes share (ADR 0006) ------------------------- */
// The session cache. Karin reads a private group's folders (answered by Rust
// through the front door, which caches her session for a minute), signs out
// (answered by the original) and reads again with the dead cookie: a 404, the
// anonymous answer, only if the sign-out reached the other process's cache.
// KARIN, because these are her first requests in the writes: her last-seen
// stamp is made by w40, so w42 is seconds inside the minute after which a
// cached session goes back to the database anyway (USER_TOUCH_INTERVAL_MS)
// and the case would pass without any invalidation.
add("w40-folders-private-before-logout", "GET", folders(g.private), auth("karin"));
add("w41-logout-karin", "DELETE", "/api/v1/sessions/current", as("karin"));
add("w42-folders-private-after-logout", "GET", folders(g.private), auth("karin"));
if (cases.some((c) => c.name.startsWith("w") && c.name < "w40" && c.headers?.Cookie?.includes(tokens.karin))) {
  throw new Error("w40 must be Karin's first request in the writes (see the note above it)");
}
// The request limiter. One anonymous client (an address of its own, behind
// the trusted loopback hop) asks WRITES_RATE_LIMIT_MAX times, alternately a
// route Rust answers and one the original answers: `x-ratelimit-remaining`
// counts down across both. The four after that are refused, two by each, in
// Danish and then in English.
// RATE_LIMIT_MAX for the writes: env.sh is the one place it is set.
const WRITES_RATE_LIMIT_MAX = Number(
  execFileSync("bash", ["-c", '. "$0" && replay_shared_settings writes && echo "$RATE_LIMIT_MAX"', join(here, "env.sh")], { encoding: "utf8" }),
);
if (!(WRITES_RATE_LIMIT_MAX >= 8)) throw new Error("RATE_LIMIT_MAX for the writes (env.sh) is too small for the w cases");
const elsewhere = { "X-Forwarded-For": "203.0.113.9" };
for (let i = 1; i <= WRITES_RATE_LIMIT_MAX + 4; i += 1) {
  const refusedInEnglish = i > WRITES_RATE_LIMIT_MAX + 2;
  add(
    `w50-limit-${String(i).padStart(2, "0")}-${i % 2 ? "rust" : "original"}${i > WRITES_RATE_LIMIT_MAX ? "-refused" : ""}`,
    "GET",
    i % 2 ? folders(g.public) : me,
    refusedInEnglish ? { ...elsewhere, Cookie: "theta_locale=en" } : elsewhere,
  );
}
// No other caller of the writes may come near the allowance, or one of the
// cases above it records a 429 instead of what it is there for. A caller is
// its credential, or the address; a sign-out moves what follows to the
// address, so count those there too.
{
  const spent = new Map();
  const signedOut = new Set();
  for (const c of cases.filter((c) => c.name.startsWith("w")).sort((x, y) => (x.name < y.name ? -1 : 1))) {
    const h = c.headers ?? {};
    const credential = h.Cookie?.match(/_t=[^;]+/)?.[0] ?? h.Authorization;
    const who = h["X-Forwarded-For"] ?? (credential && !signedOut.has(credential) ? credential : "anonymous");
    spent.set(who, (spent.get(who) ?? 0) + 1);
    if (c.method === "DELETE" && c.path === "/api/v1/sessions/current") signedOut.add(credential);
  }
  for (const [who, n] of spent) {
    if (who !== elsewhere["X-Forwarded-For"] && n > WRITES_RATE_LIMIT_MAX - 1) {
      throw new Error(`the writes send ${n} requests as ${who.slice(0, 12)}…: RATE_LIMIT_MAX is ${WRITES_RATE_LIMIT_MAX} (env.sh)`);
    }
  }
}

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
