#!/usr/bin/env node
// SPDX-License-Identifier: AGPL-3.0-or-later
/*
 * PARITY.md generator for the Rust port.
 *
 *   node rust/scripts/parity/generate.mjs            write PARITY.md, print the summary
 *   node rust/scripts/parity/generate.mjs --check    exit 1 if PARITY.md on disk is stale
 *   node rust/scripts/parity/generate.mjs --refresh  re-extract data/baseline/* from the
 *                                                    TypeScript tree (and, with
 *                                                    --rls-from-docker, from the running
 *                                                    Postgres), then write PARITY.md
 *
 * WHAT IT READS
 *
 * A normal run reads only files under rust/scripts/parity/: it never touches the
 * TypeScript tree, the database or the network, so its output is the same on any
 * machine and `--check` is stable in CI.
 *
 *   data/baseline/*      Machine-extracted snapshots of the pinned upstream baseline
 *                        (see BASELINE below). Regenerate with --refresh; do not edit.
 *     operations.json      one entry per OpenAPI operation, with its route module
 *     pages.json           one entry per page.tsx under next-app/app
 *     queues.json          the pg-boss queue names and cron schedules
 *     mail-kinds.json      the EmailKind union
 *     predicates.json      the predicates exported from backend/src/db/visibility.ts
 *     rls-policies.txt     schemaname|tablename|policyname|cmd, one policy per line:
 *                          docker exec theta-postgres psql -U theta theta_stage -Atc \
 *                            "select schemaname, tablename, policyname, cmd
 *                             from pg_policies order by 1,2,3"
 *   data/*.json          Hand-curated inventories. Every entry cites the source file it
 *                        was found in (`source`), so it can be audited.
 *     routes-outside-openapi.json, jobs.json, operator-commands.json,
 *     side-effects.json, route-visibility.json, cross-cutting.json, flows.json,
 *     mobile-native.json
 *   overrides.json       The ONLY file a port slice edits. See below.
 *
 * OVERRIDES
 *
 * A backend row starts as `fastify` / `todo` / `todo` (backend, gate, egui), a frontend
 * row as `todo` / `todo` / `todo` (web, mobile, desktop), or with the `n/a (...)` default
 * a data file gives it: data entries may carry the same status fields as overrides.json
 * for their kind of row (mobile-native.json entries must give `desktop`, and `web`
 * defaults to `n/a` there). overrides.json changes that, keyed by the row id printed in each
 * section's intro (and, for curated rows, in the Item cell):
 *
 *   {
 *     "op:GET /groups/{ref}/rules": {
 *       "backend": "rust-replay-100%",
 *       "gate": "done (verified by replay-groups)",
 *       "notes": "slice 0"
 *     },
 *     "job:theta.email":            { "backend": "rust-wired" },
 *     "rls:group_rules.group_rules_delete": { "backend": "rust-replay-100%", "gate": "n/a (enforced by Postgres)" },
 *     "page:/grupper/[slug]":       { "web": "done (verified by e2e-groups)", "desktop": "in progress",
 *                                     "ops": "GET /groups/{ref}, GET /groups/{ref}/posts" }
 *   }
 *
 * Fields (all optional):
 *   backend  fastify | rust-wired | rust-replay-100% | n/a (<reason>)
 *   gate     todo | in progress | done (verified by <gate>) | done (mock-tested) | n/a (<reason>)
 *   egui     backend rows only, information: todo | in progress | done (verified by <gate>) | n/a (<reason>)
 *   web      frontend rows: theta-web (Dioxus), parity target next-app.
 *            todo | in progress | done (verified by <gate>) | n/a (<reason>)
 *   mobile   frontend rows: Dioxus mobile, parity target the Expo app (mobile/).
 *            todo | in progress | n/a (<reason>): `done` is refused until the mobile
 *            epic (#111) defines what proves it
 *   desktop  frontend rows: theta-egui, the native desktop app.
 *            todo | in progress | done (verified by <gate>) | n/a (<reason>)
 *   notes    appended to the row's generated notes
 *   ops      frontend rows only: replaces the "Backend operations used" cell. A
 *            comma-separated list (or an array) of OpenAPI operations, each
 *            checked against data/baseline/operations.json
 * `backend`, `gate` and `egui` are refused on frontend rows (`egui` there is `desktop`
 * since ADR 0010), `web`, `mobile`, `desktop` and `ops` on backend rows. An unknown
 * row id, an unknown field or a malformed status fails the run, so a typo cannot
 * silently do nothing.
 *
 * PARITY %
 *
 *   backend   rows of sections 1-4. Done = backend is `rust-replay-100%` AND the
 *             contract gate is `done (...)` or `n/a (...)`. A row whose backend status
 *             is `n/a (...)` is left out of the denominator. (`n/a` as a backend
 *             status is this script's addition: retired queues and one-shot
 *             upstream data steps have nothing to port.)
 *   frontend  rows of section 5, one percentage per column (web, mobile, desktop).
 *             Done = that column is `done (...)`. A row whose column is `n/a (...)`
 *             is left out of that column's denominator. The egui column of
 *             sections 1-4 is information only and is not counted.
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const BASELINE = { tag: "v2026.12.01", commit: "1baff45" };

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, "../../..");
const DATA = path.join(HERE, "data");
const BASE = path.join(DATA, "baseline");
const OUT = path.join(REPO, "PARITY.md");
const SELF = "rust/scripts/parity/generate.mjs";

const args = new Set(process.argv.slice(2));
for (const a of args) {
  if (!["--check", "--refresh", "--rls-from-docker"].includes(a)) die(`unknown argument ${a}`);
}

function die(message) {
  console.error(`parity: ${message}`);
  process.exit(2);
}

/** Code-unit order: the same on every machine, unlike localeCompare. */
const cmp = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
const by = (key) => (a, b) => cmp(key(a), key(b));

const readJson = (file) => JSON.parse(fs.readFileSync(file, "utf8"));
const writeJson = (file, value) => fs.writeFileSync(file, JSON.stringify(value, null, 1) + "\n");

// ---------------------------------------------------------------------------
// --refresh: extract the baseline snapshots from the TypeScript tree
// ---------------------------------------------------------------------------

const HTTP_METHODS = ["get", "post", "put", "patch", "delete", "head", "options"];

function walk(dir, keep, out = []) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true }).sort(by((e) => e.name))) {
    if (entry.name === "node_modules" || entry.name.startsWith(".")) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full, keep, out);
    else if (keep(entry.name)) out.push(full);
  }
  return out;
}

const rel = (file) => path.relative(REPO, file).split(path.sep).join("/");

/** Every `url: "..."` in the route modules, with the `method:` nearest to it. */
function sourceRoutes() {
  const v1 = path.join(REPO, "backend/src/routes/v1");
  const files = [
    ...walk(v1, (n) => n.endsWith(".ts") && !n.includes(".test.")),
    ...walk(path.join(REPO, "backend/src/experiments"), (n) => n === "routes.ts"),
  ];
  const routes = [];
  for (const file of files) {
    // The App API is mounted under /app and is not in the OpenAPI document; its
    // urls collide with member routes, so it is listed by hand instead.
    if (rel(file) === "backend/src/routes/v1/app.ts") continue;
    const lines = fs.readFileSync(file, "utf8").split("\n");
    lines.forEach((line, i) => {
      const m = line.match(/^\s*url:\s*["'`]([^"'`]+)["'`]/);
      if (!m || !m[1].startsWith("/")) return;
      // The nearest `method: "GET"` (or `method,` / `method: definition.method`,
      // a variable: "*", any method).
      let methods = null;
      for (let d = 1; d <= 6 && !methods; d++) {
        for (const j of [i - d, i + d]) {
          const mm = lines[j]?.match(/^\s*method(?::\s*(.+?))?,\s*$/);
          if (mm) {
            methods = [...(mm[1] ?? "").matchAll(/"([A-Z]+)"/g)].map((x) => x[1]);
            if (methods.length === 0) methods = ["*"];
            break;
          }
        }
      }
      methods ??= ["*"];
      routes.push({ url: m[1], methods, file: rel(file), line: i + 1 });
    });
  }
  return routes;
}

/** Route modules registered only when THETA_INTEROP is on (routes/v1/index.ts). */
function interopModules() {
  const file = path.join(REPO, "backend/src/routes/v1/index.ts");
  const lines = fs.readFileSync(file, "utf8").split("\n");
  const imports = new Map();
  for (const line of lines) {
    const m = line.match(/^import \{ (\w+) \} from "(\.[^"]+)";/);
    if (m) imports.set(m[1], rel(path.resolve(path.dirname(file), m[2])));
  }
  const gated = new Set();
  let inBlock = false;
  for (const line of lines) {
    if (/^\s*if \(isInteropEnabled\(\)\) \{\s*$/.test(line)) inBlock = true;
    else if (inBlock && /^\s*\}\s*$/.test(line)) inBlock = false;
    const reg = line.match(/app\.register\((\w+)/);
    if (reg && (inBlock || line.includes("isInteropEnabled()"))) {
      const target = imports.get(reg[1]);
      if (target) gated.add(target);
    }
  }
  return gated;
}

function refreshOperations() {
  const doc = readJson(path.join(REPO, "backend/openapi.json"));
  const routes = sourceRoutes();
  const gated = interopModules();
  const toRegex = (url) =>
    new RegExp(
      "^" +
        url
          .split(/(\$\{[^}]+\})/)
          .map((part) => (part.startsWith("${") ? "[^/]+" : part.replace(/[.*+?^$()|[\]\\]/g, "\\$&")))
          .join("") +
        "$",
    );
  const operations = [];
  for (const [p, item] of Object.entries(doc.paths)) {
    for (const method of HTTP_METHODS) {
      const op = item[method];
      if (!op) continue;
      const METHOD = method.toUpperCase();
      // OpenAPI `{id}` is Fastify `:id`; a wildcard is `{*}` there and `*` here.
      const fastify = p.replace(/\{\*\}/g, "*").replace(/\{([^}]+)\}/g, ":$1");
      // An exact url wins; a templated one (`/posts/:id/${action}`) is tried only
      // when nothing spells the path out. Within either, a literal method wins
      // over a method given as a variable.
      const exact = routes.filter((r) => r.url === fastify);
      const templated = routes.filter((r) => r.url.includes("${") && toRegex(r.url).test(fastify));
      const pick = (list) => {
        const literal = list.filter((r) => r.methods.includes(METHOD));
        return literal.length > 0 ? literal : list.filter((r) => r.methods.includes("*"));
      };
      let hits = pick(exact);
      if (hits.length === 0) hits = pick(templated);
      const files = [...new Set(hits.map((h) => h.file))];
      const module = files.length === 1 ? files[0] : null;
      operations.push({
        method: METHOD,
        path: p,
        module,
        line: module && hits.length === 1 ? hits[0].line : null,
        visibility: op["x-theta-visibility"] ?? null,
        tier: op["x-theta-tier"] ?? null,
        unverified: op["x-theta-unverified"] ?? null,
        interop: module ? gated.has(module) : false,
        experiment: module?.match(/^backend\/src\/experiments\/([^/]+)\//)?.[1] ?? null,
      });
    }
  }
  operations.sort(by((o) => `${o.path} ${o.method}`));
  writeJson(path.join(BASE, "operations.json"), operations);

  // The reverse diff: urls in the route modules that no OpenAPI operation claimed.
  const claimed = new Set(operations.map((o) => `${o.module}:${o.path.replace(/\{\*\}/g, "*").replace(/\{([^}]+)\}/g, ":$1")}`));
  const stray = routes.filter(
    (r) => !r.url.includes("${") && !claimed.has(`${r.file}:${r.url}`),
  );
  console.log(
    `refresh: ${operations.length} operations, ${operations.filter((o) => !o.module).length} unresolved module(s)`,
  );
  for (const r of stray) console.log(`refresh: in source, not in OpenAPI: ${r.methods.join("|")} ${r.url} (${r.file}:${r.line})`);
}

function refreshPages() {
  const root = path.join(REPO, "next-app/app");
  const pages = walk(root, (n) => n === "page.tsx").map((file) => {
    const segments = path
      .relative(root, path.dirname(file))
      .split(path.sep)
      .filter((s) => s && !/^\(.*\)$/.test(s));
    return { url: "/" + segments.join("/"), file: rel(file) };
  });
  pages.sort(by((p) => p.url));
  writeJson(path.join(BASE, "pages.json"), pages);
  console.log(`refresh: ${pages.length} pages`);
}

function refreshQueues() {
  const queueFile = "backend/src/modules/notifications/queue.ts";
  const jobsFile = "backend/src/modules/notifications/jobs.ts";
  const workerFile = "backend/src/modules/notifications/worker.ts";
  const text = fs.readFileSync(path.join(REPO, queueFile), "utf8");
  const block = text.slice(text.indexOf("export const QUEUES = {"), text.indexOf("} as const;"));
  const keys = new Map();
  for (const m of block.matchAll(/^\s{2}(\w+):\s*"([^"]+)",/gm)) keys.set(m[1], m[2]);
  const crons = new Map();
  for (const m of fs.readFileSync(path.join(REPO, jobsFile), "utf8").matchAll(/\{ queue: QUEUES\.(\w+), cron: "([^"]+)" \}/g)) {
    crons.set(m[1], m[2]);
  }
  const worker = fs.readFileSync(path.join(REPO, workerFile), "utf8");
  const retiredBlock = worker.slice(worker.indexOf("const RETIRED_SCHEDULES"), worker.indexOf("];", worker.indexOf("const RETIRED_SCHEDULES")));
  const retired = [...retiredBlock.matchAll(/^\s*"([^"]+)",/gm)].map((m) => m[1]);
  const queues = [
    ...[...keys].map(([key, name]) => ({ name, key, cron: crons.get(key) ?? null, retired: false })),
    ...retired.map((name) => ({ name, key: null, cron: null, retired: true })),
  ].sort(by((q) => q.name));
  writeJson(path.join(BASE, "queues.json"), queues);
  console.log(`refresh: ${keys.size} queues, ${crons.size} schedules, ${retired.length} retired`);
}

/** The first sentence of the doc comment that ends on the line above `index`. */
function docSummary(lines, index) {
  if (!/\*\/\s*$/.test(lines[index - 1] ?? "")) return null;
  let start = index - 1;
  while (start > 0 && !/^\s*\/\*\*/.test(lines[start])) start--;
  const text = lines
    .slice(start, index)
    .map((l) => l.replace(/^\s*\/?\*+\/?\s?/, "").replace(/\*\/\s*$/, "").trim())
    .join(" ")
    .replace(/\s+/g, " ")
    .trim();
  const first = text.match(/^(.+?\.)(?=\s|$)/)?.[1] ?? text;
  const clean = first.replace(/\.$/, "");
  return clean.length > 220 ? clean.slice(0, 217).trimEnd() + "..." : clean;
}

function refreshPredicates() {
  const file = "backend/src/db/visibility.ts";
  const lines = fs.readFileSync(path.join(REPO, file), "utf8").split("\n");
  const predicates = [];
  lines.forEach((line, i) => {
    const m = line.match(/^export function (\w+)\(/);
    if (m) predicates.push({ name: m[1], summary: docSummary(lines, i), source: `${file}:${i + 1}` });
  });
  predicates.sort(by((p) => p.name));
  writeJson(path.join(BASE, "predicates.json"), predicates);
  console.log(`refresh: ${predicates.length} visibility predicates`);
}

function refreshMailKinds() {
  const text = fs.readFileSync(path.join(REPO, "backend/src/modules/mail/transport.ts"), "utf8");
  const start = text.indexOf("export type EmailKind =");
  const block = text.slice(start, text.indexOf(";", start));
  const kinds = [...block.matchAll(/^\s*\| "([a-z_]+)"/gm)].map((m) => m[1]).sort(cmp);
  writeJson(path.join(BASE, "mail-kinds.json"), kinds);
  console.log(`refresh: ${kinds.length} mail kinds`);
}

function refreshRls() {
  const sql = "select schemaname, tablename, policyname, cmd from pg_policies order by 1,2,3";
  const out = execFileSync("docker", ["exec", "theta-postgres", "psql", "-U", "theta", "theta_stage", "-Atc", sql], {
    encoding: "utf8",
  });
  fs.writeFileSync(path.join(BASE, "rls-policies.txt"), out.trim() + "\n");
  console.log(`refresh: ${out.trim().split("\n").length} RLS policies`);
}

if (args.has("--refresh")) {
  fs.mkdirSync(BASE, { recursive: true });
  refreshOperations();
  refreshPages();
  refreshQueues();
  refreshPredicates();
  refreshMailKinds();
  if (args.has("--rls-from-docker")) refreshRls();
}

// ---------------------------------------------------------------------------
// Rows
// ---------------------------------------------------------------------------

const BACKEND_RE = /^(fastify|rust-wired|rust-replay-100%|n\/a \(.+\))$/;
const GATE_RE = /^(todo|in progress|done \(verified by .+\)|done \(mock-tested\)|n\/a \(.+\))$/;
/** egui on backend rows, and the web and desktop columns. */
const STATUS_RE = /^(todo|in progress|done \(verified by .+\)|n\/a \(.+\))$/;
const MOBILE_RE = /^(todo|in progress|n\/a \(.+\))$/;

/** The frontend columns (ADR 0010): the key in overrides.json, the heading, the status rule. */
const FRONTENDS = [
  { key: "web", label: "web (dioxus)", re: STATUS_RE },
  { key: "mobile", label: "mobile (dioxus)", re: MOBILE_RE },
  { key: "desktop", label: "desktop (egui)", re: STATUS_RE },
];
const FRONTEND_KEYS = FRONTENDS.map((f) => f.key);
const FRONTEND_LABELS = FRONTENDS.map((f) => f.label).join(", ");

const rows = new Map();

/** kind: "backend" (sections 1-4) or "frontend" (section 5). */
function addRow(row) {
  if (rows.has(row.id)) die(`duplicate row id ${row.id}`);
  // A data file's status for the other kind of row would be dropped silently.
  const foreign = row.kind === "backend" ? FRONTEND_KEYS : ["backend", "gate", "egui"];
  for (const key of foreign) if (key in row) die(`${row.id}: a ${row.kind} row has no ${JSON.stringify(key)} status`);
  const full =
    row.kind === "backend"
      ? { backend: "fastify", gate: "todo", egui: "todo", notes: [], ...row }
      : { web: "todo", mobile: "todo", desktop: "todo", ops: "", notes: [], ...row };
  full.notes = [full.notes].flat().filter(Boolean);
  rows.set(row.id, full);
  return full;
}

/** A data file may give a row its starting statuses (an `n/a (...)`, usually). */
const defaults = (entry) => ({
  ...(entry.backend ? { backend: entry.backend } : {}),
  ...(entry.gate ? { gate: entry.gate } : {}),
  ...(entry.egui ? { egui: entry.egui } : {}),
  ...Object.fromEntries(FRONTEND_KEYS.filter((key) => entry[key]).map((key) => [key, entry[key]])),
});

const code = (s) => "`" + s + "`";
const src = (s) => (s ? `source: ${[s].flat().map(code).join(", ")}` : null);

// 1. Operations ------------------------------------------------------------

const operations = readJson(path.join(BASE, "operations.json"));
const operationIds = new Set();
for (const op of operations) {
  const item = `${op.method} ${op.path}`;
  operationIds.add(item);
  addRow({
    id: `op:${item}`,
    kind: "backend",
    section: "operations",
    group: op.module ?? "(unresolved)",
    item: code(item),
    notes: [
      op.module ? code(`${path.posix.basename(op.module)}${op.line ? `:${op.line}` : ""}`) : "route module not resolved",
      op.visibility,
      op.tier && op.tier !== "stable" ? op.tier : null,
      op.unverified ? "unverified allowed" : null,
      op.interop ? "only with THETA_INTEROP" : null,
      op.experiment ? `experiment ${op.experiment}` : null,
    ],
  });
}

const otherRoutes = readJson(path.join(DATA, "routes-outside-openapi.json"));
for (const r of otherRoutes) {
  addRow({
    id: `route:${r.route}`,
    kind: "backend",
    section: "routes",
    item: code(r.route),
    notes: [r.notes, src(r.source)],
    ...defaults(r),
  });
}

// 2. Jobs ------------------------------------------------------------------

const queues = readJson(path.join(BASE, "queues.json"));
const jobs = readJson(path.join(DATA, "jobs.json"));
{
  const known = new Set(queues.map((q) => q.name));
  const curated = new Set(Object.keys(jobs));
  for (const name of known) if (!curated.has(name)) die(`data/jobs.json has no entry for queue ${name}`);
  for (const name of curated) if (!known.has(name)) die(`data/jobs.json describes ${name}, which is not in data/baseline/queues.json`);
}
for (const q of queues) {
  const j = jobs[q.name];
  addRow({
    id: `job:${q.name}`,
    kind: "backend",
    section: "jobs",
    item: code(q.name),
    egui: "n/a (background job, no UI)",
    notes: [
      q.retired ? "retired upstream" : q.cron ? `cron ${code(q.cron)}` : "on demand",
      j.does,
      j.external ? `calls out: ${j.external}` : null,
      src(j.source),
    ],
    ...defaults(j),
  });
}

const operatorCommands = readJson(path.join(DATA, "operator-commands.json"));
for (const c of operatorCommands) {
  if (!c.id || !c.title || !c.source) die(`operator-commands.json: incomplete entry ${JSON.stringify(c)}`);
  addRow({
    id: `cmd:${c.id}`,
    kind: "backend",
    section: "commands",
    item: `${code(`cmd:${c.id}`)} ${c.title}`,
    egui: "n/a (operator command, no UI)",
    notes: [c.notes, src(c.source)],
    ...defaults(c),
  });
}

// 3. Side effects ----------------------------------------------------------

const sideEffects = readJson(path.join(DATA, "side-effects.json"));
for (const e of sideEffects) {
  if (!e.id || !e.category || !e.title || !e.source) die(`side-effects.json: incomplete entry ${JSON.stringify(e)}`);
  addRow({
    id: `effect:${e.id}`,
    kind: "backend",
    section: "effects",
    group: e.category,
    item: `${code(`effect:${e.id}`)} ${e.title}`,
    egui: "n/a (server-side effect, no UI)",
    notes: [e.notes, src(e.source)],
    ...defaults(e),
  });
}

{
  // Every mail kind the queue accepts is named by some mail row.
  const mailText = sideEffects
    .filter((e) => e.category.startsWith("Mail"))
    .map((e) => `${e.title} ${e.notes ?? ""}`)
    .join("\n");
  for (const kind of readJson(path.join(BASE, "mail-kinds.json"))) {
    if (!new RegExp(`(^|[^a-z_])${kind}([^a-z_]|$)`).test(mailText)) die(`side-effects.json: no mail row names the kind ${kind}`);
  }
}

// 4. RLS and visibility ----------------------------------------------------

const policies = fs
  .readFileSync(path.join(BASE, "rls-policies.txt"), "utf8")
  .split("\n")
  .filter(Boolean)
  .map((line) => {
    const [schema, table, policy, cmd] = line.split("|");
    if (!cmd) die(`rls-policies.txt: malformed line ${line}`);
    return { schema, table, policy, cmd };
  });
for (const p of policies) {
  const qualified = `${p.schema === "public" ? "" : p.schema + "."}${p.table}.${p.policy}`;
  addRow({
    id: `rls:${qualified}`,
    kind: "backend",
    section: "rls",
    item: code(qualified),
    egui: "n/a (enforced by Postgres)",
    notes: [p.cmd],
  });
}

const predicates = readJson(path.join(BASE, "predicates.json"));
for (const p of predicates) {
  addRow({
    id: `vis:predicate:${p.name}`,
    kind: "backend",
    section: "predicates",
    item: code(p.name),
    egui: "n/a (server-side rule)",
    notes: [p.summary, src(p.source)],
  });
}

const routeVisibility = readJson(path.join(DATA, "route-visibility.json"));
for (const v of routeVisibility) {
  const count = operations.filter((o) => o.visibility === v.label).length;
  addRow({
    id: `vis:route:${v.label}`,
    kind: "backend",
    section: "routeVisibility",
    item: `${code(v.label)} (${code(v.constant)})`,
    egui: "n/a (server-side rule)",
    notes: [v.notes, `${count} OpenAPI operation${count === 1 ? "" : "s"}`, src(v.source)],
    ...defaults(v),
  });
}
{
  const labels = new Set(routeVisibility.map((v) => v.label));
  for (const op of operations) {
    if (op.visibility && !labels.has(op.visibility)) die(`route-visibility.json has no entry for ${op.visibility}`);
  }
}

const crossCutting = readJson(path.join(DATA, "cross-cutting.json"));
for (const c of crossCutting) {
  if (!c.id || !c.title || !c.source) die(`cross-cutting.json: incomplete entry ${JSON.stringify(c)}`);
  addRow({
    id: `http:${c.id}`,
    kind: "backend",
    section: "crossCutting",
    item: `${code(`http:${c.id}`)} ${c.title}`,
    notes: [c.notes, src(c.source)],
    ...defaults(c),
  });
}

// 5. Frontend --------------------------------------------------------------

const checkOps = (where, ops) => {
  const list = (Array.isArray(ops) ? ops : String(ops ?? "").split(","))
    .map((op) => op.trim().replace(/^`|`$/g, ""))
    .filter(Boolean);
  for (const op of list) if (!operationIds.has(op)) die(`${where}: ${op} is not an OpenAPI operation`);
  return list.map(code).join(", ");
};

const pages = readJson(path.join(BASE, "pages.json"));
for (const p of pages) {
  addRow({
    id: `page:${p.url}`,
    kind: "frontend",
    section: "pages",
    item: code(p.url),
    notes: [src(p.file)],
  });
}

const flows = readJson(path.join(DATA, "flows.json"));
for (const f of flows) {
  if (!f.id || !f.title || !f.source) die(`flows.json: incomplete entry ${JSON.stringify(f)}`);
  addRow({
    id: `flow:${f.id}`,
    kind: "frontend",
    section: "flows",
    item: `${code(`flow:${f.id}`)} ${f.title}`,
    ops: checkOps(`flows.json ${f.id}`, f.ops),
    notes: [f.notes, src(f.source)],
    ...defaults(f),
  });
}

const mobile = readJson(path.join(DATA, "mobile-native.json"));
for (const m of mobile) {
  if (!m.id || !m.title || !m.source || !m.desktop) die(`mobile-native.json: incomplete entry ${JSON.stringify(m)}`);
  addRow({
    id: `mobile:${m.id}`,
    kind: "frontend",
    section: "mobile",
    item: `${code(`mobile:${m.id}`)} ${m.title}`,
    ops: checkOps(`mobile-native.json ${m.id}`, m.ops),
    notes: [m.notes, src(m.source)],
    web: "n/a (a native mobile feature; the web app has no counterpart)",
    ...defaults(m),
  });
}

// Overrides ----------------------------------------------------------------

const overrides = readJson(path.join(HERE, "overrides.json"));
for (const [id, o] of Object.entries(overrides).sort(by(([k]) => k))) {
  const row = rows.get(id);
  if (!row) die(`overrides.json: no row has the id ${JSON.stringify(id)}`);
  const allowed = row.kind === "backend" ? ["backend", "gate", "egui", "notes"] : [...FRONTEND_KEYS, "ops", "notes"];
  for (const [field, value] of Object.entries(o)) {
    if (field === "egui" && row.kind === "frontend") {
      die(`overrides.json: ${id}: a frontend row has no "egui" field since ADR 0010: the egui app is "desktop"`);
    }
    if (!allowed.includes(field)) die(`overrides.json: ${id}: field ${JSON.stringify(field)} is not allowed on a ${row.kind} row`);
    if (field === "ops") {
      row.ops = checkOps(`overrides.json: ${id}`, value);
      continue;
    }
    if (typeof value !== "string") die(`overrides.json: ${id}.${field} must be a string`);
    if (field === "notes") row.notes.push(value);
    else row[field] = value;
  }
}

for (const row of rows.values()) {
  if (row.kind === "backend") {
    if (!BACKEND_RE.test(row.backend)) die(`${row.id}: bad backend status ${JSON.stringify(row.backend)}`);
    if (!GATE_RE.test(row.gate)) die(`${row.id}: bad contract gate ${JSON.stringify(row.gate)}`);
    if (!STATUS_RE.test(row.egui)) die(`${row.id}: bad egui status ${JSON.stringify(row.egui)}`);
  } else {
    for (const f of FRONTENDS) {
      if (!f.re.test(row[f.key])) die(`${row.id}: bad ${f.label} status ${JSON.stringify(row[f.key])}`);
    }
  }
}

// ---------------------------------------------------------------------------
// Summary
// ---------------------------------------------------------------------------

const SECTIONS = [
  { key: "operations", side: "backend", label: "1.1 OpenAPI operations" },
  { key: "routes", side: "backend", label: "1.2 Routes outside the OpenAPI document" },
  { key: "jobs", side: "backend", label: "2.1 pg-boss queues" },
  { key: "commands", side: "backend", label: "2.2 Operator commands and other processes" },
  { key: "effects", side: "backend", label: "3 Side effects" },
  { key: "rls", side: "backend", label: "4.1 Postgres RLS policies" },
  { key: "predicates", side: "backend", label: "4.2 Visibility predicates" },
  { key: "routeVisibility", side: "backend", label: "4.3 Route visibility declarations" },
  { key: "crossCutting", side: "backend", label: "4.4 Cross-cutting HTTP behaviours" },
  { key: "pages", side: "frontend", label: "5.1 Pages" },
  { key: "flows", side: "frontend", label: "5.2 Non-page flows" },
  { key: "mobile", side: "frontend", label: "5.3 Native mobile features" },
];

const isNa = (s) => s.startsWith("n/a (");
const isDone = (s) => s.startsWith("done (");

/** Backend rows by their backend status and gate; frontend rows by one column (`key`). */
function tally(list, key) {
  let counted = 0;
  let done = 0;
  for (const row of list) {
    if (row.kind === "backend") {
      if (isNa(row.backend)) continue;
      counted++;
      if (row.backend === "rust-replay-100%" && (isDone(row.gate) || isNa(row.gate))) done++;
    } else {
      if (isNa(row[key])) continue;
      counted++;
      if (isDone(row[key])) done++;
    }
  }
  return { rows: list.length, na: list.length - counted, counted, done };
}

const percent = (t) => (t.counted === 0 ? "n/a" : `${((100 * t.done) / t.counted).toFixed(1)}%`);
const ratio = (t) => `${t.done} / ${t.counted} = ${percent(t)}`;

const all = [...rows.values()];
const inSection = (key) => all.filter((r) => r.section === key);
const frontendRows = all.filter((r) => r.kind === "frontend");
const totals = {
  backend: tally(all.filter((r) => r.kind === "backend")),
  ...Object.fromEntries(FRONTENDS.map((f) => [f.key, tally(frontendRows, f.key)])),
};
const backendSections = SECTIONS.filter((s) => s.side === "backend");
const frontendSections = SECTIONS.filter((s) => s.side === "frontend");
const sectionTallies = backendSections.map((s) => ({ ...s, ...tally(inSection(s.key)) }));
const frontendTallies = frontendSections.map((s) => ({
  ...s,
  rows: inSection(s.key).length,
  ...Object.fromEntries(FRONTENDS.map((f) => [f.key, tally(inSection(s.key), f.key)])),
}));

// ---------------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------------

/** `|` would end the cell; a bare `<` outside a code span would start an HTML tag. */
const cell = (s) =>
  String(s)
    .split("`")
    .map((part, i) => (i % 2 === 0 ? part.replace(/</g, "&lt;") : part))
    .join("`")
    .replace(/\|/g, "\\|")
    .replace(/\n/g, " ");

function table(head, body) {
  return [
    `| ${head.join(" | ")} |`,
    `| ${head.map(() => "---").join(" | ")} |`,
    ...body.map((r) => `| ${r.map(cell).join(" | ")} |`),
  ].join("\n");
}

const backendTable = (list) =>
  table(
    ["Item", "Backend status", "Contract gate", "egui status", "Notes"],
    list.map((r) => [r.item, r.backend, r.gate, r.egui, r.notes.join("; ")]),
  );

const frontendTable = (list) =>
  table(
    ["Page/flow", ...FRONTENDS.map((f) => f.label), "Backend operations used", "Notes"],
    list.map((r) => [r.item, ...FRONTENDS.map((f) => r[f.key]), r.ops, r.notes.join("; ")]),
  );

const out = [];
const p = (...lines) => out.push(...lines, "");

p("# Port parity");
p(
  "<!-- GENERATED by " + SELF + ". Do not edit by hand: edit rust/scripts/parity/overrides.json",
  "     (statuses) or rust/scripts/parity/data/*.json (inventories) and regenerate. -->",
);
p(
  "The source of truth for how far the Rust backend and the Rust frontends are from what they",
  "replace: the Fastify/TypeScript backend, the Next.js web app (by `theta-web`, Dioxus) and the",
  "Expo app (by Dioxus mobile), with `theta-egui` as the native desktop app (ADR 0009, ADR 0010).",
);
p(
  `**Baseline:** upstream tag \`${BASELINE.tag}\` (commit \`${BASELINE.commit}\`). Every row below describes`,
  "that tree. The inventories are snapshots of it under `rust/scripts/parity/data/`, so later",
  "changes to the TypeScript sources do not move this document until the baseline is re-pinned.",
);
p("## Regenerating");
p(
  "```sh",
  `node ${SELF}            # rewrite PARITY.md and print the summary`,
  `node ${SELF} --check    # CI: exit 1 if PARITY.md is stale`,
  `node ${SELF} --refresh  # re-pin: re-extract data/baseline/ from the TypeScript tree`,
  "```",
);
p(
  "A port slice changes statuses only in `rust/scripts/parity/overrides.json`, keyed by row id",
  "(the format is documented at the top of the script), and regenerates.",
);
p("## Status legend");
p(
  table(
    ["Column", "Value", "Meaning"],
    [
      ["Backend status", "`fastify`", "Not ported; served by the TypeScript backend only."],
      ["Backend status", "`rust-wired`", "Implemented in the Rust backend, not yet proven equivalent."],
      ["Backend status", "`rust-replay-100%`", "The Rust implementation answers the recorded baseline traffic identically."],
      ["Backend status", "`n/a (reason)`", "Not to be ported; left out of the parity denominator."],
      ["Contract gate", "`todo` / `in progress`", "No passing contract check yet."],
      ["Contract gate", "`done (verified by <gate>)`", "The named gate passes against the Rust implementation."],
      ["Contract gate", "`done (mock-tested)`", "Verified against a mock of the external service."],
      ["Contract gate", "`n/a (reason)`", "No contract to gate."],
      [
        "egui status (sections 1-4)",
        "`todo` / `in progress` / `done (verified by <gate>)` / `n/a (reason)`",
        "Information only: what the egui app does with the row; not counted.",
      ],
      [FRONTEND_LABELS, "`todo` / `in progress`", "Not usable in that app yet."],
      [FRONTEND_LABELS, "`n/a (reason)`", "Has no place in that app; left out of its denominator."],
      [
        "web (dioxus)",
        "`done (verified by <gate>)`",
        "Usable in `theta-web`: upstream's Playwright e2e for the flow and the `scripts/a11y` axe/WCAG checks pass against it (the gate names them).",
      ],
      [
        "mobile (dioxus)",
        "`done (...)`",
        "Not defined yet: the mobile epic (#111) defines what proves a mobile row, so the generator refuses it until then.",
      ],
      [
        "desktop (egui)",
        "`done (verified by <gate>)`",
        "Usable in `theta-egui`: its state/logic tests pass and its widgets carry AccessKit names and roles (the gate names them).",
      ],
    ],
  ),
);
p("## Parity");
p(
  "Backend: a row of sections 1-4 is done when its backend status is `rust-replay-100%` and its",
  "contract gate is `done (...)` or `n/a (...)`. Frontend: section 5 is counted once per app;",
  "a row is done for an app when its column is `done (...)`, and a row that is `n/a` for an app is",
  "left out of that app's denominator. The egui column of sections 1-4 is information only.",
);
p(
  table(
    ["", "Done / counted", "Parity"],
    [
      ["**Backend** (sections 1-4)", `${totals.backend.done} / ${totals.backend.counted}`, percent(totals.backend)],
      ...FRONTENDS.map((f) => [
        `**Frontend: ${f.label}** (section 5)`,
        `${totals[f.key].done} / ${totals[f.key].counted}`,
        percent(totals[f.key]),
      ]),
    ],
  ),
);
p(
  table(
    ["Section", "Rows", "n/a", "Done / counted", "Parity"],
    sectionTallies.map((s) => [s.label, s.rows, s.na, `${s.done} / ${s.counted}`, percent(s)]),
  ),
);
p(
  table(
    ["Section", "Rows", ...FRONTENDS.map((f) => `${f.label}: done / counted (n/a)`)],
    frontendTallies.map((s) => [
      s.label,
      s.rows,
      ...FRONTENDS.map((f) => `${ratio(s[f.key])} (${s[f.key].na})`),
    ]),
  ),
);

// 1
p("## 1. HTTP operations");
p(`### 1.1 OpenAPI operations (${inSection("operations").length})`);
p(
  "One row per operation in `backend/openapi.json`. Paths are relative to `/api/v1`. Row id:",
  "`op:` + the Item, for example `op:GET /groups/{ref}/rules`. Grouped by the route module that",
  "defines the operation, so a slice can be planned per module. Notes: the module file and line,",
  "the route's visibility declaration (section 4.3), the tier when it is not `stable`, whether an",
  "unverified member may call it, and whether the module is registered only with `THETA_INTEROP`.",
);
{
  const groups = new Map();
  for (const r of inSection("operations")) (groups.get(r.group) ?? groups.set(r.group, []).get(r.group)).push(r);
  for (const [group, list] of [...groups].sort(by(([k]) => k))) {
    p(`#### \`${group}\` (${list.length})`);
    p(backendTable(list));
  }
}
p(`### 1.2 Routes outside the OpenAPI document (${inSection("routes").length})`);
p(
  "Routes the server registers that `backend/openapi.json` does not describe: root routes outside",
  "`/api/v1`, and `/api/v1` routes registered without `defineRoute` or hidden from the document.",
  "Row id: `route:` + the Item.",
);
p(backendTable(inSection("routes")));

// 2
p("## 2. Background jobs");
p(`### 2.1 pg-boss queues (${inSection("jobs").length})`);
p(
  "One row per pg-boss queue declared in `backend/src/modules/notifications/queue.ts` (`QUEUES`),",
  "with its schedule from `SCHEDULES` in `jobs.ts`. `on demand` means enqueued by a request or by",
  "another job. Row id: `job:` + the queue name.",
);
p(backendTable(inSection("jobs")));
p(`### 2.2 Operator commands and other processes (${inSection("commands").length})`);
p(
  "Work that runs outside the queue: the worker process itself, commands an operator or a",
  "Kubernetes Job runs from the backend image, and in-process timers. Row id: the code-formatted",
  "id in the Item cell.",
);
p(backendTable(inSection("commands")));

// 3
p(`## 3. Side effects (${inSection("effects").length})`);
p("Everything the backend does outside its own database. Row id: the code-formatted id in the Item cell.");
{
  const order = [];
  for (const e of sideEffects) if (!order.includes(e.category)) order.push(e.category);
  order.forEach((category, i) => {
    const list = inSection("effects").filter((r) => r.group === category);
    p(`### 3.${i + 1} ${category} (${list.length})`);
    p(backendTable(list));
  });
}

// 4
p("## 4. RLS and visibility rules");
p(`### 4.1 Postgres RLS policies (${inSection("rls").length})`);
p(
  "One row per policy in `pg_policies` at the baseline (`data/baseline/rls-policies.txt`). The",
  "policies stay in Postgres; a row is done when the Rust backend reaches the table through a",
  "connection the policy applies to and the replay proves the same rows come back. Notes: the",
  "command the policy covers. Row id: `rls:<table>.<policy>` (`rls:<schema>.<table>.<policy>`",
  "outside `public`).",
);
p(backendTable(inSection("rls")));
p(`### 4.2 Application-level visibility predicates (${inSection("predicates").length})`);
p(
  "The SQL predicates exported from `backend/src/db/visibility.ts`, which queries compose instead",
  "of restating a rule. Row id: `vis:predicate:<name>`.",
);
p(backendTable(inSection("predicates")));
p(`### 4.3 Route-level visibility declarations (${inSection("routeVisibility").length})`);
p(
  "The `visibility` every `defineRoute` call must declare (`backend/src/http/define-route.ts`),",
  "published as `x-theta-visibility`. Row id: `vis:route:<label>`.",
);
p(backendTable(inSection("routeVisibility")));
p(`### 4.4 Cross-cutting HTTP behaviours (${inSection("crossCutting").length})`);
p("Behaviour that applies across routes and has to exist once in the Rust server. Row id: the code-formatted id in the Item cell.");
p(backendTable(inSection("crossCutting")));

// 5
p("## 5. Frontend");
p(`### 5.1 Pages (${inSection("pages").length})`);
p(
  "One row per `next-app/app/**/page.tsx`. The URL is the directory path with route groups",
  "(`(name)`) dropped. Row id: `page:` + the URL. \"Backend operations used\" is filled in by the",
  "slice that ports the page (`ops` in overrides.json).",
);
p(frontendTable(inSection("pages")));
p(`### 5.2 Non-page flows (${inSection("flows").length})`);
p("User-facing behaviour that is not one page. Row id: the code-formatted id in the Item cell.");
p(frontendTable(inSection("flows")));
p(`### 5.3 Native mobile features (${inSection("mobile").length})`);
p(
  "What the Expo app (`mobile/`) does natively, and what Dioxus mobile needs in its place (ADR 0010).",
  "They count for `mobile (dioxus)`; for the web and the desktop they are `n/a`, each with its reason.",
  "Row id: the code-formatted id in the Item cell.",
);
p(frontendTable(inSection("mobile")));

const markdown = out.join("\n").replace(/\n+$/, "\n");

// ---------------------------------------------------------------------------
// Output
// ---------------------------------------------------------------------------

const summary = [
  `Parity against ${BASELINE.tag} (${BASELINE.commit})`,
  `  backend  (sections 1-4): ${ratio(totals.backend)}`,
  ...FRONTENDS.map((f) => `  frontend ${f.label.padEnd(16)} (section 5): ${ratio(totals[f.key])}`),
  ...sectionTallies.map(
    (s) => `    ${s.label.padEnd(44)} ${String(s.rows).padStart(4)} rows, ${String(s.na).padStart(3)} n/a, ${ratio(s)}`,
  ),
  ...frontendTallies.flatMap((s) =>
    FRONTENDS.map(
      (f) =>
        `    ${`${s.label}, ${f.label}`.padEnd(44)} ${String(s.rows).padStart(4)} rows, ${String(s[f.key].na).padStart(3)} n/a, ${ratio(s[f.key])}`,
    ),
  ),
].join("\n");
console.log(summary);

if (args.has("--check")) {
  const onDisk = fs.existsSync(OUT) ? fs.readFileSync(OUT, "utf8") : null;
  if (onDisk !== markdown) {
    console.error(`parity: PARITY.md is stale. Run: node ${SELF}`);
    process.exit(1);
  }
} else {
  fs.writeFileSync(OUT, markdown);
}
