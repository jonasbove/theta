/**
 * The ORIGINAL's cursor scheme (`backend/src/http/cursor.ts`), as vectors:
 * what `rust/crates/theta-server/tests/paging.rs` holds the Rust port
 * (`theta-server/src/paging.rs`) to, byte for byte, in both directions.
 *
 * Nothing here restates the original. The fingerprints, the cursors and the
 * `page` objects are what `cursorFingerprint`, `encodeCursor`, `decodeCursor`
 * and `pageInfo` answer under a key ring; the one thing this file does itself
 * is SIGN a few blobs the original would never mint (`signed`), with the
 * original's own `purposeKey`, to see what its `decodeCursor` makes of them.
 *
 * Run it from `backend/` so the imports resolve `node_modules`:
 *
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/cursor-vectors.mts           # prints
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/cursor-vectors.mts --write   # rewrites the committed file
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/cursor-vectors.mts --decode  # the reverse direction
 *
 * The committed file is `rust/crates/theta-server/tests/vectors/cursor.json`.
 * The Rust test runs this script too and fails when its output is not the
 * committed file. It needs no database and no network.
 *
 * `--decode` is the reverse direction: it reads
 * `{"ring": <name>, "cases": [{"parts": [...], "cursor": "..."}]}` on stdin
 * and prints, for each case, what the ORIGINAL's `decodeCursor` answers: the
 * position, or the problem code. The Rust test hands it cursors Rust minted.
 *
 * Sections of the output, per ring:
 *   fingerprints  parts -> `cursorFingerprint(...parts)`
 *   cursors       parts + position -> `encodeCursor`, and back through `decodeCursor`
 *   presented     a cursor, presented against parts -> the problem (or, once, the position)
 *   signed        a blob with a valid signature -> the position, or the problem
 *   pages         `pageInfo` input -> the `page` object, as the JSON text it is sent as
 * and once: `limits` (`limitOf`, `DEFAULT_LIMIT`, `MAX_LIMIT`).
 */
import { createHmac } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// `db/client.ts` refuses to load without a URL; nothing here connects to it.
process.env.DATABASE_URL ??= "postgres://vectors@127.0.0.1:1/vectors";
// The published development key is only allowed locally.
process.env.NODE_ENV = "development";
process.env.HOST = "127.0.0.1";

const here = dirname(fileURLToPath(import.meta.url));
const backend = resolve(here, "../../../backend");
const src = async (path: string) => import(pathToFileURL(resolve(backend, "src", path)).href);

const { resetConfig } = await src("config.ts");
const cursor = await src("http/cursor.ts");
const { purposeKey, activeKeyId } = await src("crypto/keys.ts");
const { Problem } = await src("http/problems.ts");

type Part = string | number | boolean | null;
interface Position {
  unpinned: boolean;
  key: string;
  id: number;
}

/**
 * The rings. `masters` are the 32 ASCII bytes of each key, not secrets: the
 * first is the published development key, the second exists only here.
 */
const RINGS = [
  { name: "dev", masters: null, active: null },
  {
    name: "rotated",
    masters: { k1: "dev-insecure-master-key-00000000", k2: "another-master-key-for-vectors-2" },
    active: "k2",
  },
] as const;

function useRing(name: string): void {
  const ring = RINGS.find((r) => r.name === name);
  if (!ring) throw new Error(`no ring ${name}`);
  if (ring.masters) {
    process.env.THETA_MASTER_KEYS = Object.entries(ring.masters)
      .map(([kid, key]) => `${kid}:${Buffer.from(key, "latin1").toString("base64")}`)
      .join(",");
    process.env.THETA_ACTIVE_KEY_ID = ring.active;
  } else {
    delete process.env.THETA_MASTER_KEYS;
    delete process.env.THETA_ACTIVE_KEY_ID;
  }
  resetConfig();
}

/** What `decodeCursor` answers: the position, or the code it refused with. */
function decode(raw: string, parts: Part[]): { position: Position } | { problem: string } {
  try {
    return { position: cursor.decodeCursor(raw, cursor.cursorFingerprint(...parts)) };
  } catch (error) {
    if (error instanceof Problem) return { problem: error.code };
    throw error;
  }
}

if (process.argv.includes("--decode")) {
  const input = JSON.parse(readFileSync(0, "utf8")) as {
    ring: string;
    cases: { parts: Part[]; cursor: string }[];
  };
  useRing(input.ring);
  const out = input.cases.map((c) => decode(c.cursor, c.parts));
  process.stdout.write(`${JSON.stringify(out)}\n`, () => process.exit(0));
} else {
  // The snapshot's public group and its second rule: the cursor the recording
  // holds (`s52-rules-first-page-of-two`) is the first vector.
  const RULES: Part[] = ["groupRules", 586247096632357];
  const PART_SETS: Part[][] = [
    RULES,
    ["groupRules", 586247096632358],
    ["groupRules", "586247096632357"],
    ["sessions"],
    [],
    [""],
    ["feed", "newest", null, true, false, 0, -1],
    ["søgning", "æøå ☃ 😀", "a\u0000b"],
  ];
  const POSITIONS: Position[] = [
    { unpinned: true, key: "2", id: 658072372831287 },
    { unpinned: false, key: "2026-12-07 16:24:20.893456+00", id: 1 },
    { unpinned: true, key: "", id: 9007199254740991 },
    // `packKey`'s separator and escape, a quote, a backslash, other controls.
    { unpinned: true, key: 'a\u001fb\u001ec"d\\e\n\t\u0007\u007f', id: 42 },
    { unpinned: false, key: "æøå ☃ 😀  ", id: 7 },
    { unpinned: true, key: "</script>&", id: 3 },
  ];

  /** A blob signed as `encodeCursor` signs, whatever is in it. */
  const signedBody = (body: string): string =>
    `${body}.${createHmac("sha256", purposeKey("cursor", activeKeyId())).update(body).digest("base64url").slice(0, 22)}`;
  const signed = (blob: string): string => signedBody(Buffer.from(blob, "utf8").toString("base64url"));

  const rings = RINGS.map((ring) => {
    useRing(ring.name);
    const fp = (parts: Part[]): string => cursor.cursorFingerprint(...parts);
    const mint = (parts: Part[], position: Position): string => cursor.encodeCursor(fp(parts), position);
    const good = mint(RULES, POSITIONS[0]!);
    const [body, mac] = good.split(".") as [string, string];
    const f = fp(RULES);

    const presented = [
      { why: "another group's cursor", parts: ["groupRules", 586247096632358], cursor: good },
      { why: "another collection's cursor", parts: ["sessions"], cursor: good },
      { why: "the group id as text is the same fingerprint, so this one is accepted", parts: ["groupRules", "586247096632357"], cursor: good },
      { why: "empty", parts: RULES, cursor: "" },
      { why: "no dot", parts: RULES, cursor: body },
      { why: "leading dot", parts: RULES, cursor: `.${mac}` },
      { why: "no signature", parts: RULES, cursor: `${body}.` },
      { why: "a short signature", parts: RULES, cursor: `${body}.${mac.slice(0, 21)}` },
      { why: "a long signature", parts: RULES, cursor: `${good}A` },
      { why: "the whole 43-character signature", parts: RULES, cursor: `${body}.${createHmac("sha256", purposeKey("cursor", activeKeyId())).update(body).digest("base64url")}` },
      { why: "a wrong signature", parts: RULES, cursor: `${body}.${mac.slice(0, 21)}${mac.endsWith("A") ? "B" : "A"}` },
      { why: "a second dot", parts: RULES, cursor: `${good}.x` },
      { why: "an edited body", parts: RULES, cursor: `${Buffer.from(`{"f":"${f}","u":true,"k":"1","i":658072372831287}`).toString("base64url")}.${mac}` },
      { why: "surrounding space", parts: RULES, cursor: ` ${good}` },
      { why: "signed with the token-hash key", parts: RULES, cursor: `${body}.${createHmac("sha256", purposeKey("token-hash", activeKeyId())).update(body).digest("base64url").slice(0, 22)}` },
    ].map((c) => ({ ...c, answer: decode(c.cursor, c.parts as Part[]) }));

    const blobs = [
      `{"f":"${f}","u":true,"k":"2","i":658072372831287}`,
      `{"i":658072372831287,"k":"2","u":true,"f":"${f}"}`,
      ` { "f" : "${f}", "u" : true, "k" : "2", "i" : 658072372831287, "x" : [1] } `,
      `{"f":"${f}","u":true,"k":"2","i":5.0}`,
      `{"f":"${f}","u":true,"k":"2","i":1e3}`,
      `{"f":"${f}","u":true,"k":"2","i":9007199254740991}`,
      `{"f":"${f}","u":true,"k":"2","i":9007199254740992}`,
      `{"f":"${f}","u":true,"k":"2","i":18446744073709551616}`,
      `{"f":"${f}","u":true,"k":"2","i":0}`,
      `{"f":"${f}","u":true,"k":"2","i":-1}`,
      `{"f":"${f}","u":true,"k":"2","i":1.5}`,
      `{"f":"${f}","u":true,"k":"2","i":"5"}`,
      `{"f":"${f}","u":true,"k":"2","i":null}`,
      `{"f":"${f}","u":true,"k":2,"i":5}`,
      `{"f":"${f}","u":1,"k":"2","i":5}`,
      `{"f":"${f}","u":"true","k":"2","i":5}`,
      `{"f":"${f}","k":"2","i":5}`,
      `{"f":"${f}","u":true,"i":5}`,
      `{"f":"${f}","u":true,"k":"2"}`,
      `{"u":true,"k":"2","i":5}`,
      `{"f":"${f}","u":true,"k":"2","i":5,"i":6}`,
      `{"f":"${f}x","u":true,"k":"2","i":5}`,
      `{"f":"","u":true,"k":"2","i":5}`,
      `[{"f":"${f}","u":true,"k":"2","i":5}]`,
      `null`,
      `"x"`,
      `{"f":"${f}","u":true,"k":"2","i":5`,
      ``,
    ].map((blob) => ({ blob, cursor: signed(blob), answer: decode(signed(blob), RULES) }));

    const pages = [
      { limit: 2, hasMore: true, parts: RULES, last: POSITIONS[0]! },
      { limit: 20, hasMore: false, parts: RULES, last: POSITIONS[0]! },
      { limit: 20, hasMore: false, parts: RULES, last: null },
      { limit: 100, hasMore: true, parts: ["sessions"], last: POSITIONS[1]! },
      { limit: 1, hasMore: true, parts: RULES, last: null },
    ].map((p) => ({
      ...p,
      // As the text it is sent as: the key order is part of the wire.
      page: JSON.stringify(
        cursor.pageInfo({ limit: p.limit, hasMore: p.hasMore, fingerprint: fp(p.parts), last: p.last }),
      ),
    }));

    return {
      name: ring.name,
      masters: ring.masters,
      active: ring.active,
      fingerprints: PART_SETS.map((parts) => ({ parts, fingerprint: fp(parts) })),
      cursors: PART_SETS.slice(0, 4).flatMap((parts) =>
        POSITIONS.map((position) => {
          const minted = mint(parts, position);
          return { parts, position, cursor: minted, decoded: decode(minted, parts) };
        }),
      ),
      presented,
      signed: blobs,
      pages,
    };
  });

  const limits = {
    default: cursor.DEFAULT_LIMIT,
    max: cursor.MAX_LIMIT,
    of: [undefined, 1, 2, 20, 100].map((limit) => ({ limit: limit ?? null, answer: cursor.limitOf({ limit }) })),
  };

  const json = `${JSON.stringify({ rings, limits }, null, 2)}\n`;
  if (process.argv.includes("--write")) {
    writeFileSync(resolve(here, "../../crates/theta-server/tests/vectors/cursor.json"), json);
    process.exit(0);
  }
  process.stdout.write(json, () => process.exit(0));
}
