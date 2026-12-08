#!/usr/bin/env node
// The bookkeeping of the suite-over-HTTP gate (ADR 0007). `over-http.sh` runs
// it; it starts nothing itself.
//
//   node rust/scripts/suite/suite.mjs check
//       files.tsv and backend/test agree: every `*.test.ts` has exactly one
//       row, no row names a missing file, and a file is `in-process` exactly
//       when it never calls `buildServer()`. (`cannot`: it calls it, but
//       needs the Fastify instance itself; never run.)
//   node rust/scripts/suite/suite.mjs select wired|all|fails
//       the test files of that selection, one per line, relative to backend/.
//   node rust/scripts/suite/suite.mjs report wired|all|fails <dir>
//       reads what the run left in <dir> (vitest's JSON per shard, the
//       requests the tests sent, the requests the front door passed to the
//       original) and prints the result. Exits non-zero when a file failed,
//       a selected file did not run, or a wired route was never answered by
//       Rust, unless recorded-routes.tsv lists it (see `recordedRoutes`).
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
const backend = join(repo, "backend");
const STATUSES = ["http", "fails", "cannot", "in-process"];

function fail(message) {
  console.error(`suite over HTTP: ${message}`);
  process.exit(1);
}

/** The rows of a committed list: tab-separated, `#` comments and blank lines skipped. */
const tsv = (name) =>
  readFileSync(join(here, name), "utf8")
    .split("\n")
    .map((line, i) => ({ line, number: i + 1, cells: line.split("\t") }))
    .filter(({ line }) => line.trim() && !line.startsWith("#"));

/** files.tsv: `status<TAB>file<TAB>note`. */
function list() {
  const rows = [];
  tsv("files.tsv").forEach(({ line, number, cells }) => {
    const [status, file, note = ""] = cells;
    if (!STATUSES.includes(status) || !file) fail(`files.tsv line ${number} is not "status<TAB>file<TAB>note": ${line}`);
    if (status !== "http" && !note.trim()) fail(`files.tsv line ${number}: a ${status} row says why in its note`);
    rows.push({ status, file, note });
  });
  return rows;
}

function testFilesOnDisk(dir = join(backend, "test")) {
  const found = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) found.push(...testFilesOnDisk(path));
    else if (entry.name.endsWith(".test.ts")) found.push(relative(backend, path));
  }
  return found.sort();
}

/** A call outside a comment line; a file that only writes about it does not count. */
const callsBuildServer = (file) =>
  readFileSync(join(backend, file), "utf8")
    .split("\n")
    .some((line) => !/^\s*(\*|\/\/|\/\*)/.test(line) && /\bbuildServer\(/.test(line));

function check() {
  const rows = list();
  const listed = new Map();
  const problems = [];
  for (const row of rows) {
    if (listed.has(row.file)) problems.push(`${row.file} has two rows`);
    listed.set(row.file, row);
  }
  const onDisk = testFilesOnDisk();
  for (const file of onDisk) {
    if (!listed.has(file)) {
      problems.push(`${file} has no row: a new test file. Run it (over-http.sh, see rust/docs/rust-port.md) and add it as http, fails, cannot or in-process`);
    }
  }
  for (const row of rows) {
    if (!onDisk.includes(row.file)) {
      problems.push(`${row.file} is listed but gone: remove its row`);
      continue;
    }
    const builds = callsBuildServer(row.file);
    if (row.status === "in-process" && builds) {
      problems.push(`${row.file} is listed in-process but calls buildServer(): it sends requests, so it is http or fails`);
    }
    if (row.status !== "in-process" && !builds) {
      problems.push(`${row.file} is listed ${row.status} but never calls buildServer(): it sends nothing to the front door, so it is in-process`);
    }
  }
  if (problems.length) fail(`files.tsv and backend/test disagree:\n  ${problems.join("\n  ")}`);
  return rows;
}

const escapeRegExp = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** The two recordings, each with the front-door replay report CI diff-checks. */
const RECORDINGS = ["rust/app-cases", "rust/writes/rust/app-cases"];

/** What a recorded case asks: its method and its path without the query. */
function askedBy(dir, name) {
  const toml = readFileSync(join(repo, dir, "http", `${name}.toml`), "utf8");
  return {
    method: (toml.match(/^method = "([^"]*)"/m) ?? [])[1],
    path: (toml.match(/^path = "([^"]*)"/m) ?? [])[1]?.split("?")[0] ?? "",
  };
}

/**
 * The routes `theta-server/src/wired.rs` declares, as "METHOD /api/v1/path".
 * The manifest has paths only, and the front door hands every method on a
 * wired path to Rust, so a listed GET must not excuse another declared method.
 */
function declaredRoutes() {
  const source = readFileSync(join(repo, "rust/crates/theta-server/src/wired.rs"), "utf8");
  return new Set([...source.matchAll(/method: Method::([A-Z]+),\s*path: "([^"]+)"/g)].map((m) => `${m[1]} /api/v1${m[2]}`));
}

/**
 * recorded-routes.tsv: the wired routes (method and path) whose evidence is
 * their own recorded cases (ADR 0007, last section), checked against both
 * recordings and their committed front-door replay reports, so a row cannot
 * claim more than is true. Returns the rows and the problems found.
 */
function recordedRoutes() {
  const rows = [];
  const problems = [];
  tsv("recorded-routes.tsv").forEach(({ line, number, cells }) => {
    const [route = "", patterns = "", why = ""] = cells;
    const [method, path] = route.split(" ");
    if (!/^[A-Z]+$/.test(method ?? "") || !path || !patterns.trim() || !why.trim()) {
      problems.push(`recorded-routes.tsv line ${number} is not "METHOD path<TAB>case patterns<TAB>why": ${line}`);
      return;
    }
    rows.push({ route, method, path, patterns: patterns.split(",").map((p) => p.trim()).filter(Boolean), why });
  });
  for (const route of new Set(rows.map((row) => row.route))) {
    if (rows.filter((row) => row.route === route).length > 1) problems.push(`recorded-routes.tsv: ${route} has two rows`);
  }
  const wired = wiredRoutes();
  const declared = declaredRoutes();
  const recordings = RECORDINGS.map((dir) => {
    const report = readFileSync(join(repo, dir, "replay-routes.md"), "utf8");
    return {
      dir,
      cases: JSON.parse(readFileSync(join(repo, dir, "rust-anything.json"), "utf8")).recorded,
      report,
      // Every case that fell back on a wired path: "- `<case>` (`<METHOD> <path>`)".
      fellBack: new Set([...report.matchAll(/^- `([^`]+)` \(`/gm)].map((m) => m[1])),
    };
  });
  for (const row of rows) {
    const route = wired.find((r) => r.template === row.path);
    if (!route) {
      problems.push(`recorded-routes.tsv: ${row.path} is not wired: remove its row`);
      continue;
    }
    if (!declared.has(row.route)) {
      problems.push(`recorded-routes.tsv: ${row.route} is not declared in theta-server/src/wired.rs: remove its row`);
      continue;
    }
    // The wired table of the reports: "| `METHOD path` | cases | by Rust | fell back |".
    const tableRow = new RegExp(`^\\| \`${escapeRegExp(row.route)}\` \\| (\\d+) \\| (\\d+) \\|`, "m");
    let byRust = 0;
    for (const rec of recordings) {
      const [, cases = "0", rust = "0"] = rec.report.match(tableRow) ?? [];
      byRust += Number(rust);
      // A case missing from a stale report is neither a fallback nor Rust's:
      // the report must count exactly the cases of this route its recording has.
      const inRecording = rec.cases.filter((name) => {
        const asked = askedBy(rec.dir, name);
        return asked.method === row.method && route.matches.test(asked.path);
      }).length;
      if (Number(cases) !== inRecording) {
        problems.push(
          `recorded-routes.tsv: ${row.route}: ${rec.dir} has ${inRecording} case(s) of it, its replay-routes.md counts ${cases}: replay it again`,
        );
      }
    }
    if (byRust === 0) problems.push(`recorded-routes.tsv: no replay report has a case of ${row.route} answered by Rust`);
    for (const pattern of row.patterns) {
      const re = new RegExp(`^${escapeRegExp(pattern).replace(/\\\*/g, ".*").replace(/\\\?/g, ".")}$`);
      let found = 0;
      for (const rec of recordings) {
        for (const name of rec.cases.filter((c) => re.test(c))) {
          found += 1;
          const asked = askedBy(rec.dir, name);
          if (asked.method !== row.method || !route.matches.test(asked.path)) {
            problems.push(`recorded-routes.tsv: ${row.route}: case ${name} asks ${asked.method} ${asked.path}, not this route`);
          }
          if (rec.fellBack.has(name)) {
            problems.push(`recorded-routes.tsv: ${row.route}: case ${name} fell back to the original in ${rec.dir}/replay-routes.md: it is no evidence for Rust`);
          }
        }
      }
      if (!found) problems.push(`recorded-routes.tsv: ${row.route}: ${pattern} matches no recorded case`);
    }
  }
  return { rows, problems, declared };
}

/** The wired routes, as the front door's manifest has them. */
function wiredRoutes() {
  const manifest = JSON.parse(readFileSync(join(repo, "rust/app/rust-anything.json"), "utf8"));
  const routes = [...new Set(manifest.units.flatMap((unit) => unit.routes ?? []))];
  return routes.map((template) => {
    const parts = template.split(/\{[^}]+\}/);
    const escaped = parts.map(escapeRegExp);
    return {
      template,
      // The literal stretches of the path, for finding test files that ask for it.
      literals: parts.filter((part) => part.length > 1),
      matches: new RegExp(`^${escaped.join("[^/]+")}$`),
    };
  });
}

/**
 * `wired`: the http files that mention every literal stretch of some wired
 * route. Loose on purpose (a file that builds the path from pieces still
 * counts); the report fails when a wired route got no answer from Rust, so a
 * selection that misses a route's tests does not pass quietly.
 */
function select(mode) {
  const rows = check();
  if (mode === "all") return rows.filter((row) => row.status === "http").map((row) => row.file);
  if (mode === "fails") return rows.filter((row) => row.status === "fails").map((row) => row.file);
  if (mode !== "wired") fail("usage: suite.mjs select wired|all|fails");
  const routes = wiredRoutes();
  return rows
    .filter((row) => row.status === "http")
    .map((row) => row.file)
    .filter((file) => {
      const source = readFileSync(join(backend, file), "utf8");
      return routes.some((route) => route.literals.every((literal) => source.includes(literal)));
    });
}

/** The lines of every `<prefix><shard>.log` in the run's folder. */
function lines(dir, prefix) {
  return readdirSync(dir)
    .filter((name) => name.startsWith(prefix) && name.endsWith(".log"))
    .flatMap((name) => readFileSync(join(dir, name), "utf8").split("\n").filter(Boolean));
}

function report(mode, dir) {
  const selected = select(mode);
  const ran = new Map();
  let tests = { passed: 0, failed: 0, skipped: 0 };
  for (const name of readdirSync(dir).filter((n) => /^shard\d+\.json$/.test(n))) {
    let shard;
    try {
      shard = JSON.parse(readFileSync(join(dir, name), "utf8"));
    } catch (error) {
      fail(`${name} is not vitest's JSON report (${error.message}); did the run start?`);
    }
    for (const result of shard.testResults) {
      ran.set(relative(backend, result.name), result.status);
      for (const assertion of result.assertionResults) {
        if (assertion.status === "passed") tests.passed += 1;
        else if (assertion.status === "failed") tests.failed += 1;
        else tests.skipped += 1;
      }
    }
  }
  const passed = selected.filter((file) => ran.get(file) === "passed");
  const failed = selected.filter((file) => ran.has(file) && ran.get(file) !== "passed");
  const missing = selected.filter((file) => !ran.has(file));

  // Who answered: every request the tests sent, minus the ones the front door
  // passed to the original (its fallback log; that one also has the harness's
  // own `GET /health` polls, which are not in the first).
  const byRustOf = new Map(); // request line -> how many of it Rust answered
  const filesThatAsked = new Set();
  for (const logged of lines(dir, "requests")) {
    const [line, file = ""] = logged.split("\t");
    byRustOf.set(line, (byRustOf.get(line) ?? 0) + 1);
    filesThatAsked.add(relative(backend, file));
  }
  // An `http` file that sent nothing passed without the front door.
  const silent = selected.filter((file) => ran.has(file) && !filesThatAsked.has(file));
  const sentOf = new Map(byRustOf);
  for (const line of lines(dir, "fallbacks")) {
    if (byRustOf.get(line) > 0) byRustOf.set(line, byRustOf.get(line) - 1);
  }
  const routes = wiredRoutes().map((route) => ({ ...route, rust: 0, original: 0 }));
  let total = 0;
  let byRust = 0;
  const stray = [];
  for (const [line, count] of sentOf) {
    const answeredByRust = byRustOf.get(line);
    total += count;
    byRust += answeredByRust;
    const path = line.slice(line.indexOf(" ") + 1).split("?")[0];
    const route = routes.find((r) => r.matches.test(path));
    if (route) {
      route.rust += answeredByRust;
      route.original += count - answeredByRust;
    } else if (answeredByRust > 0) {
      stray.push(`${line} (${answeredByRust})`);
    }
  }

  const switchedOff = [...Object.entries(process.env)].some(
    ([name, value]) => name.startsWith("RUST_ANYTHING_UNIT_") && value === "original",
  );
  console.log(`\nSuite over HTTP (${mode}): ${selected.length} files selected`);
  for (const file of failed) console.log(`  FAILED  ${file}`);
  for (const file of missing) console.log(`  DID NOT RUN  ${file}`);
  for (const file of silent) console.log(`  SENT NO REQUEST  ${file}`);
  console.log("Wired routes, by who answered the suite's requests:");
  for (const route of routes) {
    console.log(`  ${route.template}: ${route.rust} by Rust, ${route.original} fell back to the original`);
  }
  console.log(
    `Passed: ${passed.length}/${selected.length} files over HTTP, ${tests.passed} tests passed, ${tests.failed} failed, ` +
      `${tests.skipped} skipped; ${total} requests, ${byRust} answered by Rust`,
  );

  if (mode === "fails") {
    // Not a gate: these files are listed as not passing. Say which pass now.
    const now = passed.filter((file) => !silent.includes(file));
    if (now.length) {
      console.log(`These pass over HTTP now; move them to http in files.tsv:\n  ${now.join("\n  ")}`);
    }
    return;
  }
  const problems = [];
  if (failed.length) problems.push(`${failed.length} file(s) failed`);
  if (missing.length) problems.push(`${missing.length} selected file(s) did not run`);
  if (silent.length) {
    problems.push(`${silent.length} file(s) sent no request to a front door: they prove nothing over HTTP, list them in-process`);
  }
  if (stray.length) {
    // Not Rust (the path is not wired) and not the original: the front door
    // answered it itself, or logged another target than the test sent.
    problems.push(
      `${stray.length} request(s) outside the wired routes did not reach the original:\n    ${stray.join("\n    ")}`,
    );
  }
  if (switchedOff) {
    console.log("A RUST_ANYTHING_UNIT_* switch is set to `original`: this run did not test Rust (a control run).");
  } else {
    // A listed route is exempt below only while no request of this run asked
    // it at all: once an `http` file asks it, the suite proves it (or shows
    // that it falls back), and its row goes.
    const listed = recordedRoutes();
    problems.push(...listed.problems);
    for (const row of listed.rows) {
      const route = routes.find((r) => r.template === row.path);
      let sent = 0;
      let answered = 0;
      for (const [line, count] of sentOf) {
        const [method, target = ""] = line.split(" ");
        if (method === row.method && route?.matches.test(target.split("?")[0])) {
          sent += count;
          answered += byRustOf.get(line);
        }
      }
      if (sent > 0) {
        problems.push(
          `${row.route} is in recorded-routes.tsv but this run asked it (${sent} request(s), ${answered} answered by Rust): ` +
            `an http file asks it, so remove its row`,
        );
      } else {
        console.log(`  ${row.route}: proven by its recorded cases (recorded-routes.tsv), not by this run`);
      }
    }
    // A path is exempt only when every method wired.rs declares on it is listed.
    const exempt = new Set(
      routes
        .map((r) => r.template)
        .filter((template) => {
          const onPath = [...listed.declared].filter((route) => route.slice(route.indexOf(" ") + 1) === template);
          return onPath.length > 0 && onPath.every((route) => listed.rows.some((row) => row.route === route));
        }),
    );
    for (const route of routes.filter((r) => r.rust === 0 && !exempt.has(r.template))) {
      problems.push(
        `no request of this run was answered by Rust on ${route.template}: the gate proves nothing about it ` +
          `(does a selected file ask for it? does every request fall back?)`,
      );
    }
  }
  if (problems.length) fail(problems.join("\n  "));
}

const [command, mode, dir] = process.argv.slice(2);
if (command === "check") {
  const rows = check();
  const recorded = recordedRoutes();
  if (recorded.problems.length) fail(recorded.problems.join("\n  "));
  const count = (status) => rows.filter((row) => row.status === status).length;
  console.log(
    `files.tsv: ${rows.length} test files; ${count("http")} http, ${count("fails")} fails, ${count("cannot")} cannot, ${count("in-process")} in-process`,
  );
} else if (command === "select" && mode) {
  console.log(select(mode).join("\n"));
} else if (command === "report" && mode && dir) {
  report(mode, dir);
} else {
  fail("usage: suite.mjs check | select wired|all|fails | report wired|all|fails <dir>");
}
