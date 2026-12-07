/**
 * Prints the SQL that turns a freshly seeded database into the replay
 * snapshot: one pre-made session per persona, and document folders in a
 * public, a private, a secret and a members-only group.
 *
 * WHY SESSIONS ARE INSERTED AND NOT MINTED OVER `POST /sessions`: a recorded
 * request carries a fixed `Cookie`/`Authorization` header, and the recorder
 * cannot carry a token from one response into a later request's headers. So
 * the tokens must be known before the server starts. They are derived from
 * the persona's name, hashed by the backend's own `hashToken` under the
 * published dev key ring, and only ever valid against a local snapshot.
 *
 * Run by make-snapshot.sh from backend/ (so `config()` sees the dev defaults).
 */
import { createHash } from "node:crypto";


/** `k1.<32 bytes>` like `mintToken()`, but reproducible. */
export function replayToken(persona: string): string {
  const secret = createHash("sha256").update(`theta-replay-session:${persona}`).digest("base64url");
  return `k1.${secret}`;
}

const q = (s: string) => `'${s.replaceAll("'", "''")}'`;

// persona -> [email, expires_at, revoked_at]
const sessions: [string, string, string, string | null][] = [
  ["mette", "mette@theta.test", "2099-01-01T00:00:00Z", null],
  ["ole", "ole@theta.test", "2099-01-01T00:00:00Z", null],
  ["anne", "anne@theta.test", "2099-01-01T00:00:00Z", null],
  ["karin", "karin@theta.test", "2099-01-01T00:00:00Z", null],
  // The two that must NOT authenticate.
  ["jens-revoked", "jens@theta.test", "2099-01-01T00:00:00Z", "2026-12-01T00:00:00Z"],
  ["soeren-expired", "soeren@theta.test", "2026-12-01T00:00:00Z", null],
];

if (process.argv.includes("--tokens")) {
  // For gen-inputs.mjs: persona -> raw token, as JSON. Needs no database.
  console.log(JSON.stringify(Object.fromEntries(sessions.map(([p]) => [p, replayToken(p)]))));
  process.exit(0);
}

// Imported late: it reads the backend config, which needs DATABASE_URL.
const { hashToken } = await import("../../../backend/src/auth/tokens.ts");
const out: string[] = ["BEGIN;"];
for (const [persona, email, expires, revoked] of sessions) {
  out.push(
    `INSERT INTO sessions (user_id, token_hash, expires_at, revoked_at, user_agent, ip_address, last_seen_at)
     SELECT id, ${q(hashToken(replayToken(persona)))}, ${q(expires)}, ${revoked ? q(revoked) : "NULL"}, 'replay / ${persona}', NULL, NULL
       FROM users WHERE email = ${q(email)};`,
  );
}

// Folders by group NAME (seed ids are random per seeding; names are fixed).
const folders: [string, string[]][] = [
  ["Haveklubben Østerbro", ["Referater", "billeder", "Åbent hus"]], // public
  ["Digitale frivillige", ["Vagtplaner", "Kontrakter"]], // private
  ["Planlægning af sommerfesten", ["Budget"]], // secret
  ["Bestyrelsen", ["Fortroligt"]], // private, members-only child of Haveklubben
];
for (const [group, names] of folders) {
  for (const name of names) {
    out.push(
      `INSERT INTO document_folders (group_id, name, created_by_id)
       SELECT g.id, ${q(name)}, NULL FROM groups g WHERE g.name = ${q(group)};`,
    );
  }
}
// Two files in one public and one private folder, so `documentCount` is not
// zero everywhere. The upload rows are metadata only; no bytes are served.
for (const [group, folder, n] of [
  ["Haveklubben Østerbro", "Referater", 2],
  ["Digitale frivillige", "Vagtplaner", 1],
] as const) {
  for (let i = 1; i <= n; i++) {
    const file = `replay-${folder.toLowerCase()}-${i}.pdf`;
    out.push(
      `WITH up AS (
         INSERT INTO uploads (sha1, original_filename, url, filesize)
         VALUES (${q(createHash("sha1").update(file).digest("hex"))}, ${q(file)}, ${q(`/uploads/replay/${file}`)}, ${1000 * i})
         RETURNING id)
       INSERT INTO documents (group_id, upload_id, title, folder, folder_id)
       SELECT f.group_id, up.id, ${q(file)}, f.name, f.id
         FROM up, document_folders f JOIN groups g ON g.id = f.group_id
        WHERE g.name = ${q(group)} AND f.name = ${q(folder)};`,
    );
  }
}
out.push("COMMIT;");
console.log(out.join("\n"));
