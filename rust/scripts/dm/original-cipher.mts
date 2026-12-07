/**
 * The ORIGINAL's DM cipher, as a filter: JSON on stdin, JSON on stdout.
 *
 * `rust/crates/theta-server/tests/dm_crypto.rs` runs this to prove the Rust
 * port (`theta-server/src/dm_crypto.rs`) against the TypeScript it was ported
 * from, in both directions, with nothing recomputed by hand:
 *
 *   open  the original unwraps `wrapped` under the local KEK and opens `value`
 *         under `aad`; Rust must have opened the same value to the same text.
 *   seal  the original mints a data key, wraps it and seals `text` under
 *         `aad`; Rust must unwrap that key and open that value.
 *
 * It imports `backend/src/crypto/dm/` as it is: no copy of the cipher lives
 * here. Run it from `backend/` so the imports resolve `node_modules`:
 *
 *   cd backend && node --experimental-strip-types ../rust/scripts/dm/original-cipher.mts < request.json
 *
 * Request:  { "kek": "<base64, 32 bytes>", "ops": [
 *               { "op": "open", "wrapped": "local:v1:…", "aad": "…", "value": "dm1.…" },
 *               { "op": "seal", "aad": "…", "text": "…" } ] }
 * Response: one entry per op, in order:
 *               open -> { "text": "…" } or { "error": "<what would not open>" }
 *               seal -> { "wrapped": "local:v1:…", "value": "dm1.…" }
 *
 * The KEK is the caller's. The tests pass the published development KEK
 * (`DEV_DM_LOCAL_KEK`), which is what the replay snapshot was sealed under;
 * this script holds no key of its own and prints none.
 */
import { openField, sealField } from "../../../backend/src/crypto/dm/cipher.ts";
import { localProvider } from "../../../backend/src/crypto/dm/kek.ts";
import { parseLocalKek } from "../../../backend/src/crypto/dm/local-kek.ts";

type Op =
  | { op: "open"; wrapped: string; aad: string; value: string }
  | { op: "seal"; aad: string; text: string };

let input = "";
for await (const chunk of process.stdin) input += chunk;
const request = JSON.parse(input) as { kek: string; ops: Op[] };
const provider = localProvider(parseLocalKek(request.kek));

const out: unknown[] = [];
for (const op of request.ops) {
  if (op.op === "open") {
    const [key] = await provider.unwrap([op.wrapped]);
    if (!key) {
      out.push({ error: "the key does not unwrap" });
      continue;
    }
    try {
      out.push({ text: openField(key, op.aad, op.value) });
    } catch (err) {
      out.push({ error: err instanceof Error ? err.message : "error" });
    }
  } else {
    const { key, wrapped } = await provider.newDataKey();
    out.push({ wrapped, value: sealField(key, op.aad, op.text) });
  }
}
process.stdout.write(JSON.stringify(out));
