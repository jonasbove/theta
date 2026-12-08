/**
 * The original's e-mail preferences tokens (`emailPreferencesToken` in
 * backend/src/modules/notifications/email-token.ts), for the Rust side to be
 * checked against: the golden vectors in `email_preferences.rs` and the
 * replay cases' `${mail-sig:<name>}` signatures, which
 * `rust/scripts/replay/sessions.mjs mint` has this script make.
 *
 *   node --experimental-strip-types rust/scripts/email/original-tokens.mts \
 *     [--purpose <key purpose>] <nowMs> <userId>...
 *
 * prints `{"<userId>": "<token>", ...}`, minted as if at `nowMs` (so the
 * token runs out a year after it) under the published dev key ring.
 * `--purpose` signs the same payload under ANOTHER key purpose, which the
 * original must refuse: a token that looks right and is not.
 *
 * The environment below is what makes `config()` take the dev ring. Nothing
 * connects to the database; `config()` only insists the URL is set.
 */
process.env.NODE_ENV = "development";
process.env.HOST = "127.0.0.1";
process.env.DATABASE_URL ??= "postgres://unused@127.0.0.1:1/unused";
delete process.env.THETA_MASTER_KEYS;
delete process.env.THETA_ACTIVE_KEY_ID;

const { EMAIL_TOKEN_TTL_SECONDS, emailPreferencesToken } = await import(
  "../../../backend/src/modules/notifications/email-token.ts"
);
const { signWithKeyId } = await import("../../../backend/src/crypto/keys.ts");

const args = process.argv.slice(2);
let purpose: string | undefined;
if (args[0] === "--purpose") {
  purpose = args[1];
  args.splice(0, 2);
}
const [now, ...users] = args;
if (now === undefined || users.length === 0) {
  console.error("usage: original-tokens.mts [--purpose <key purpose>] <nowMs> <userId>...");
  process.exit(2);
}

function mint(id: number, nowMs: number): string {
  if (purpose === undefined) return emailPreferencesToken(id, nowMs);
  // `emailPreferencesToken`'s token, signed under the wrong purpose.
  const exp = Math.floor(nowMs / 1000) + EMAIL_TOKEN_TTL_SECONDS;
  // @ts-expect-error: the purpose is whatever the caller names.
  return `${id}.${exp}.${signWithKeyId(purpose, `email-preferences:${id}:${exp}`)}`;
}

console.log(JSON.stringify(Object.fromEntries(users.map((id) => [id, mint(Number(id), Number(now))]))));
