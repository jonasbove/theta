/**
 * Writes rust/crates/theta-server/src/body/tables.rs: the data tables the
 * Rust body renderer shares with the original's dependencies, taken from the
 * packages themselves so the two cannot drift (issue #19). FORK-ONLY.
 *
 *   node rust/scripts/body/make-tables.mjs      (from the repository root)
 *
 *   - PUNCT: uc.micro's P and S categories together (markdown-it `isPunctChar`)
 *   - P, Z, CC: uc.micro's categories as linkify-it uses them
 *   - ENTITIES: every HTML named character reference the `entities` package
 *     decodes, with and without the trailing `;` where the legacy form exists
 *
 * Rerun when backend/pnpm-lock.yaml moves markdown-it, linkify-it, uc.micro,
 * entities or htmlparser2; the versions are written into the file's header.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";

const here = import.meta.dirname;
const backend = join(here, "../../../backend");
const fromBackend = createRequire(join(backend, "package.json"));
/** A package's directory, without asking for `package.json` (not always exported). */
function packageDir(req, name) {
  let dir = dirname(req.resolve(name));
  while (!existsSync(join(dir, "package.json")) || JSON.parse(readFileSync(join(dir, "package.json"), "utf8")).name !== name) {
    if (dirname(dir) === dir) throw new Error(`cannot find the package directory of ${name}`);
    dir = dirname(dir);
  }
  return dir;
}
const fromPackage = (req, name) => createRequire(join(packageDir(req, name), "package.json"));
const version = (req, name) => JSON.parse(readFileSync(join(packageDir(req, name), "package.json"), "utf8")).version;
const fromMd = fromPackage(fromBackend, "markdown-it");
const load = (req, name) => import(pathToFileURL(req.resolve(name)).href);

const uc = await load(fromMd, "uc.micro");
const entities4 = await load(fromMd, "entities/lib/decode.js");

// --- Unicode categories ---------------------------------------------------------
function ranges(test) {
  const out = [];
  let start = -1;
  for (let cp = 0; cp <= 0x110000; cp++) {
    // A lone surrogate is never a member; skip the block.
    const hit = cp < 0x110000 && !(cp >= 0xd800 && cp <= 0xdfff) && test(String.fromCodePoint(cp));
    if (hit && start < 0) start = cp;
    if (!hit && start >= 0) {
      out.push([start, cp - 1]);
      start = -1;
    }
  }
  return out;
}
const whole = (re) => new RegExp(`^(?:${re.source})$`);
const P = whole(uc.P), S = whole(uc.S), Z = whole(uc.Z), Cc = whole(uc.Cc);
const tables = {
  PUNCT: ranges((ch) => P.test(ch) || S.test(ch)),
  P: ranges((ch) => P.test(ch)),
  Z: ranges((ch) => Z.test(ch)),
  CC: ranges((ch) => Cc.test(ch)),
};

// --- named character references -----------------------------------------------------
// Walk the decode trie the way EntityDecoder.stateNamedEntity does.
const tree = entities4.htmlDecodeTree;
const VALUE_LENGTH = 0xc000;
const named = new Map();
const alphabet = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789;"].map((c) => c.charCodeAt(0));
(function walk(index, name) {
  const current = tree[index];
  const valueLength = (current & VALUE_LENGTH) >> 14;
  for (const char of alphabet) {
    const next = entities4.determineBranch(tree, current, index + Math.max(1, valueLength), char);
    if (next < 0) continue;
    const childName = name + String.fromCharCode(char);
    const childLength = (tree[next] & VALUE_LENGTH) >> 14;
    if (childLength !== 0) {
      const points = childLength === 1 ? [tree[next] & ~VALUE_LENGTH] : childLength === 2 ? [tree[next + 1]] : [tree[next + 1], tree[next + 2]];
      named.set(childName, String.fromCodePoint(...points));
    }
    // `;` ends a name; the longest name is well under 40 characters.
    if (char !== 0x3b && childName.length < 40) walk(next, childName);
  }
})(0, "");

// The walk must agree with the package's own decoder, and htmlparser2's newer
// copy of `entities` must agree with markdown-it's, or one table cannot serve both.
const fromSanitize = fromPackage(fromBackend, "sanitize-html");
const fromParser = fromPackage(fromSanitize, "htmlparser2");
const entities8 = await load(fromParser, "entities/decode");
for (const [name, value] of named) {
  const text = `&${name}${name.endsWith(";") ? "" : " "}`;
  const want = value + (name.endsWith(";") ? "" : " ");
  for (const [label, decode] of [["entities 4", entities4.decodeHTML], ["entities 8", entities8.decodeHTML]]) {
    if (decode(text) !== want) throw new Error(`${label} decodes ${text} to ${JSON.stringify(decode(text))}, the trie walk says ${JSON.stringify(want)}`);
  }
}
if (named.size < 2000) throw new Error(`only ${named.size} entities found`);

// --- write ------------------------------------------------------------------------------
const rustString = (s) => `"${[...s].map((c) => `\\u{${c.codePointAt(0).toString(16)}}`).join("")}"`;
const lines = [
  "//! GENERATED by rust/scripts/body/make-tables.mjs. Do not edit; rerun the script.",
  "//!",
  `//! From markdown-it ${version(fromBackend, "markdown-it")} (uc.micro ${version(fromMd, "uc.micro")}, entities ${version(fromMd, "entities")})`,
  `//! and sanitize-html ${version(fromBackend, "sanitize-html")} (htmlparser2 ${version(fromSanitize, "htmlparser2")}, entities ${version(fromParser, "entities")}).`,
  "",
];
const about = {
  PUNCT: "uc.micro P and S together: markdown-it's `isPunctChar`.",
  P: "uc.micro P (punctuation), as linkify-it uses it.",
  Z: "uc.micro Z (separators).",
  CC: "uc.micro Cc (control characters).",
};
for (const [name, list] of Object.entries(tables)) {
  lines.push(`/// ${about[name]} Inclusive code point ranges, ascending.`);
  lines.push(`pub(super) const ${name}: &[(u32, u32)] = &[`);
  for (let i = 0; i < list.length; i += 8) {
    lines.push(`    ${list.slice(i, i + 8).map(([a, b]) => `(0x${a.toString(16)}, 0x${b.toString(16)})`).join(", ")},`);
  }
  lines.push("];", "");
}
lines.push("/// HTML named character references, sorted by name (byte order). A name");
lines.push("/// ending in `;` is the full form; one without is a legacy form browsers");
lines.push("/// also accept.");
lines.push("pub(super) const ENTITIES: &[(&str, &str)] = &[");
const sorted = [...named.entries()].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
for (const [name, value] of sorted) lines.push(`    ("${name}", ${rustString(value)}),`);
lines.push("];", "");

const out = join(here, "../../crates/theta-server/src/body/tables.rs");
writeFileSync(out, lines.join("\n"));
console.error(`${out}: ${named.size} entities, ${tables.PUNCT.length} punctuation ranges`);
