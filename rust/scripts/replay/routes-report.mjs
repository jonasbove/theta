#!/usr/bin/env node
// Writes `replay-routes.md` beside a recording's `replay-report.md`: which
// routes the front door answered in Rust and which fell back to the original.
//
//   node rust/scripts/replay/routes-report.mjs reads|writes <replay.json>
//
// `replay.sh` runs it; `<replay.json>` is what `rust-anything app replay
// --json` printed. `replay-report.md` only has the total fallback rate. This
// groups the cases by route: the recorded request of every case is matched
// against the paths of backend/openapi.json, and a case is a fallback when
// the replay says the front door passed it to the original.
//
// Everything in the output comes from the recording, the OpenAPI document and
// the wired routes, so the committed file changes only when one of them does.
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const repo = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const [mode, jsonPath] = process.argv.slice(2);
const casesDir = { reads: "rust/app-cases", writes: "rust/writes/rust/app-cases" }[mode];
if (!casesDir || !jsonPath) {
  console.error("usage: routes-report.mjs reads|writes <replay.json>");
  process.exit(2);
}

const read = (path) => readFileSync(join(repo, path), "utf8");
let replay;
try {
  replay = JSON.parse(readFileSync(jsonPath, "utf8"));
} catch (error) {
  console.error(`routes-report: the replay printed no JSON report (${error.message})`);
  process.exit(1);
}
if (!replay.fallback) {
  console.error("routes-report: the build did not count its fallbacks; was it the front door?");
  process.exit(1);
}

// The document's paths, under the same-origin server prefix (`/api/v1`).
const openapi = JSON.parse(read("backend/openapi.json"));
const prefix = openapi.servers.map((s) => s.url).find((url) => url.startsWith("/"));
const templates = Object.keys(openapi.paths).map((path) => ({
  path,
  methods: Object.keys(openapi.paths[path]).map((m) => m.toUpperCase()),
  segments: `${prefix}${path}`.split("/"),
}));
const literals = (t) => t.segments.filter((s) => !s.startsWith("{")).length;

/** The document path a request path is an instance of; the most literal one wins. */
function templateOf(method, path) {
  const segments = path.split("/");
  let best;
  for (const t of templates) {
    if (t.segments.length !== segments.length) continue;
    const fits = t.segments.every((s, i) => (s.startsWith("{") ? segments[i] !== "" : s === segments[i]));
    if (!fits) continue;
    // More literal segments first; between equals, the one that has the method.
    const better =
      !best ||
      literals(t) > literals(best) ||
      (literals(t) === literals(best) && t.methods.includes(method) && !best.methods.includes(method));
    if (better) best = t;
  }
  return best;
}

// The paths the front door hands to Rust (`rust-anything app wire`).
const wired = new Set(JSON.parse(read("rust/app/rust-anything.json")).units.flatMap((unit) => unit.routes));

/** `key = "value"` or `key = 'value'` in the `[request]` table of a case file. */
function requestField(toml, key) {
  // The table ends where the next one begins (`[request.headers]`).
  const start = toml.indexOf("[request]\n");
  const end = toml.indexOf("\n[", start + 1);
  const table = toml.slice(start, end === -1 ? undefined : end);
  const found = table.match(new RegExp(`^${key} = (?:("(?:[^"\\\\]|\\\\.)*")|'([^']*)')$`, "m"));
  if (!found) throw new Error(`no request ${key}`);
  return found[1] ? JSON.parse(found[1]) : found[2];
}

const fellBack = new Set(replay.fallback.names);
const routes = new Map();
const names = readdirSync(join(repo, casesDir, "http"))
  .filter((file) => file.endsWith(".toml"))
  .map((file) => file.slice(0, -".toml".length))
  .sort();
for (const name of names) {
  const toml = read(`${casesDir}/http/${name}.toml`);
  const method = requestField(toml, "method");
  const path = requestField(toml, "path").split("?")[0];
  const template = templateOf(method, path);
  const kind = !template ? "unknown" : wired.has(`${prefix}${template.path}`) ? "wired" : "unwired";
  const operation = template && template.methods.includes(method);
  const label = template ? `${method} ${prefix}${template.path}` : `${method} ${path}`;
  let route = routes.get(label);
  if (!route) routes.set(label, (route = { label, kind, operation, rust: [], original: [] }));
  (fellBack.has(name) ? route.original : route.rust).push(name);
}

const all = [...routes.values()].sort((a, b) => (a.label < b.label ? -1 : a.label > b.label ? 1 : 0));
const count = (list, side) => list.reduce((n, route) => n + route[side].length, 0);
const problems = [];
if (names.length !== replay.total) problems.push(`${names.length} case files, the replay ran ${replay.total}`);
if (count(all, "original") !== replay.fallback.cases)
  problems.push(`${count(all, "original")} fallbacks by route, the replay counted ${replay.fallback.cases}`);
for (const route of all)
  if (route.kind !== "wired" && route.rust.length)
    problems.push(`${route.label} is not wired, yet ${route.rust.join(", ")} did not fall back`);

const of = (kind) => all.filter((route) => route.kind === kind);
const code = (text) => `\`${text.replaceAll("|", "\\|")}\``;
const out = [];
out.push(
  "# Replay: who answered which route",
  "",
  `<!-- Generated by \`bash rust/scripts/replay/replay.sh ${mode}\`. Do not edit. -->`,
  "",
  `The ${mode.toUpperCase()} recording (\`${casesDir}\`) through the front door: ${replay.total} cases,`,
  `${replay.total - replay.fallback.cases} answered by Rust, ${replay.fallback.cases} passed to the original (the fallbacks).`,
  "A route is a path of `backend/openapi.json` and the method of the request.",
  "",
  "## Routes on wired paths",
  "",
  "The front door hands every method on a wired path to Rust. The wired routes are the",
  "methods declared in `theta-server/src/wired.rs`; any other method on the path falls back.",
  "",
);
if (of("wired").length === 0) out.push("No recorded request is for a wired path.", "");
else {
  out.push("| Route | Cases | Answered by Rust | Fell back |", "| --- | ---: | ---: | ---: |");
  for (const r of of("wired")) {
    const note = r.operation ? "" : " (not an operation of the document)";
    out.push(`| ${code(r.label)}${note} | ${r.rust.length + r.original.length} | ${r.rust.length} | ${r.original.length} |`);
  }
  out.push(
    "",
    "A request on a wired path falls back when the original answers it before its",
    "handler runs, when its method is not declared, and when the Rust handler fails.",
    "The cases:",
    "",
  );
  for (const r of of("wired")) for (const name of r.original) out.push(`- ${code(name)} (${code(r.label)})`);
  if (count(of("wired"), "original") === 0) out.push("None.");
  out.push("");
}
out.push(
  "## Routes on paths that are not wired",
  "",
  `Every case fell back: ${count(of("unwired"), "original")} cases over ${of("unwired").length} routes.`,
  "",
  "| Route | Cases |",
  "| --- | ---: |",
);
for (const r of of("unwired")) out.push(`| ${code(r.label)} | ${r.original.length} |`);
out.push("", "## Requests that are no path of the document", "");
if (of("unknown").length === 0) out.push("None.");
else {
  out.push(`Every case fell back: ${count(of("unknown"), "original")} cases.`, "", "| Request | Cases |", "| --- | ---: |");
  for (const r of of("unknown")) out.push(`| ${code(r.label)} | ${r.original.length} |`);
}
out.push("");

console.log(`Passed: ${replay.passed}/${replay.total}`);
console.log(
  `Fallback: ${replay.fallback.cases}/${replay.total} cases answered by the original; ` +
    `${count(of("wired"), "rust")} answered by Rust, on ${of("wired").filter((r) => r.rust.length).length} route(s)`,
);
if (replay.passed !== replay.total)
    console.log(`FAILED: ${replay.total - replay.passed} cases; the diff of each is in ${casesDir}/replay-report.md`);
if (problems.length) {
  for (const problem of problems) console.error(`routes-report: ${problem}`);
  process.exit(1);
}
const target = `${casesDir}/replay-routes.md`;
writeFileSync(join(repo, target), out.join("\n"));
console.log(`Routes: ${target}`);
if (replay.passed !== replay.total) process.exit(1);
