/**
 * FORK-ONLY (jonasbove/theta, branch rust-port; fork issue #126; upstream has
 * no such file).
 *
 * THETA_JOBS_CRON=off: the API process (`src/index.ts`) with THETA_JOBS=all
 * consumes the jobs a request enqueues (mail, push) but installs NO cron
 * schedule, and pg-boss runs no timekeeper. That also skips what
 * `startNotificationJobs` does only when it schedules: the boot-time group
 * rank recompute and the retired-schedule cleanup. The replay harness records
 * and replays the writes this way (rust/scripts/replay/original.sh writes):
 * with the schedules on, a digest, a reminder or the nightly purge that fired
 * during the three-minute run changed that run's effects, so the recording
 * depended on the time of day. The separate worker (`src/worker.ts`) does not
 * read it: the harness never starts one.
 *
 * Unset (or `on`), it is upstream's behaviour: `src/index.ts` schedules
 * exactly when it works. Any other value stops the process at boot (the check
 * below runs when the module loads, outside the queue's loud-not-fatal catch).
 *
 * Read from `process.env` here, not through `src/config.ts`'s schema, so the
 * fork leaves that upstream file untouched (as `src/db/shared-state.ts` does).
 */
export function cronSchedulesOn(env: NodeJS.ProcessEnv = process.env): boolean {
  const value = (env.THETA_JOBS_CRON ?? "").trim();
  if (value === "" || value === "on") return true;
  if (value === "off") return false;
  throw new Error(`THETA_JOBS_CRON=${JSON.stringify(value)}: expected "off" or "on" (the default)`);
}

// A value nobody recognises stops the process where it starts.
cronSchedulesOn();
