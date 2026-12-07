import type { FastifyInstance } from "fastify";
import postgres from "postgres";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { clearSessionCache } from "../src/auth/session-cache.ts";
import { hashToken, mintToken } from "../src/auth/tokens.ts";
import { resetConfig } from "../src/config.ts";
import { SESSIONS_FORGOTTEN_CHANNEL, sharedStateInPostgres } from "../src/db/shared-state.ts";
import { buildServer } from "../src/server.ts";
import { CLIENT_HEADER } from "./auth-helpers.ts";
import { admin, closeFactories, createUser } from "./factories.ts";

/**
 * FORK-ONLY (jonasbove/theta, branch rust-port; ADR 0006, fork issue #9).
 *
 * With THETA_SHARED_STATE=postgres this process shares its request-limiter
 * counters and its session-cache invalidation with the Rust front door
 * (src/db/shared-state.ts, drizzle/0183_shared_state.sql). "The other
 * process" is played here by plain SQL on another connection, which is all
 * the Rust side does: `shared_state.rate_limit_hit(...)`, and a NOTIFY on
 * `theta_sessions_forgotten`. The Rust half of the same tests is
 * rust/crates/theta-server/tests/shared_state.rs.
 */

const MAX = 4;

/** A second connection as the UNPRIVILEGED role: what the Rust side has. */
const other = postgres(process.env.DATABASE_URL!, { max: 1, prepare: false, onnotice: () => {} });

let app: FastifyInstance | undefined;

async function start(shared: boolean, cacheTtlMs = 0, max = MAX): Promise<FastifyInstance> {
  if (shared) process.env.THETA_SHARED_STATE = "postgres";
  else delete process.env.THETA_SHARED_STATE;
  process.env.RATE_LIMIT_ENABLED = "1";
  process.env.RATE_LIMIT_MAX = String(max);
  process.env.RATE_LIMIT_WINDOW_MS = "60000";
  process.env.THETA_SESSION_CACHE_TTL_MS = String(cacheTtlMs);
  resetConfig();
  clearSessionCache();
  app = await buildServer();
  await app.ready();
  return app;
}

afterEach(async () => {
  await app?.close();
  app = undefined;
});

beforeAll(async () => {
  await admin`TRUNCATE shared_state.rate_limit_counters`;
});

afterAll(async () => {
  delete process.env.THETA_SHARED_STATE;
  delete process.env.RATE_LIMIT_ENABLED;
  delete process.env.RATE_LIMIT_MAX;
  delete process.env.RATE_LIMIT_WINDOW_MS;
  process.env.THETA_SESSION_CACHE_TTL_MS = "0";
  resetConfig();
  clearSessionCache();
  await other.end();
  await closeFactories();
});

async function session(userId: number): Promise<string> {
  const token = mintToken();
  await admin`
    INSERT INTO sessions (user_id, token_hash, expires_at, last_seen_at)
    VALUES (${userId}, ${hashToken(token)}, now() + interval '1 day', now())`;
  await admin`UPDATE users SET last_seen_at = now() WHERE id = ${userId}`;
  return token;
}

/** What a client can see of one answer, without the request id. */
async function seen(server: FastifyInstance, token: string): Promise<unknown> {
  const res = await server.inject({ method: "GET", url: "/api/v1/sessions", headers: { cookie: `_t=${token}` } });
  const body = res.json() as { error?: unknown };
  return {
    status: res.statusCode,
    limit: res.headers["x-ratelimit-limit"],
    remaining: res.headers["x-ratelimit-remaining"],
    reset: res.headers["x-ratelimit-reset"],
    retryAfter: res.headers["retry-after"],
    error: body.error,
  };
}

const status = async (server: FastifyInstance, token: string): Promise<number> =>
  (await server.inject({ method: "GET", url: "/api/v1/sessions", headers: { cookie: `_t=${token}` } })).statusCode;

async function eventually(what: string, check: () => Promise<boolean>): Promise<void> {
  const deadline = Date.now() + 5_000;
  while (Date.now() < deadline) {
    if (await check()) return;
    await new Promise((resolve) => setTimeout(resolve, 25));
  }
  throw new Error(`timed out waiting for: ${what}`);
}

describe("THETA_SHARED_STATE", () => {
  it("is off unless it says postgres, and refuses a value it does not know", () => {
    expect(sharedStateInPostgres({})).toBe(false);
    expect(sharedStateInPostgres({ THETA_SHARED_STATE: "" })).toBe(false);
    expect(sharedStateInPostgres({ THETA_SHARED_STATE: "memory" })).toBe(false);
    expect(sharedStateInPostgres({ THETA_SHARED_STATE: "postgres" })).toBe(true);
    expect(() => sharedStateInPostgres({ THETA_SHARED_STATE: "redis" })).toThrow(/THETA_SHARED_STATE/);
  });
});

describe("the request rate limiter on shared counters", () => {
  it("answers exactly what the in-memory limiter answers, header for header", async () => {
    const run = async (shared: boolean): Promise<unknown[]> => {
      const server = await start(shared);
      const token = await session((await createUser()).id);
      const answers: unknown[] = [];
      for (let i = 0; i < MAX + 2; i += 1) answers.push(await seen(server, token));
      await server.close();
      app = undefined;
      return answers;
    };
    const inMemory = await run(false);
    const inPostgres = await run(true);

    // Everything but the clock: the seconds left of the window are read at
    // two different moments, and a slow machine can put a second between them.
    const withoutTheClock = (answers: unknown[]): unknown =>
      JSON.parse(
        JSON.stringify(answers)
          .replace(/"(reset|retryAfter)":"?\d+"?/g, '"$1":"s"')
          .replace(/igen om \d+ sekunder/g, "igen om s sekunder"),
      );
    expect(withoutTheClock(inPostgres)).toEqual(withoutTheClock(inMemory));
    // The first request of a window is told the whole window, by both.
    const first = { status: 200, limit: String(MAX), remaining: String(MAX - 1), reset: "60" };
    expect(inMemory[0]).toMatchObject(first);
    expect(inPostgres[0]).toMatchObject(first);
    for (const answers of [inMemory, inPostgres]) {
      const refused = answers[MAX] as { retryAfter: string; reset: string; error: { retryAfter: number; message: string } };
      expect(refused).toMatchObject({ status: 429, remaining: "0", error: { code: "rateLimited" } });
      // One number, said four times.
      const seconds = Number(refused.retryAfter);
      expect(seconds).toBeGreaterThan(50);
      expect(seconds).toBeLessThanOrEqual(60);
      expect(refused.reset).toBe(String(seconds));
      expect(refused.error.retryAfter).toBe(seconds);
      expect(refused.error.message).toBe(`For mange forespørgsler. Prøv igen om ${seconds} sekunder.`);
    }
  });

  it("leaves the table empty when the variable is unset", async () => {
    await admin`TRUNCATE shared_state.rate_limit_counters`;
    const server = await start(false);
    const token = await session((await createUser()).id);
    expect(await status(server, token)).toBe(200);
    const [row] = await admin<{ n: number }[]>`SELECT count(*)::int AS n FROM shared_state.rate_limit_counters`;
    expect(row!.n).toBe(0);
  });

  it("spends one allowance with another process: its hits count here, and ours there", async () => {
    const server = await start(true);
    const user = await createUser();
    const token = await session(user.id);
    const key = `u:${user.id}`;

    // The other process answers two requests of this member's.
    await other`select * from shared_state.rate_limit_hit(${key}::text, 60000)`;
    await other`select * from shared_state.rate_limit_hit(${key}::text, 60000)`;

    expect(await seen(server, token)).toMatchObject({ status: 200, remaining: String(MAX - 3) });
    expect(await seen(server, token)).toMatchObject({ status: 200, remaining: "0" });
    expect(await seen(server, token)).toMatchObject({ status: 429 });

    // And it sees what was spent here: its next hit is the seventh.
    const [next] = await other<{ hits: number }[]>`
      select hits from shared_state.rate_limit_hit(${key}::text, 60000)`;
    expect(next!.hits).toBe(6);
  });

  it("has no counters for a per-route limit, and says so instead of merging them", async () => {
    const server = await start(true);
    expect(() =>
      (server as unknown as { createRateLimit(o: object): unknown }).createRateLimit({ max: 1 }),
    ).toThrow(/per-route rate limit/);
  });

  it("a refund gives one request back, and never below zero", async () => {
    const key = `u:refund-${Date.now()}`;
    await other`select * from shared_state.rate_limit_hit(${key}::text, 60000)`;
    const [back] = await other<{ hits: number; ttl_ms: number }[]>`
      select * from shared_state.rate_limit_refund(${key}::text, 60000)`;
    expect(back!.hits).toBe(0);
    expect(back!.ttl_ms).toBeGreaterThan(59_000);
    const [again] = await other<{ hits: number }[]>`
      select * from shared_state.rate_limit_refund(${key}::text, 60000)`;
    expect(again!.hits).toBe(0);
    const [unknown] = await other<{ hits: number; ttl_ms: number }[]>`
      select * from shared_state.rate_limit_refund(${"u:nobody"}::text, 60000)`;
    expect(unknown).toEqual({ hits: 0, ttl_ms: 0 });
  });

  it("starts a new window once the old one is over, and sweeps the keys whose window is over", async () => {
    await admin`TRUNCATE shared_state.rate_limit_counters`;
    await other`select * from shared_state.rate_limit_hit('u:old-1', 20)`;
    await other`select * from shared_state.rate_limit_hit('u:old-1', 20)`;
    await other`select * from shared_state.rate_limit_hit('u:old-2', 20)`;
    await new Promise((resolve) => setTimeout(resolve, 40));

    const [fresh] = await other<{ hits: number; ttl_ms: number }[]>`
      select * from shared_state.rate_limit_hit('u:old-1', 20)`;
    expect(fresh).toEqual({ hits: 1, ttl_ms: 20 });
    const keys = await admin<{ key: string }[]>`SELECT key FROM shared_state.rate_limit_counters ORDER BY key`;
    expect(keys.map((k) => k.key)).toEqual(["u:old-1"]);
  });

  it("the app role can spend a request and nothing else: no reading, no resetting", async () => {
    await expect(other`SELECT * FROM shared_state.rate_limit_counters`).rejects.toThrow(/permission denied/);
    await expect(other`DELETE FROM shared_state.rate_limit_counters`).rejects.toThrow(/permission denied/);
    await expect(other`TRUNCATE shared_state.rate_limit_counters`).rejects.toThrow(/permission denied/);
  });
});

describe("the session cache with shared invalidation", () => {
  /** Stored and served from the cache: a silent revocation is not noticed. */
  async function caching(server: FastifyInstance, userId: number): Promise<boolean> {
    const probe = await session(userId);
    await status(server, probe);
    await admin`UPDATE sessions SET revoked_at = now() WHERE token_hash = ${hashToken(probe)}`;
    return (await status(server, probe)) === 200;
  }

  it("forgets an account another process announces, without waiting for the TTL", async () => {
    const server = await start(true, 5_000, 10_000);
    const user = await createUser();
    const token = await session(user.id);

    // Nothing is stored until the LISTEN is confirmed; then a revocation this
    // process was not told about is still answered from the cache.
    await eventually("the cache to start storing", () => caching(server, user.id));
    expect(await status(server, token)).toBe(200);
    await admin`UPDATE sessions SET revoked_at = now() WHERE token_hash = ${hashToken(token)}`;
    expect(await status(server, token), "cached: this process has not heard").toBe(200);

    // The other process revoked it, and says so.
    await other`select pg_notify(${SESSIONS_FORGOTTEN_CHANNEL}, ${String(user.id)})`;
    await eventually("the announcement to arrive", async () => (await status(server, token)) === 401);
  });

  it("empties the cache and stops storing when the listening connection is lost, then starts over", async () => {
    const server = await start(true, 5_000, 10_000);
    const user = await createUser();
    const token = await session(user.id);
    await eventually("the cache to start storing", () => caching(server, user.id));
    expect(await status(server, token)).toBe(200);
    await admin`UPDATE sessions SET revoked_at = now() WHERE token_hash = ${hashToken(token)}`;
    expect(await status(server, token), "cached").toBe(200);

    // An announcement made from now on would not be heard.
    await admin`
      SELECT pg_terminate_backend(pid) FROM pg_stat_activity
       WHERE datname = current_database() AND query ILIKE 'listen %' AND pid <> pg_backend_pid()`;
    await eventually("the lost connection to empty the cache", async () => (await status(server, token)) === 401);
    await eventually("the cache to store again", () => caching(server, user.id));
  });

  it("stores nothing behind a transaction pooler, which delivers no announcements", async () => {
    process.env.DATABASE_TRANSACTION_POOLING = "1";
    try {
      const server = await start(true, 5_000, 10_000);
      const user = await createUser();
      for (let i = 0; i < 3; i += 1) expect(await caching(server, user.id)).toBe(false);
    } finally {
      delete process.env.DATABASE_TRANSACTION_POOLING;
    }
  });

  it("announces what is forgotten here, after the write commits", async () => {
    const server = await start(true, 5_000, 10_000);
    const user = await createUser();
    const token = await session(user.id);
    const heard: string[] = [];
    const listener = postgres(process.env.DATABASE_URL!, { max: 1, prepare: false, onnotice: () => {} });
    try {
      await listener.listen(SESSIONS_FORGOTTEN_CHANNEL, (payload) => heard.push(payload));
      const out = await server.inject({
        method: "DELETE",
        url: "/api/v1/sessions/current",
        headers: { cookie: `_t=${token}`, ...CLIENT_HEADER },
      });
      expect(out.statusCode).toBe(204);
      await eventually("the announcement", async () => heard.includes(String(user.id)));
    } finally {
      await listener.end();
    }
  });

  it("announces nothing when the variable is unset", async () => {
    const server = await start(false, 5_000, 10_000);
    const user = await createUser();
    const token = await session(user.id);
    const heard: string[] = [];
    const listener = postgres(process.env.DATABASE_URL!, { max: 1, prepare: false, onnotice: () => {} });
    try {
      await listener.listen(SESSIONS_FORGOTTEN_CHANNEL, (payload) => heard.push(payload));
      const out = await server.inject({
        method: "DELETE",
        url: "/api/v1/sessions/current",
        headers: { cookie: `_t=${token}`, ...CLIENT_HEADER },
      });
      expect(out.statusCode).toBe(204);
      await new Promise((resolve) => setTimeout(resolve, 300));
      expect(heard).toEqual([]);
    } finally {
      await listener.end();
    }
  });
});
