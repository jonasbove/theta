/**
 * The ORIGINAL's media route, asked in process: does it serve the bytes
 * behind a media URL somebody else minted? `rust/crates/theta-server/tests/
 * documents.rs` hands it the URLs Rust put on document rows, and this is the
 * proof that a URL signed by Rust is a URL the original honours (#8). The
 * route itself (`GET /api/v1/media/{id}/{variant}?exp=&sig=`,
 * `backend/src/routes/v1/media.ts`) stays the original's.
 *
 * Nothing here restates the original: the server is `buildServer()` from
 * `backend/src/server.ts`, the request is its own `inject()`, the expiry is
 * `signatureExpiry` from `backend/src/modules/media/sign-url.ts`. The one
 * thing this file does itself is put bytes where the local upload store
 * looks for them (`keyForUrl`), because the snapshot's uploads are rows
 * without files: without bytes a good signature and a bad one would both be
 * a 404, and the answer would prove nothing.
 *
 * Run it from `backend/` so the imports resolve `node_modules`:
 *
 *   cd backend && node --experimental-strip-types ../rust/scripts/media/original-media-route.mts < request.json
 *
 * stdin:  {"databaseUrl": "postgres://theta_app:…/<a clone of the snapshot>",
 *          "uploadsRoot": "<an empty directory>",
 *          "files": ["/uploads/replay/x.pdf", …],      // uploads.url of the rows to give bytes
 *          "nowMs": [<before>, <after>],                // when Rust minted the URLs
 *          "urls": ["/api/v1/media/<id>/full?exp=…&sig=…", …]}
 * stdout: {"expiry": [signatureExpiry(before), signatureExpiry(after)],
 *          "window": MEDIA_SIGNED_WINDOW_SECONDS,
 *          "answers": [{"url": …, "status": 200, "bytes": 1000, "cacheControl": "…"}, …]}
 *
 * The key ring is the published development key (`NODE_ENV=development`),
 * which is the one the Rust test signs with.
 */
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

interface Request {
  databaseUrl: string;
  uploadsRoot: string;
  files: string[];
  nowMs: [number, number];
  urls: string[];
}

const input = JSON.parse(await new Response(process.stdin as unknown as ReadableStream).text()) as Request;

// The environment the recording's original runs with (rust/scripts/replay/original.sh),
// before anything reads the config.
process.env.DATABASE_URL = input.databaseUrl;
process.env.NODE_ENV = "development";
process.env.HOST = "127.0.0.1";
process.env.LOG_LEVEL = "warn";
process.env.THETA_JOBS = "off";
process.env.RATE_LIMIT_ENABLED = "0";
process.env.UPLOADS_DRIVER = "local";
process.env.UPLOADS_LOCAL_ROOT = input.uploadsRoot;
delete process.env.UPLOADS_PUBLIC_BASE_URL;

const here = dirname(fileURLToPath(import.meta.url));
const backend = resolve(here, "../../../backend");
const src = async (path: string) => import(pathToFileURL(resolve(backend, "src", path)).href);

const { config } = await src("config.ts");
const { keyForUrl } = await src("modules/uploads/store.ts");
const { signatureExpiry } = await src("modules/media/sign-url.ts");
const { buildServer } = await src("server.ts");

// Bytes for each upload: a recognisable pattern of the row's own length is
// not needed, only that the route finds something to send.
for (const url of input.files) {
  const key = keyForUrl(url);
  if (!key) throw new Error(`not a local upload url: ${url}`);
  const path = resolve(input.uploadsRoot, key);
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, Buffer.from(`bytes of ${url}\n`));
}

const app = await buildServer();
await app.ready();
const answers = [];
for (const url of input.urls) {
  const res = await app.inject({ method: "GET", url });
  answers.push({
    url,
    status: res.statusCode,
    bytes: res.rawPayload.length,
    cacheControl: res.headers["cache-control"] ?? null,
  });
}
await app.close();

process.stdout.write(
  `${JSON.stringify({
    expiry: input.nowMs.map((ms) => signatureExpiry(ms)),
    window: config().MEDIA_SIGNED_WINDOW_SECONDS,
    answers,
  })}\n`,
);
// The database pool and anything else the server opened.
process.exit(0);
