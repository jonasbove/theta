/**
 * FORK-ONLY (jonasbove/theta, branch rust-port; fork issue #126; upstream has
 * no such file).
 *
 * THETA_JOBS_CRON=off: a process that works the job queue (THETA_JOBS=all)
 * consumes the jobs a request enqueues (mail, push) but installs NO cron
 * schedule, and pg-boss runs no timekeeper. The replay harness records and
 * replays the writes this way (rust/scripts/replay/original.sh writes): with
 * the schedules on, a digest, a reminder or the nightly purge that fired
 * during the three-minute run changed that run's effects, so the recording
 * depended on the time of day.
 *
 * Unset (or `on`), it is upstream's behaviour: `src/index.ts` schedules
 * exactly when it works. Any other value stops the process at boot.
 */
export function cronSchedulesOn(env: NodeJS.ProcessEnv = process.env): boolean {
  const value = (env.THETA_JOBS_CRON ?? "").trim();
  if (value === "" || value === "on") return true;
  if (value === "off") return false;
  throw new Error(`THETA_JOBS_CRON=${JSON.stringify(value)}: expected "off" or "on" (the default)`);
}
