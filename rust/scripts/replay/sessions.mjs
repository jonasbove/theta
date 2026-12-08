/**
 * The personas' session tokens, kept OUT of the tracked recordings (#134).
 *
 * A recorded case carries a placeholder where a session token goes:
 *
 *   Cookie = "_t=${session:mette}"            the whole token, `k1.<secret>`
 *   Cookie = "_t=k9.${session-secret:mette}"   its secret part alone
 *
 * The values are in `rust/app-cases/.sessions.env` (gitignored, `name=token`
 * per line), written by `mint` from make-fixtures.mts's `replayToken`: the
 * same tokens whose hashes are in the committed snapshot. Rust Anything
 * reads a case file as it is, so the harness puts the tokens in before a
 * recording or a replay and takes them out again after (`sessions.sh run`).
 *
 *   node rust/scripts/replay/sessions.mjs mint    write .sessions.env
 *   node rust/scripts/replay/sessions.mjs show    placeholders -> tokens
 *   node rust/scripts/replay/sessions.mjs hide    tokens -> placeholders, then
 *                                                 refuse any token left over
 *   node rust/scripts/replay/sessions.mjs check   only the refusal
 *
 * `hide` is idempotent and is what a branch with literal tokens in its new
 * cases runs after rebasing: it rewrites them without a re-record.
 *
 * Swept: every file under the two case roots, `rust/app-cases/` (but its
 * `fixtures/`, which hold hashes) and `rust/writes/` (the writes recording's
 * own root: its cases are in `rust/writes/rust/app-cases/`).
 */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
export const SESSIONS_FILE = join(repo, "rust/app-cases/.sessions.env");
const ROOTS = [join(repo, "rust/app-cases"), join(repo, "rust/writes")];
const SKIP = [join(repo, "rust/app-cases/fixtures"), SESSIONS_FILE];

/** A session token's secret: what follows `k1.`, 43 base64url characters. */
const SECRET = /[A-Za-z0-9_-]{43}/;
/**
 * What `check` refuses: a key id and a session-length secret. Except after
 * `sig=`: a media URL's signature in a recorded body is the same shape, and
 * is not a credential (an HMAC over the URL under the published dev key).
 */
const LEFT_OVER = /(?<![?&]sig=)\bk[0-9]+\.[A-Za-z0-9_-]{43}(?![A-Za-z0-9_-])/g;

export const placeholder = (name) => `\${session:${name}}`;
export const secretPlaceholder = (name) => `\${session-secret:${name}}`;

/** name -> token, as make-fixtures.mts derives them. */
function derive() {
  return JSON.parse(
    execFileSync("node", ["--experimental-strip-types", join(here, "make-fixtures.mts"), "--tokens"], {
      encoding: "utf8",
    }),
  );
}

function mint() {
  const tokens = derive();
  const lines = Object.entries(tokens).map(([name, token]) => `${name}=${token}`);
  writeFileSync(
    SESSIONS_FILE,
    "# The replay personas' session tokens (rust/scripts/replay/sessions.mjs).\n" +
      "# Gitignored: never commit these. Valid only against the local replay snapshot.\n" +
      lines.join("\n") + "\n",
  );
  return tokens;
}

/** name -> token, from .sessions.env (minted first when it is missing). */
function load() {
  if (!existsSync(SESSIONS_FILE)) return mint();
  const tokens = {};
  for (const line of readFileSync(SESSIONS_FILE, "utf8").split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const at = line.indexOf("=");
    tokens[line.slice(0, at)] = line.slice(at + 1);
  }
  for (const [name, token] of Object.entries(tokens)) {
    if (!/^k1\./.test(token) || !SECRET.test(token.slice(3)) || token.length !== 46) {
      throw new Error(`sessions: ${name} in ${SESSIONS_FILE} is not a session token`);
    }
  }
  return tokens;
}

function* files(dir) {
  if (SKIP.includes(dir)) return;
  for (const entry of readdirSync(dir)) {
    const path = join(dir, entry);
    if (SKIP.includes(path)) continue;
    if (statSync(path).isDirectory()) yield* files(path);
    else yield path;
  }
}

/** Apply `pairs` ([from, to], in order) to every swept file; the count changed. */
function rewrite(pairs) {
  let changed = 0;
  for (const root of ROOTS) {
    for (const path of files(root)) {
      const text = readFileSync(path, "utf8");
      let out = text;
      for (const [from, to] of pairs) out = out.replaceAll(from, to);
      if (out !== text) {
        writeFileSync(path, out);
        changed += 1;
      }
    }
  }
  return changed;
}

function check() {
  const found = [];
  for (const root of ROOTS) {
    for (const path of files(root)) {
      for (const match of readFileSync(path, "utf8").matchAll(LEFT_OVER)) {
        found.push(`${relative(repo, path)}: ${match[0].slice(0, 8)}…`);
      }
    }
  }
  if (found.length) {
    console.error(`sessions: ${found.length} session-length token(s) no persona owns:`);
    for (const line of found.slice(0, 20)) console.error(`  ${line}`);
    console.error("  A case must name its session: ${session:<name>} (rust/scripts/replay/sessions.mjs).");
    process.exit(1);
  }
}

const command = process.argv[2];
if (command === "mint") {
  const tokens = mint();
  console.log(`sessions: ${Object.keys(tokens).length} tokens -> ${relative(repo, SESSIONS_FILE)}`);
} else if (command === "show") {
  const tokens = load();
  const pairs = Object.entries(tokens).flatMap(([name, token]) => [
    [placeholder(name), token],
    [secretPlaceholder(name), token.slice(3)],
  ]);
  console.log(`sessions: tokens shown in ${rewrite(pairs)} file(s)`);
} else if (command === "hide") {
  const tokens = load();
  // The whole token first, then its secret wherever it is left on its own.
  const pairs = [
    ...Object.entries(tokens).map(([name, token]) => [token, placeholder(name)]),
    ...Object.entries(tokens).map(([name, token]) => [token.slice(3), secretPlaceholder(name)]),
  ];
  console.log(`sessions: tokens hidden in ${rewrite(pairs)} file(s)`);
  check();
} else if (command === "check") {
  check();
} else {
  console.error("usage: sessions.mjs mint|show|hide|check");
  process.exit(2);
}
