import { spawn, type ChildProcess } from "node:child_process";
import { appendFileSync, existsSync } from "node:fs";
import { request, type IncomingHttpHeaders, type IncomingMessage, type ServerResponse } from "node:http";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { FastifyInstance } from "fastify";
import { expect } from "vitest";

/**
 * FORK-ONLY (jonasbove/theta, the Rust port; ADR 0007 in rust/docs/adr/).
 * Loaded only through ./setup.ts, so only when THETA_SUITE_OVER_HTTP is set.
 *
 * `buildServerOverHttp()` is what a test file gets for `buildServer()` in the
 * over-HTTP run: a front door of its own, started with the environment the
 * test has at that moment, and an object that stands in for the Fastify
 * instance.
 *
 * WHAT THE STAND-IN HAS: `inject()`, `ready()` and `close()`. That is what a
 * test needs to ask the service something over HTTP. Every other member
 * (`listen`, `server`, `register`, `log`, `routeTable`, ...) throws and names
 * itself: a test that reaches into the instance cannot run against another
 * process, and it should say so instead of passing by accident.
 *
 * `inject()` IS LIGHT-MY-REQUEST'S OWN, the library Fastify's `inject()` is.
 * Only its last step differs: where Fastify hands the request to its router,
 * this sends it to the front door and writes the answer back. So the options
 * a test may pass (`query`, `cookies`, a JSON or form-data payload) and the
 * response it reads (`statusCode`, `json()`, `cookies`, `rawPayload`) are the
 * same code as in-process, not a second implementation of it.
 */

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
const FRONT_DOOR = join(repo, "rust/app/target/release/theta");

/** `METHOD target<TAB>test file` per request sent, when the gate script asks for it. */
const REQUEST_LOG = process.env.THETA_SUITE_REQUEST_LOG;
/** The front doors' stderr (which wired request fell back, and why). */
const FRONT_DOOR_LOG = process.env.THETA_SUITE_FRONT_DOOR_LOG;

// light-my-request is Fastify's dependency, not this package's: resolve it
// from where Fastify is, so it is the very copy `app.inject()` uses.
const requireFromFastify = createRequire(createRequire(import.meta.url).resolve("fastify"));
const lightMyRequest = requireFromFastify("light-my-request") as {
  inject(dispatch: (req: IncomingMessage, res: ServerResponse) => void, options?: unknown): unknown;
};

interface FrontDoor {
  /** Read from its stderr once it has bound (PORT=0); 0 until then. */
  port: number;
  readonly child: ChildProcess;
  exited: Promise<void>;
  /** The end of its stderr, for the message when it does not start. */
  stderr: string;
}

// One set and one exit handler for the whole vitest process: every test file
// gets a fresh copy of this module, and a handler per copy would pile up.
const shared = globalThis as { thetaSuiteFrontDoors?: Set<FrontDoor> };
const firstCopy = shared.thetaSuiteFrontDoors === undefined;
const running = (shared.thetaSuiteFrontDoors ??= new Set<FrontDoor>());

function send(
  port: number,
  method: string,
  target: string,
  headers: IncomingHttpHeaders,
  body: Buffer,
  timeoutMs?: number,
): Promise<{ status: number; message: string; headers: IncomingHttpHeaders; body: Buffer }> {
  return new Promise((resolve, reject) => {
    const req = request(
      // `agent: false`: one connection per request, closed after it. A kept
      // connection would hold the front door's shutdown open.
      { host: "127.0.0.1", port, method, path: target, headers, agent: false, setHost: false },
      (res) => {
        const chunks: Buffer[] = [];
        res.on("data", (chunk: Buffer) => chunks.push(chunk));
        res.on("error", reject);
        res.on("end", () =>
          resolve({
            status: res.statusCode ?? 0,
            message: res.statusMessage ?? "",
            headers: res.headers,
            body: Buffer.concat(chunks),
          }),
        );
      },
    );
    req.on("error", reject);
    if (timeoutMs) req.setTimeout(timeoutMs, () => req.destroy(new Error(`no answer in ${timeoutMs} ms`)));
    req.end(body);
  });
}

/**
 * NO PORT IS PROBED (#133). A port found free and let go can be taken before
 * the front door binds it, and the server that took it then answers
 * `GET /health` in its place: a whole file's requests went to another
 * process. So the front door is started on PORT=0, binds whatever the system
 * gives it, and says which on its stderr; nothing else is asked.
 */
const LISTENING = /front door: listening on 127\.0\.0\.1:(\d+)/;

async function startFrontDoor(): Promise<FrontDoor> {
  if (!existsSync(FRONT_DOOR)) {
    throw new Error(`build the front door first: (cd rust/app && cargo build --release); no ${FRONT_DOOR}`);
  }
  const child = spawn(FRONT_DOOR, [], {
    // The test's environment as it is NOW: a test that sets a variable and
    // then builds a second app gets a second front door that has it.
    env: { ...process.env, PORT: "0", HOST: "127.0.0.1", THETA_SUITE_OVER_HTTP: "1" },
    stdio: ["ignore", "ignore", "pipe"],
  });
  const door: FrontDoor = {
    port: 0,
    child,
    stderr: "",
    exited: new Promise((resolve) => child.once("exit", () => resolve())),
  };
  child.stderr!.on("data", (chunk: Buffer) => {
    door.stderr = (door.stderr + chunk.toString()).slice(-4000);
    door.port ||= Number(LISTENING.exec(door.stderr)?.[1] ?? 0);
    if (FRONT_DOOR_LOG) appendFileSync(FRONT_DOOR_LOG, chunk);
  });
  running.add(door);
  void door.exited.then(() => running.delete(door));

  // The front door binds its port before it starts the original and serves
  // once the original answers `GET /health`, so the first answer here means
  // both are up. The limit is under vitest's `hookTimeout` (60 s), so a front
  // door that does not start fails the `beforeAll` with its own stderr rather
  // than with a timeout.
  const deadline = Date.now() + 45_000;
  for (;;) {
    if (child.exitCode !== null || child.signalCode !== null) {
      // Its stderr is complete once the pipe has closed, which can be after `exit`.
      // (A second at most: a process it started may still hold the pipe.)
      if (!child.stderr!.closed) {
        await Promise.race([
          new Promise((resolve) => child.stderr!.once("close", resolve)),
          new Promise((resolve) => setTimeout(resolve, 1_000)),
        ]);
      }
      throw new Error(`the front door exited before it listened (${child.exitCode ?? child.signalCode}):\n${door.stderr}`);
    }
    // A request can wait in the backlog while the original boots: each
    // attempt has its own limit, and the deadline is kept.
    const up =
      door.port > 0 &&
      (await send(door.port, "GET", "/health", { host: "localhost:80" }, Buffer.alloc(0), 2_000).then(
        (res) => res.status === 200,
        () => false,
      ));
    if (up) return door;
    if (Date.now() > deadline) {
      await stopFrontDoor(door);
      throw new Error(`the front door did not answer GET /health in 45 s:\n${door.stderr}`);
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

async function stopFrontDoor(door: FrontDoor): Promise<void> {
  if (door.child.exitCode === null && door.child.signalCode === null) {
    // SIGTERM, and wait: the front door then stops the original, which is in
    // a process group of its own and would outlive a SIGKILL of its parent.
    door.child.kill("SIGTERM");
    const overdue = setTimeout(() => {
      console.error(`over HTTP: front door ${door.child.pid} ignored SIGTERM for 30 s; killing it`);
      door.child.kill("SIGKILL");
    }, 30_000);
    await door.exited;
    clearTimeout(overdue);
  }
  await door.exited;
}

// A vitest process that is killed runs no `afterAll`. A front door told to
// stop takes its original with it, so nothing is left behind.
if (firstCopy) {
  process.on("exit", () => {
    for (const door of running) door.child.kill("SIGTERM");
  });
}

/** Stop every front door this test file started and has not closed. */
export async function stopFrontDoors(): Promise<void> {
  await Promise.all([...running].map(stopFrontDoor));
}

/** Not sent on: they describe the connection to the front door, not the answer. */
const CONNECTION_HEADERS = new Set(["connection", "keep-alive", "transfer-encoding"]);

function dispatchTo(door: FrontDoor) {
  return (req: IncomingMessage, res: ServerResponse): void => {
    const chunks: Buffer[] = [];
    req.on("data", (chunk: Buffer | string) => chunks.push(Buffer.from(chunk)));
    req.on("error", (error) => res.destroy(error));
    req.on("end", () => {
      const body = Buffer.concat(chunks);
      const method = req.method ?? "GET";
      const target = req.url ?? "/";
      if (req.socket.remoteAddress !== "127.0.0.1") {
        // `inject({ remoteAddress })` fakes the peer; a real socket has the
        // peer it has.
        res.destroy(new Error("over HTTP: inject({ remoteAddress }) cannot be honoured, the request comes from 127.0.0.1"));
        return;
      }
      const headers: IncomingHttpHeaders = { ...req.headers };
      // The body is sent whole, so its length is known even when
      // light-my-request streamed it (form data).
      delete headers["transfer-encoding"];
      if (body.length > 0) headers["content-length"] = String(body.length);
      if (REQUEST_LOG) appendFileSync(REQUEST_LOG, `${method} ${target}\t${expect.getState().testPath ?? ""}\n`);
      send(door.port, method, target, headers, body).then(
        (answer) => {
          for (const [name, value] of Object.entries(answer.headers)) {
            if (value !== undefined && !CONNECTION_HEADERS.has(name)) res.setHeader(name, value);
          }
          res.writeHead(answer.status, answer.message);
          res.end(answer.body);
        },
        (error: Error) => res.destroy(new Error(`over HTTP: ${method} ${target} got no answer from the front door: ${error.message}`)),
      );
    });
  };
}

export async function buildServerOverHttp(opts: { logStream?: NodeJS.WritableStream } = {}): Promise<FastifyInstance> {
  if (opts.logStream) {
    throw new Error("over HTTP: buildServer({ logStream }) reads the server's log in-process; it cannot run against the front door");
  }
  /**
   * A FRONT DOOR THAT DID NOT START FAILS ITS FILE, NOT THE REST (#133). Thrown
   * from here, it left the file's `app` undefined, so the file's own
   * `afterAll(() => app.close())` threw, and vitest runs no hook after one
   * that throws: test/setup-file.ts's pool cleanup was skipped, and every file
   * after it in the shard failed on the pools left open. So the file gets a
   * stand-in instead, on which every call fails with the reason.
   */
  let door: FrontDoor | undefined;
  let failed: Error | undefined;
  try {
    door = await startFrontDoor();
  } catch (error) {
    failed = error as Error;
  }
  const dispatch = door && dispatchTo(door);
  const members: Record<string | symbol, unknown> = door
    ? {
        inject: (options?: unknown) => lightMyRequest.inject(dispatch!, options),
        ready: async () => standIn,
        close: () => stopFrontDoor(door),
      }
    : {
        inject: () => Promise.reject(failed),
        ready: () => Promise.reject(failed),
        close: async () => {},
      };
  const standIn = new Proxy(members, {
    get(target, member) {
      if (member in target) return target[member];
      // `await buildServer()` asks for `then`; other symbols are inspection.
      if (member === "then" || typeof member === "symbol") return undefined;
      throw new Error(`over HTTP: app.${member} reaches into the Fastify instance; only inject(), ready() and close() exist against the front door`);
    },
  }) as unknown as FastifyInstance;
  return standIn;
}
