-- FORK-ONLY (jonasbove/theta, branch rust-port; not an upstream migration).
-- STATE TWO PROCESSES SHARE WHILE THE BACKEND IS PORTED TO RUST
-- (rust/docs/adr/0006-shared-state-lives-in-postgres.md, fork issue #9).
--
-- During the port a Rust front door answers some routes and Fastify the rest,
-- and both serve the same person in the same minute. What Fastify keeps in its
-- own memory is then kept twice: each process would grant the full request
-- allowance, and a session revoked through one would still be answered from
-- the other's session cache. This migration is the shared half of the fix.
-- Fastify uses it only when THETA_SHARED_STATE=postgres (src/db/shared-state.ts);
-- unset, nothing here is ever called and the tables stay empty.
--
-- 1. THE REQUEST RATE LIMITER'S COUNTERS (src/http/rate-limit.ts). One row per
--    key (`u:<id>`, `ip:<address>`, either with `|media`), a fixed window that
--    starts at the key's first request. `rate_limit_hit` is the whole
--    arithmetic, so the two processes cannot disagree about it (the allowance
--    and the window are each process's own settings and must be the same): it is
--    `@fastify/rate-limit`'s LocalStore.incr, statement for statement (a new
--    or expired key answers 1 and the full window; a live one answers its
--    count and what is left of the window), on THIS server's clock instead of
--    each process's own. `rate_limit_refund` is LocalStore.decr: the Rust side
--    gives a request back when it has counted it and then leaves the answer to
--    Fastify, which counts it again.
--
--    WHAT IS NOT CARRIED OVER: LocalStore holds at most 5,000 keys and drops
--    the least recently used. Here a key lives until its window is over.
--
--    CLEANUP: a hit that starts a window also deletes up to 100 rows whose
--    window is over. No job and no timer: the table is swept by the traffic
--    that fills it, and what a sweep leaves is at most the keys of one window.
--
--    UNLOGGED: the counters are worth one window. After a crash the table is
--    empty, which is what a restarted process's memory was.
--
-- 2. SESSION-CACHE INVALIDATION needs no table: the `sessions` table is the
--    shared state already, and each process keeps its own short-lived cache of
--    it (src/auth/session-cache.ts). What was missing is the other process
--    hearing "forget this account". That is a NOTIFY on the channel
--    `theta_sessions_forgotten` with the user id as its payload, sent after
--    the write commits; every process LISTENs and forgets.
--
-- A schema of its own, not `public`: nothing here is a row a viewer may or may
-- not see, so it has no place in the RLS model, the Drizzle schema or the
-- seed. `theta_app` may call the two functions and nothing else: it can spend
-- a request and give one back, and it cannot read, empty or rewrite the table.
--
-- Additive and rerunnable (IF NOT EXISTS, OR REPLACE): on a merge from
-- upstream this file is renumbered after upstream's newest migration.

CREATE SCHEMA IF NOT EXISTS shared_state;--> statement-breakpoint

CREATE UNLOGGED TABLE IF NOT EXISTS shared_state.rate_limit_counters (
  key text PRIMARY KEY,
  hits integer NOT NULL,
  window_started_at timestamp with time zone NOT NULL,
  expires_at timestamp with time zone NOT NULL
);--> statement-breakpoint

CREATE INDEX IF NOT EXISTS rate_limit_counters_expires_at_idx
  ON shared_state.rate_limit_counters (expires_at);--> statement-breakpoint

-- Count one request against `p_key` in a window of `p_window_ms`.
-- Answers the count including this request, and the milliseconds left.
CREATE OR REPLACE FUNCTION shared_state.rate_limit_hit(p_key text, p_window_ms integer)
RETURNS TABLE (hits integer, ttl_ms integer)
LANGUAGE plpgsql VOLATILE SECURITY DEFINER
SET search_path = shared_state, pg_temp
AS $$
DECLARE
  v_now timestamptz := clock_timestamp();
  v_window interval := make_interval(secs => p_window_ms / 1000.0);
  v_hits integer;
  v_started timestamptz;
BEGIN
  INSERT INTO rate_limit_counters AS c (key, hits, window_started_at, expires_at)
  VALUES (p_key, 1, v_now, v_now + v_window)
  ON CONFLICT (key) DO UPDATE SET
    hits = CASE WHEN c.window_started_at + v_window <= v_now THEN 1 ELSE c.hits + 1 END,
    window_started_at = CASE WHEN c.window_started_at + v_window <= v_now THEN v_now ELSE c.window_started_at END,
    expires_at = CASE WHEN c.window_started_at + v_window <= v_now THEN v_now + v_window ELSE c.expires_at END
  RETURNING c.hits, c.window_started_at INTO v_hits, v_started;

  IF v_started = v_now THEN
    -- A window began. SKIP LOCKED: a row another request is counting on right
    -- now is not over, whatever its expiry said a moment ago.
    DELETE FROM rate_limit_counters d
     WHERE d.key IN (SELECT e.key FROM rate_limit_counters e
                      WHERE e.expires_at <= v_now
                      ORDER BY e.expires_at
                      LIMIT 100
                      FOR UPDATE SKIP LOCKED);
    RETURN QUERY SELECT v_hits, p_window_ms;
  ELSE
    RETURN QUERY SELECT v_hits,
      p_window_ms - floor(extract(epoch FROM (v_now - v_started)) * 1000)::integer;
  END IF;
END;
$$;--> statement-breakpoint

-- Give one counted request back. A key with no live window answers 0, 0.
CREATE OR REPLACE FUNCTION shared_state.rate_limit_refund(p_key text, p_window_ms integer)
RETURNS TABLE (hits integer, ttl_ms integer)
LANGUAGE plpgsql VOLATILE SECURITY DEFINER
SET search_path = shared_state, pg_temp
AS $$
DECLARE
  v_now timestamptz := clock_timestamp();
  v_window interval := make_interval(secs => p_window_ms / 1000.0);
  v_hits integer;
  v_started timestamptz;
BEGIN
  UPDATE rate_limit_counters c
     SET hits = greatest(c.hits - 1, 0)
   WHERE c.key = p_key
     AND c.window_started_at + v_window > v_now
  RETURNING c.hits, c.window_started_at INTO v_hits, v_started;

  IF NOT FOUND THEN
    RETURN QUERY SELECT 0, 0;
  ELSE
    RETURN QUERY SELECT v_hits,
      p_window_ms - floor(extract(epoch FROM (v_now - v_started)) * 1000)::integer;
  END IF;
END;
$$;--> statement-breakpoint

REVOKE ALL ON SCHEMA shared_state FROM PUBLIC;--> statement-breakpoint
REVOKE ALL ON ALL TABLES IN SCHEMA shared_state FROM PUBLIC;--> statement-breakpoint
REVOKE ALL ON FUNCTION shared_state.rate_limit_hit(text, integer) FROM PUBLIC;--> statement-breakpoint
REVOKE ALL ON FUNCTION shared_state.rate_limit_refund(text, integer) FROM PUBLIC;--> statement-breakpoint
GRANT USAGE ON SCHEMA shared_state TO theta_app;--> statement-breakpoint
GRANT EXECUTE ON FUNCTION shared_state.rate_limit_hit(text, integer) TO theta_app;--> statement-breakpoint
GRANT EXECUTE ON FUNCTION shared_state.rate_limit_refund(text, integer) TO theta_app;
