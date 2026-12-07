/**
 * The ORIGINAL's answers for the pieces `GET /me`, `GET /meta` and
 * `GET /sessions` are built from, as vectors: what
 * `rust/crates/theta-server/tests/account_vectors.rs` holds the Rust port to
 * (`theta-server/src/state.rs`, `avatar.rs`, `platform.rs`,
 * `meta.rs`), byte for byte.
 *
 * Nothing here restates the original: every value is what its own function
 * returned. The recording proves the routes for the snapshot's people and the
 * recording's one environment; these are the inputs it cannot reach (a name
 * with no Latin letter, a state token with a deadline, a deployment
 * that sets the limits).
 *
 * Run it from `backend/` so the imports resolve `node_modules`:
 *
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/account-vectors.mts           # prints
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/account-vectors.mts --write   # rewrites the committed file
 *
 * The committed file is `rust/crates/theta-server/tests/vectors/account.json`.
 * The Rust test runs this script too and fails when its output is not the
 * committed file. It needs no database and no network.
 *
 * Sections of the output:
 *   alphabet      the letter avatar's closed set of glyphs
 *   people        a name and an avatar upload -> `displayName`, `avatarObject`
 *   states        a document -> `stateOfPayload`, `stateWithMedia` (hashing the document)
 *   stateHits     (`?ifChanged=`, the fresh state, the clock) -> `stateHit`
 *   userFeatures, newsSystemCodes   the experiments `Me` may name; the system lines that count as unread
 *   platforms     an environment -> `platformMeta()`, the poll floor and
 *                 `verificationPolicy` at the instants given
 *
 * `platforms` needs one process per environment (the original reads its
 * configuration once), so the script runs itself again with `--platform`.
 */
import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const backend = resolve(here, "../../../backend");
const self = fileURLToPath(import.meta.url);
const src = async (path: string) => import(pathToFileURL(resolve(backend, "src", path)).href);

/**
 * The environment every vector is computed in: the published dev key ring and nothing a developer's shell or
 * `backend/.env` could have set. `platforms` adds to it.
 */
const BASE_ENV: Record<string, string> = {
  PATH: process.env.PATH ?? "",
  HOME: process.env.HOME ?? "",
  NODE_ENV: "development",
  HOST: "127.0.0.1",
  // `db/client.ts` refuses to load without a URL. Nothing ever connects to it.
  DATABASE_URL: "postgres://vectors@127.0.0.1:1/vectors",
};

/** The environments `platforms` is computed for, and the instants its policy is asked at. */
const PLATFORMS: { name: string; env: Record<string, string>; at: string[] }[] = [
  { name: "defaults", env: {}, at: ["2026-12-07T12:00:00Z"] },
  {
    name: "a deployment's limits",
    env: {
      THETA_BUILD: "3f2c1a9",
      THETA_VERSION: "1.4.2",
      THETA_BUILD_COMMIT: "3f2c1a9d",
      THETA_BUILD_DATE: "2026-11-30T08:15:00Z",
      THETA_VAPID_PUBLIC_KEY: "BEl62iUYgUivxIkv69yViEuiBIa-Ib9-SkvMeAtA3LFgDzkrxZJjSgSnfckjBJuBkr3qBUYIHBQFLXYp5Nksh8U",
      THETA_VAPID_CONTACT: "mailto:drift@example.org",
      UPLOADS_MAX_IMAGE_SIZE_KB: "20480",
      UPLOADS_MAX_VIDEO_SIZE_KB: "512000",
      UPLOADS_MAX_ATTACHMENT_SIZE_KB: "51200",
      UPLOADS_MAX_IMAGE_MEGAPIXELS: "62.5",
      UPLOADS_AUTHORIZED_EXTENSIONS: "PNG| jpg ||pdf|.Zip|png",
      VIDEO_LOCAL_TUS: "0",
      THETA_LATEST_APP_IOS: "1.0.13",
      THETA_LATEST_APP_ANDROID: " 1.2 ",
      THETA_POLL_AFTER_FLOOR_MS: "20000",
    },
    at: ["2026-12-07T12:00:00Z"],
  },
  {
    name: "empty and blank settings",
    env: {
      THETA_BUILD: "",
      THETA_VERSION: "",
      THETA_BUILD_DATE: "",
      THETA_LATEST_APP_IOS: "",
      THETA_LATEST_APP_ANDROID: "  ",
      THETA_VERIFICATION_REQUIRED_FROM: " ",
      THETA_POLL_AFTER_FLOOR_MS: "5000",
      VIDEO_LOCAL_TUS: "false",
    },
    at: ["2026-12-07T12:00:00Z"],
  },
  // Mandatory verification begins at midnight in Denmark: 23:00 UTC the day
  // before in winter, 22:00 in summer, and the two days the clocks change.
  // The dates are far off so that `meta.verification.enforced`, which the
  // original computes on today's clock, does not change under the vectors.
  {
    name: "verification from a winter date",
    env: { THETA_VERIFICATION_REQUIRED_FROM: "2097-01-15" },
    at: ["2097-01-14T22:59:59.999Z", "2097-01-14T23:00:00Z", "2026-12-07T12:00:00Z"],
  },
  {
    name: "verification from a summer date",
    env: { THETA_VERIFICATION_REQUIRED_FROM: "2097-07-01" },
    at: ["2097-06-30T21:59:59.999Z", "2097-06-30T22:00:00Z"],
  },
  {
    name: "verification from the day summer time begins",
    env: { THETA_VERIFICATION_REQUIRED_FROM: "2097-03-31" },
    at: ["2097-03-30T22:59:59.999Z", "2097-03-30T23:00:00Z"],
  },
  {
    name: "verification from the day after summer time begins",
    env: { THETA_VERIFICATION_REQUIRED_FROM: "2097-04-01" },
    at: ["2097-03-31T21:59:59.999Z", "2097-03-31T22:00:00Z"],
  },
  {
    name: "verification from the day summer time ends",
    env: { THETA_VERIFICATION_REQUIRED_FROM: "2097-10-27" },
    at: ["2097-10-26T21:59:59.999Z", "2097-10-26T22:00:00Z"],
  },
  {
    name: "verification from the day after summer time ends",
    env: { THETA_VERIFICATION_REQUIRED_FROM: "2097-10-28" },
    at: ["2097-10-27T22:59:59.999Z", "2097-10-27T23:00:00Z"],
  },
  {
    name: "verification from a leap day",
    env: { THETA_VERIFICATION_REQUIRED_FROM: "2096-02-29" },
    at: ["2096-02-28T22:59:59.999Z", "2096-02-28T23:00:00Z"],
  },
  {
    name: "verification from a date that has passed",
    env: { THETA_VERIFICATION_REQUIRED_FROM: "2026-06-01" },
    at: ["2026-05-31T21:59:59.999Z", "2026-05-31T22:00:00Z"],
  },
];

if (process.argv.includes("--platform")) {
  // One environment, in a process of its own: see the header.
  const at: string[] = JSON.parse(process.argv[process.argv.indexOf("--platform") + 1] ?? "[]");
  const { platformMeta } = await src("routes/v1/meta.ts");
  const { pollFloorMs } = await src("http/adaptive-poll-floor.ts");
  const { verificationPolicy } = await src("modules/verification/policy.ts");
  const { config } = await src("config.ts");
  process.stdout.write(
    JSON.stringify({
      meta: platformMeta(),
      pollFloorMs: pollFloorMs(),
      mediaSignedWindowSeconds: config().MEDIA_SIGNED_WINDOW_SECONDS,
      policy: at.map((instant) => ({ at: instant, ...verificationPolicy(Date.parse(instant)) })),
    }),
  );
  process.exit(0);
}

for (const key of Object.keys(process.env)) delete process.env[key];
Object.assign(process.env, BASE_ENV);

const { GLYPH_PATHS } = await src("modules/uploads/letter-avatar-glyphs.ts");
const { avatarObject } = await src("http/serialize.ts");
const { displayName } = await src("modules/users/display-name.ts");
const { stateOfPayload, stateWithMedia, stateHit } = await src("http/state.ts");

/* people -------------------------------------------------------------------- */

const NAMES: (string | null)[] = [
  "Ole Pedersen", "Karin Holm", "Anne Larsen", "mette jensen", "  Søren Madsen  ", "Åse", "ægir", "Øjvind",
  null, "", "   ", "\t\n", " Nina ", "﻿Bo",
  "ß", "ßtraße", "ǖber", "ứng", "łukasz", "Łucja", "þór", "Þór", "ðór", "Ωmega", "ωmega", "άλφα", "éa", "É",
  "ﬁona", "ŉ", "ı", "i̇", "ǆ", "ǅ", "ĳ", "ñ", "ç", "đ", "ø", "œ", "ı̇", "ȷ",
  "1abc", "007", "٣", "②", "?", "!", "-", "_", ".", "/", "%", " a",
  "😀 emoji", "👩‍👩‍👧", "中文", "Ёлка", "д", "עברית", "́a", "á",
  "A".repeat(300), "å".repeat(120), "Zoë Åkesson-Ørsted the Third of Somewhere Rather Far Away Indeed",
];
const people = [
  ...NAMES.map((name, i) => ({ id: 1000 + i, name, avatarUploadId: null as number | null })),
  { id: 420347805988070, name: "Karin Holm", avatarUploadId: 284981478507742 },
  { id: 7, name: null, avatarUploadId: 12 },
].map((person) => {
  const name = displayName(person);
  return { ...person, displayName: name, avatar: avatarObject({ name, avatarUploadId: person.avatarUploadId }) };
});

/* states -------------------------------------------------------------------- */

const signed = "/api/v1/media/284981478507742/thumb?exp=1796675000&sig=k1.AbC-_d.ef";
const DOCUMENTS: unknown[] = [
  null,
  {},
  [],
  "",
  0,
  { id: 129839559312542, name: "Ole Pedersen", locale: null, can: { invite: true }, experiments: [] },
  { name: 'A "quoted" \\ name / with   and \u007f and \u0001 and \t tabs, æøå 😀' },
  { avatar: { small: "/api/v1/media/284981478507742/s48", large: "/api/v1/media/284981478507742/s256" } },
  { avatar: { small: "/api/v1/media/letter-avatars/O/0/48.png" } },
  // A credential in a name: redacted in the hash, and no deadline because it does not verify.
  { name: `see ${signed}` },
  { name: `two ${signed} and ${signed.replace("thumb", "full")} and /api/v1/media/1/full` },
  { name: "/api/v1/media/1/full?exp=abc&sig=x and /api/v1/media/2/full?exp=1000&sig= and /api/v1/media/3/full?exp=1234567890123456&sig=x" },
  { name: "/api/v1/media/1/full?exp=1000&amp;sig=x" },
];
const states = DOCUMENTS.map((document) => {
  const state = stateOfPayload(document);
  return {
    json: JSON.stringify(document ?? null),
    state,
    published: stateWithMedia(state, document, { hashesTheDocument: true }),
  };
});

const CONTENT = "st_2902ce36d8d68852";
const NOW = "2026-12-07T19:20:00Z"; // 1796671200
const HITS: (string | undefined)[] = [
  undefined, "", CONTENT, "st_0000000000000000", "ST_2902CE36D8D68852", `${CONTENT} `, ` ${CONTENT}`,
  // A deadline: one or two windows out, with and without a nonce.
  `${CONTENT}.1796677200-a1b2c3`, `${CONTENT}.1796673600-a1b2c3`, `${CONTENT}.1796673600-ffffff`,
  `${CONTENT}.1796673600-000000`, `${CONTENT}.1796673600`, `${CONTENT}.1796671200-a1b2c3`,
  `${CONTENT}.1796671201-a1b2c3`, `${CONTENT}.1796671650-a1b2c3`, `${CONTENT}.1796671651-a1b2c3`,
  `${CONTENT}.1796674799-a1b2c3`, `${CONTENT}.1796674800-a1b2c3`, `${CONTENT}.1-a`, `${CONTENT}.0-a`,
  `${CONTENT}.99999999999999999999-a`, `${CONTENT}.9007199254740991-a`, `${CONTENT}.9007199254740992-a`,
  // Not a deadline: the whole token is the content, which never matches.
  `${CONTENT}.`, `${CONTENT}.-a1b2c3`, `${CONTENT}.abc-a1b2c3`, `${CONTENT}.-5-a`, `${CONTENT}.1.5-a`,
  `${CONTENT}.1796677200-a1b2c3.`, `st_0000000000000000.1796677200-a1b2c3`, `.1796677200-a1b2c3`,
  `${CONTENT}.1796677200-`, `${CONTENT}.1796677200--`, `${CONTENT}.١٧٩٦٦٧٧٢٠٠-a`,
];
const stateHits = HITS.map((sent) => ({
  sent: sent ?? null,
  content: CONTENT,
  now: NOW,
  hit: stateHit(sent, CONTENT, Date.parse(NOW)),
}));

/* me ------------------------------------------------------------------------ */

const { USER_FEATURES } = await src("data/user-features.ts");
const { NEWS_SYSTEM_CODES } = await src("data/dms.ts");

/* platforms ----------------------------------------------------------------- */

const platforms = PLATFORMS.map(({ name, env, at }) => ({
  name,
  env,
  ...JSON.parse(
    execFileSync(process.execPath, ["--experimental-strip-types", "--no-warnings", self, "--platform", JSON.stringify(at)], {
      cwd: backend,
      env: { ...BASE_ENV, ...env },
      encoding: "utf8",
    }),
  ),
}));

const out =
  JSON.stringify(
    { alphabet: Object.keys(GLYPH_PATHS).sort(), people, states, stateHits, userFeatures: USER_FEATURES, newsSystemCodes: NEWS_SYSTEM_CODES, platforms },
    null,
    1,
  ) + "\n";
if (process.argv.includes("--write")) {
  const file = resolve(here, "../../crates/theta-server/tests/vectors/account.json");
  writeFileSync(file, out);
  console.log(`wrote ${file}`);
} else {
  process.stdout.write(out);
}
