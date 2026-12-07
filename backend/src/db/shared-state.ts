import type postgres from "postgres";
import { afterCommit } from "./after-commit.ts";

/**
 * FORK-ONLY (jonasbove/theta, branch rust-port; upstream has no such file).
 *
 * STATE THIS PROCESS SHARES WITH THE RUST FRONT DOOR, THROUGH POSTGRES
 * (rust/docs/adr/0006-shared-state-lives-in-postgres.md, fork issue #9).
 *
 * While the backend is ported, a Rust process answers some routes and this
 * one the rest. Two things this process keeps in memory are then kept twice:
 * the request rate limiter's counters (each process would grant the whole
 * allowance) and the session cache (a session revoked here would still be
 * answered from the other's cache). With THETA_SHARED_STATE=postgres:
 *
 *   · the limiter counts in `shared_state.rate_limit_counters`, through
 *     `shared_state.rate_limit_hit` (drizzle/0183_shared_state.sql), which is
 *     `@fastify/rate-limit`'s own in-memory arithmetic on the database's
 *     clock. One round trip per counted request.
 *   · `forgetSessionsOf` is also announced on `theta_sessions_forgotten`
 *     once the write commits, and this process forgets what any process
 *     announces. The cache itself stays in memory.
 *
 * UNSET (the default, and upstream's behaviour exactly): nothing here opens
 * a connection or runs a statement, the limiter uses its in-memory store and
 * the cache hears only its own process.
 *
 * NOT WITH DATABASE_TRANSACTION_POOLING=1: LISTEN needs a session of its own,
 * which a transaction pooler does not give (it accepts the statement and
 * delivers nothing). The cache then stays empty (see `sessionCacheMayStore`),
 * which is slower and never stale.
 *
 * `./client.ts` IS IMPORTED ON FIRST USE, NOT AT THE TOP: it opens the pools
 * when it loads, and the two upstream files that import this one
 * (src/http/rate-limit.ts, src/auth/session-cache.ts) did not load it before.
 * With the variable unset it is never loaded from here.
 *
 * The Rust side of each piece is `rust/crates/theta-server/src/shared_state/`.
 */

/** The channel, and its payload: the user id in decimal. */
export const SESSIONS_FORGOTTEN_CHANNEL = "theta_sessions_forgotten";

export function sharedStateInPostgres(env: NodeJS.ProcessEnv = process.env): boolean {
  const value = (env.THETA_SHARED_STATE ?? "").trim();
  if (value === "" || value === "memory") return false;
  if (value === "postgres") return true;
  throw new Error(
    `THETA_SHARED_STATE=${JSON.stringify(value)}: expected "postgres" or "memory" (the default)`,
  );
}

// A value nobody recognises stops the process where it starts (both upstream
// files that import this module are loaded at boot), not inside a request.
sharedStateInPostgres();

async function client(): Promise<postgres.Sql> {
  return (await import("./client.ts")).appSql;
}

/** Postgres `integer`: the window is passed as one. */
const MAX_WINDOW_MS = 2_147_483_647;

/* The request rate limiter ------------------------------------------------- */

type StoreCallback = (err: Error | null, result?: { current: number; ttl: number }) => void;

/**
 * A store for `@fastify/rate-limit`, with the plugin's contract: `incr`
 * counts the request and answers the count and the milliseconds left.
 *
 * `child()` is what the plugin calls for a route with a limit of its own,
 * where LocalStore starts a separate set of counters. No route here has one
 * (the one hook in src/http/rate-limit.ts is global), and answering this same
 * store would quietly merge such a route's counters with the global ones, so
 * it refuses instead: whoever adds a per-route limit has to give its keys a
 * place first.
 */
class SharedRateLimitStore {
  incr(key: string, callback: StoreCallback, timeWindow: number): void {
    counter("rate_limit_hit", key, timeWindow, callback);
  }

  decr(key: string, callback: StoreCallback, timeWindow: number): void {
    counter("rate_limit_refund", key, timeWindow, callback);
  }

  child(): never {
    throw new Error(
      "THETA_SHARED_STATE=postgres: a per-route rate limit has no counters of its own in the shared store (src/db/shared-state.ts)",
    );
  }
}

function counter(
  fn: "rate_limit_hit" | "rate_limit_refund",
  key: string,
  windowMs: number,
  callback: StoreCallback,
): void {
  client()
    .then(
      (sql) => sql<{ hits: number; ttl_ms: number }[]>`
        select hits, ttl_ms
          from shared_state.${sql(fn)}(${key}::text, ${Math.min(windowMs, MAX_WINDOW_MS)}::integer)`,
    )
    .then(
      ([row]) => callback(null, { current: row?.hits ?? 0, ttl: row?.ttl_ms ?? 0 }),
      (err: unknown) => callback(err instanceof Error ? err : new Error(String(err))),
    );
}

/** Spread into `installRateLimit`'s options: nothing keeps the plugin's own store. */
export function sharedRateLimitOptions(): { store: typeof SharedRateLimitStore } | Record<string, never> {
  return sharedStateInPostgres() ? { store: SharedRateLimitStore } : {};
}

/* The session cache -------------------------------------------------------- */

/**
 * Tell every process to forget this account's cached sessions, once `tx`
 * commits. Called by `forgetSessionsOf`, beside its own in-process forget.
 *
 * SENT AFTER THE COMMIT, ON ANOTHER CONNECTION, like every after-commit hook:
 * `forgetSessionsOf` is synchronous and is handed `tx` as an opaque object, so
 * a statement inside the transaction is not on offer without changing
 * upstream's callers. Two consequences, both bounded by the cache's TTL as
 * the in-process forget's own gaps are: a process that dies between the
 * commit and the hook announces nothing; and a `tx` with no after-commit
 * hooks (see `forgetSessionsOf`) is announced right away, before it commits.
 */
export function announceSessionsForgotten(tx: object, userId: number): void {
  if (!sharedStateInPostgres()) return;
  const announce = async (): Promise<void> => {
    await (await client()).notify(SESSIONS_FORGOTTEN_CHANNEL, String(userId));
  };
  if (!afterCommit(tx, announce)) {
    announce().catch((err: unknown) => {
      // eslint-disable-next-line no-console
      console.error("[shared-state] announcing forgotten sessions failed", err);
    });
  }
}

type Forget = (userId: number | null) => void;

let listening: "no" | "starting" | "yes" = "no";
let listener: postgres.Sql | undefined;
let nextAttemptAt = 0;
/** After a failed or lost LISTEN; the cache stores nothing meanwhile. */
const RETRY_LISTEN_AFTER_MS = 1_000;

/**
 * May the session cache store an entry? Always, when the state is not shared.
 * Otherwise only while this process is LISTENing, because an entry stored
 * without that could outlive a revocation announced by the other process. The
 * first call starts the LISTEN (so a process that never caches never opens
 * one) and answers false until it is confirmed.
 *
 * `forget` is called with a user id for each announcement, and with null
 * ("everything") when the LISTEN is established and when its connection
 * closes: announcements made while it was away are lost, so nothing cached
 * before may be served after.
 *
 * A CONNECTION OF ITS OWN, not `sql.listen()`: that helper reconnects by
 * itself and swallows a failure to, so this module could not know it had gone
 * deaf. Here the close is seen, the cache is emptied and stops storing, and
 * the next call starts over.
 */
export function sessionCacheMayStore(forget: Forget): boolean {
  if (!sharedStateInPostgres()) return true;
  // A transaction pooler accepts LISTEN and delivers nothing.
  if (process.env.DATABASE_TRANSACTION_POOLING === "1") return false;
  if (listening === "no" && Date.now() >= nextAttemptAt) {
    listening = "starting";
    startListening(forget).catch((err: unknown) => {
      stopListening(forget);
      // eslint-disable-next-line no-console
      console.error("[shared-state] LISTEN failed; the session cache stays empty", err);
    });
  }
  return listening === "yes";
}

async function startListening(forget: Forget): Promise<void> {
  const { default: connect } = await import("postgres");
  const { databaseSsl } = await import("./tls.ts");
  const url = process.env.DATABASE_URL;
  if (!url) throw new Error("DATABASE_URL is not set");
  // `onnotify` and a null `max_lifetime` are what postgres.js's own
  // `sql.listen()` passes; its published types leave them out.
  const options = {
    max: 1,
    idle_timeout: null,
    max_lifetime: null,
    fetch_types: false,
    prepare: false,
    ssl: databaseSsl(),
    onnotice: () => {},
    onnotify(channel: string, payload: string) {
      if (channel !== SESSIONS_FORGOTTEN_CHANNEL) return;
      const userId = Number(payload);
      forget(Number.isSafeInteger(userId) && userId > 0 ? userId : null);
    },
    onclose() {
      if (listener === sql) stopListening(forget);
    },
  };
  const sql: postgres.Sql = connect(url, options as unknown as postgres.Options<Record<string, never>>);
  listener = sql;
  await sql.unsafe(`listen ${SESSIONS_FORGOTTEN_CHANNEL}`);
  if (listener !== sql) return; // closed while the LISTEN was on its way
  forget(null);
  listening = "yes";
}

function stopListening(forget: Forget): void {
  const sql = listener;
  listener = undefined;
  listening = "no";
  nextAttemptAt = Date.now() + RETRY_LISTEN_AFTER_MS;
  forget(null);
  // Its one connection is gone or useless; do not let it reconnect unheard.
  sql?.end({ timeout: 0 }).catch(() => {});
}
