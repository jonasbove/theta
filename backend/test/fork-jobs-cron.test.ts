import { describe, expect, it } from "vitest";
import { cronSchedulesOn } from "../src/fork-jobs-cron.ts";

/**
 * FORK-ONLY (jonasbove/theta, branch rust-port; fork issue #126).
 *
 * THETA_JOBS_CRON=off keeps the cron schedules out of a process that works
 * the queue (the replay's writes, rust/scripts/replay/original.sh). Unset, the
 * entry point schedules exactly as upstream does (`schedule: work`).
 */
describe("THETA_JOBS_CRON", () => {
  it("is upstream's behaviour when unset, empty or on", () => {
    expect(cronSchedulesOn({})).toBe(true);
    expect(cronSchedulesOn({ THETA_JOBS_CRON: "" })).toBe(true);
    expect(cronSchedulesOn({ THETA_JOBS_CRON: " on " })).toBe(true);
  });

  it("installs no schedule when off", () => {
    expect(cronSchedulesOn({ THETA_JOBS_CRON: "off" })).toBe(false);
  });

  it("refuses any other value", () => {
    expect(() => cronSchedulesOn({ THETA_JOBS_CRON: "false" })).toThrow(/THETA_JOBS_CRON="false"/);
    expect(() => cronSchedulesOn({ THETA_JOBS_CRON: "0" })).toThrow();
  });
});
