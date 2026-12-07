/**
 * The ORIGINAL's DM cipher, as a filter: JSON on stdin, JSON on stdout.
 *
 * `rust/crates/theta-server/tests/dm_crypto.rs` runs this to prove the Rust
 * port (`theta-server/src/dm_crypto.rs`) against the TypeScript it was ported
 * from, in both directions, with nothing recomputed by hand:
 *
 *   open  the original unwraps `wrapped` under the local KEK and opens `value`
 *         under `aad`; Rust must have opened the same value to the same text.
 *   seal  the original mints a data key, wraps it and seals `text` for the
 *         row `ref` names, building the associated data with its OWN
 *         builders (`backend/src/modules/dms/sealed.ts`); Rust must unwrap
 *         that key and open that value as the same row.
 *
 * `open` takes the associated data as a string because a stored value needs
 * no more: it was sealed by the original under the original's own associated
 * data, and AES-GCM authenticates it, so Rust opening it at all proves Rust
 * built the same string. `seal` is how the kinds of field the snapshot does
 * not hold are compared.
 *
 * It imports `backend/src/crypto/dm/` as it is: no copy of the cipher lives
 * here. Run it from `backend/` so the imports resolve `node_modules`:
 *
 *   cd backend && node --experimental-strip-types ../rust/scripts/dm/original-cipher.mts < request.json
 *
 * Request:  { "kek": "<base64, 32 bytes>", "ops": [
 *               { "op": "open", "wrapped": "local:v1:…", "aad": "…", "value": "dm1.…" },
 *               { "op": "seal", "ref": { "kind": "message", "id": 1, "conversationId": 2, "field": "body_raw" }, "text": "…" } ] }
 *           (the kinds of `ref` are the `Ref` type below)
 * Response: one entry per op, in order:
 *               open -> { "text": "…" } or { "error": "<what would not open>" }
 *               seal -> { "wrapped": "local:v1:…", "value": "dm1.…" }
 *           A `storedResponse` is sealed by `sealStoredResponseWith`, which
 *           seals `JSON.stringify(text)`.
 *
 * The KEK is the caller's. The tests pass the published development KEK
 * (`DEV_DM_LOCAL_KEK`), which is what the replay snapshot was sealed under;
 * this script holds no key of its own and prints none.
 */
import { openField, sealField } from "../../../backend/src/crypto/dm/cipher.ts";
import { localProvider } from "../../../backend/src/crypto/dm/kek.ts";
import { parseLocalKek } from "../../../backend/src/crypto/dm/local-kek.ts";
import {
  aadOf,
  attachmentAltRef,
  excerptRef,
  importItemRef,
  messageRef,
  type MessageField,
  nameRef,
  sealStoredResponseWith,
  snapshotPictureRef,
  snapshotRef,
  transcriptRef,
} from "../../../backend/src/modules/dms/sealed.ts";

type Ref =
  | { kind: "message"; id: number; conversationId: number; field: MessageField }
  | { kind: "name"; conversationId: number }
  | { kind: "excerpt"; id: number; conversationId: number }
  | { kind: "snapshot"; id: number; n: number; conversationId: number }
  | { kind: "snapshotPicture"; id: number; n: number; k: number; conversationId: number }
  | { kind: "transcript"; id: number; conversationId: number }
  | { kind: "attachmentAlt"; messageId: number; uploadId: number; conversationId: number }
  | { kind: "importItem"; importId: number; idx: number; conversationId: number }
  | { kind: "storedResponse"; userId: number; key: string; conversationId: number };

type Op =
  | { op: "open"; wrapped: string; aad: string; value: string }
  | { op: "seal"; ref: Ref; text: string };

function seal(key: Buffer, ref: Ref, text: string): string {
  const c = ref.conversationId;
  switch (ref.kind) {
    case "message": return sealField(key, aadOf(messageRef(ref.id, c, ref.field)), text);
    case "name": return sealField(key, aadOf(nameRef(c)), text);
    case "excerpt": return sealField(key, aadOf(excerptRef(ref.id, c)), text);
    case "snapshot": return sealField(key, aadOf(snapshotRef(ref.id, ref.n, c)), text);
    case "snapshotPicture": return sealField(key, aadOf(snapshotPictureRef(ref.id, ref.n, ref.k, c)), text);
    case "transcript": return sealField(key, aadOf(transcriptRef(ref.id, c)), text);
    case "attachmentAlt": return sealField(key, aadOf(attachmentAltRef(ref.messageId, ref.uploadId, c)), text);
    case "importItem": return sealField(key, aadOf(importItemRef(ref.importId, ref.idx, c)), text);
    case "storedResponse": return sealStoredResponseWith(key, ref, text).enc;
  }
}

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
    out.push({ wrapped, value: seal(key, op.ref, op.text) });
  }
}
process.stdout.write(JSON.stringify(out));
