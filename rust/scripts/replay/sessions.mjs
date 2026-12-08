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
 * A second kind (#22): the signed links in a notification mail,
 * `<user id>.<expiry>.k1.<signature>` (`emailPreferencesToken` in
 * backend/src/modules/notifications/email-token.ts). The link alone is the
 * credential, so its signature is kept out like a session's secret: a case
 * carries the id, the expiry and the key id in clear and names the signature,
 *
 *   /api/v1/email-preferences/<id>.<expiry>.k1.${mail-sig:mette}
 *
 * `mail-sig:<name>=<signature>` lines in the same .sessions.env, minted by the
 * original itself (rust/scripts/email/original-tokens.mts) for the template's
 * user ids, so `mint` needs the template database. `mailLink` gives
 * gen-inputs.mjs the link with the placeholder in it.
 *
 * Swept: every file under the two case roots, `rust/app-cases/` (but its
 * `fixtures/`, which hold hashes) and `rust/writes/` (the writes recording's
 * own root: its cases are in `rust/writes/rust/app-cases/`).
 */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
const SESSIONS_FILE = join(repo, "rust/app-cases/.sessions.env");
const ROOTS = [join(repo, "rust/app-cases"), join(repo, "rust/writes")];
const SKIP = [join(repo, "rust/app-cases/fixtures"), SESSIONS_FILE];

/**
 * A session token: a key id and a 43-character base64url secret (`mintToken`
 * in backend/src/auth/tokens.ts). The same shape as .gitleaks.toml's
 * `theta-session-token`.
 */
const TOKEN = "k[0-9]+\\.[A-Za-z0-9_-]{43}";
/**
 * What `check` refuses: a token no persona owns. Except after `sig=`: a
 * media URL's signature in a recorded body has the same shape and is not a
 * credential (an HMAC over the URL under the published dev key).
 */
const LEFT_OVER = new RegExp(`(?<![?&]sig=)(?<![A-Za-z0-9_-])${TOKEN}(?![A-Za-z0-9_-])`, "g");

export const placeholder = (name) => `\${session:${name}}`;
export const secretPlaceholder = (name) => `\${session-secret:${name}}`;
const mailSigPlaceholder = (name) => `\${mail-sig:${name}}`;
/** Any placeholder: what `show` must leave none of. */
const PLACEHOLDER = /\$\{(?:session|session-secret|mail-sig):[^}]*\}/;

/**
 * The signed mail links the cases name (#22). Each is minted as at `at` (it
 * runs out a year later) for `persona`, under `purpose` (another key purpose
 * signs a link the original must refuse); `flip` is another link's signature
 * with its first character changed, a forgery one byte from the real one.
 */
const IN_2098 = Date.parse("2098-01-01T00:00:00Z"); // runs out on 2099-01-01
const MAIL_LINKS = {
  mette: { persona: "mette" },
  ole: { persona: "ole" },
  stig: { persona: "stig" },
  karin: { persona: "karin" },
  dorte: { persona: "dorte" },
  emma: { persona: "emma" },
  "mette-media-url": { persona: "mette", purpose: "media-url" },
  "mette-expired": { persona: "mette", at: Date.parse("2000-01-01T00:00:00Z") },
  "mette-flipped": { persona: "mette", flip: "mette" },
};
/** `EMAIL_TOKEN_TTL_SECONDS`; `mint` refuses a link whose expiry is not this. */
const MAIL_TTL_SECONDS = 365 * 24 * 60 * 60;
const mailExpiry = (name) => Math.floor((MAIL_LINKS[name].at ?? IN_2098) / 1000) + MAIL_TTL_SECONDS;
/** A mail link's signature: the 43-character base64url after `k1.`. */
const MAIL_SIG = /^[A-Za-z0-9_-]{43}$/;

/** The link named `name`, for the member `userId`, with its signature as a placeholder. */
export function mailLink(name, userId) {
  if (!MAIL_LINKS[name]) throw new Error(`sessions: no mail link "${name}" (MAIL_LINKS in sessions.mjs)`);
  return `${userId}.${mailExpiry(name)}.k1.${mailSigPlaceholder(name)}`;
}

function templateUserId(email) {
  const env = (k, d) => process.env[k] ?? d;
  const id = execFileSync(
    "psql",
    ["-X", "-q", "-At", "-v", "ON_ERROR_STOP=1", "-h", env("REPLAY_PGHOST", "127.0.0.1"), "-p", env("REPLAY_PGPORT", "5432"),
      "-U", env("REPLAY_ADMIN_USER", "theta"), "-d", env("REPLAY_TEMPLATE_DB", "theta_replay_template"),
      "-c", `select id from users where email = '${email}'`],
    { encoding: "utf8", env: { ...process.env, PGPASSWORD: env("REPLAY_ADMIN_PASSWORD", "theta") } },
  ).trim();
  if (!/^[0-9]+$/.test(id)) throw new Error(`sessions: no user ${email} in the template (run setup-template.sh)`);
  return id;
}

/** name -> signature, minted by the original for the template's members. */
function deriveMailSigs() {
  const sigs = {};
  const minted = (name) => {
    const { persona, at = IN_2098, purpose } = MAIL_LINKS[name];
    const id = templateUserId(`${persona}@theta.test`);
    const out = JSON.parse(
      execFileSync(
        "node",
        ["--experimental-strip-types", join(here, "../email/original-tokens.mts"),
          ...(purpose ? ["--purpose", purpose] : []), String(at), id],
        { encoding: "utf8" },
      ),
    )[id];
    const prefix = `${id}.${mailExpiry(name)}.k1.`;
    if (!out.startsWith(prefix) || !MAIL_SIG.test(out.slice(prefix.length))) {
      throw new Error(`sessions: the original's mail link for ${name} is not ${prefix}<signature>`);
    }
    return out.slice(prefix.length);
  };
  for (const [name, link] of Object.entries(MAIL_LINKS)) {
    if (link.flip) continue;
    sigs[name] = minted(name);
  }
  for (const [name, link] of Object.entries(MAIL_LINKS)) {
    if (!link.flip) continue;
    // The first character: six bits of the MAC. The last one also carries
    // two spare bits, which a lenient decoder ignores.
    const sig = sigs[link.flip];
    sigs[name] = (sig.startsWith("A") ? "B" : "A") + sig.slice(1);
  }
  return sigs;
}

/** name -> token, as make-fixtures.mts derives them. */
export function derive() {
  return JSON.parse(
    execFileSync("node", ["--experimental-strip-types", join(here, "make-fixtures.mts"), "--tokens"], {
      encoding: "utf8",
    }),
  );
}

const MAIL_PREFIX = "mail-sig:";

/** Write .sessions.env; `{ tokens, mailSigs }`, as `load` returns them. */
function mint() {
  const tokens = derive();
  const mailSigs = deriveMailSigs();
  const lines = [
    ...Object.entries(tokens).map(([name, token]) => `${name}=${token}`),
    ...Object.entries(mailSigs).map(([name, sig]) => `${MAIL_PREFIX}${name}=${sig}`),
  ];
  writeFileSync(
    SESSIONS_FILE,
    "# The replay personas' session tokens and mail-link signatures (rust/scripts/replay/sessions.mjs).\n" +
      "# Gitignored: never commit these. Valid only against the local replay snapshot.\n" +
      lines.join("\n") + "\n",
  );
  return { tokens, mailSigs };
}

/**
 * `{ tokens: name -> session token, mailSigs: name -> signature }`, from
 * .sessions.env; minted first when it is missing or lacks a mail link (a file
 * from before #22, which would leave `${mail-sig:…}` in the requests).
 */
function load() {
  if (!existsSync(SESSIONS_FILE)) return mint();
  const tokens = {};
  const mailSigs = {};
  for (const line of readFileSync(SESSIONS_FILE, "utf8").split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const at = line.indexOf("=");
    const name = line.slice(0, at);
    if (name.startsWith(MAIL_PREFIX)) mailSigs[name.slice(MAIL_PREFIX.length)] = line.slice(at + 1);
    else tokens[name] = line.slice(at + 1);
  }
  for (const [name, token] of Object.entries(tokens)) {
    if (!new RegExp(`^${TOKEN}$`).test(token) || !token.startsWith("k1.")) {
      throw new Error(`sessions: ${name} in ${SESSIONS_FILE} is not a session token`);
    }
  }
  for (const [name, sig] of Object.entries(mailSigs)) {
    if (!MAIL_SIG.test(sig)) throw new Error(`sessions: mail-sig:${name} in ${SESSIONS_FILE} is not a signature`);
  }
  if (Object.keys(MAIL_LINKS).some((name) => !mailSigs[name])) return mint();
  return { tokens, mailSigs };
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

/**
 * Refuse a token left in a case: any token-shaped value, and the personas'
 * secrets and the mail links' signatures wherever they stand (`_t=<secret>`,
 * or a signature with more after it, which no pattern can tell from other
 * text).
 */
function check({ tokens, mailSigs }) {
  const secrets = [...Object.values(tokens).map((token) => token.slice(3)), ...Object.values(mailSigs)];
  const found = [];
  for (const root of ROOTS) {
    for (const path of files(root)) {
      const text = readFileSync(path, "utf8");
      for (const match of text.matchAll(LEFT_OVER)) {
        found.push(`${relative(repo, path)}: ${match[0].slice(0, 8)}…`);
      }
      for (const secret of secrets) {
        if (text.includes(secret)) found.push(`${relative(repo, path)}: a persona's secret or a mail link's signature`);
      }
    }
  }
  if (found.length) {
    console.error(`sessions: ${found.length} session token(s) or secret(s) in the cases:`);
    for (const line of found.slice(0, 20)) console.error(`  ${line}`);
    console.error("  A case must name its session: ${session:<name>}, or a mail link's signature: ${mail-sig:<name>} (rust/scripts/replay/sessions.mjs).");
    process.exit(1);
  }
}

// A command when run, a module when imported (gen-inputs.mjs).
if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const command = process.argv[2];
  if (command === "mint") {
    const { tokens, mailSigs } = mint();
    console.log(
      `sessions: ${Object.keys(tokens).length} tokens, ${Object.keys(mailSigs).length} mail-link signatures -> ${relative(repo, SESSIONS_FILE)}`,
    );
  } else if (command === "show") {
    const { tokens, mailSigs } = load();
    const pairs = [
      ...Object.entries(tokens).flatMap(([name, token]) => [
        [placeholder(name), token],
        [secretPlaceholder(name), token.slice(3)],
      ]),
      ...Object.entries(mailSigs).map(([name, sig]) => [mailSigPlaceholder(name), sig]),
    ];
    console.log(`sessions: tokens shown in ${rewrite(pairs)} file(s)`);
    // A placeholder nobody filled in would be sent as it is, and recorded as
    // whatever the server makes of it.
    const unfilled = [];
    for (const root of ROOTS) {
      for (const path of files(root)) {
        const match = readFileSync(path, "utf8").match(PLACEHOLDER);
        if (match) unfilled.push(`${relative(repo, path)}: ${match[0]}`);
      }
    }
    if (unfilled.length) {
      console.error(`sessions: ${unfilled.length} file(s) still hold a placeholder .sessions.env has no value for:`);
      for (const line of unfilled.slice(0, 20)) console.error(`  ${line}`);
      process.exit(1);
    }
  } else if (command === "hide") {
    const secrets = load();
    const { tokens, mailSigs } = secrets;
    // The whole token first, then its secret wherever it is left on its own.
    const pairs = [
      ...Object.entries(tokens).map(([name, token]) => [token, placeholder(name)]),
      ...Object.entries(tokens).map(([name, token]) => [token.slice(3), secretPlaceholder(name)]),
      ...Object.entries(mailSigs).map(([name, sig]) => [sig, mailSigPlaceholder(name)]),
    ];
    console.log(`sessions: tokens hidden in ${rewrite(pairs)} file(s)`);
    check(secrets);
  } else if (command === "check") {
    check(load());
  } else {
    console.error("usage: sessions.mjs mint|show|hide|check");
    process.exit(2);
  }
}
