import { defineConfig, devices } from "@playwright/test";

/**
 * FORK-ONLY (the Rust port, jonasbove/theta): the frontend gate's own specs,
 * for the flows upstream's suites do not cover well enough to gate a port by.
 * They run unchanged against next-app and against the Dioxus build served by
 * the Rust front door (`rust/scripts/web/e2e.sh` runs both), on a clone of the
 * replay snapshot and its personas (`rust/scripts/replay/personas.mts`).
 * Nothing upstream imports this directory.
 *
 *   WEB_E2E_BASE_URL   the origin under test (the front door, or next-app
 *                      with BACKEND_URL pointing at a front door)
 */
export default defineConfig({
  testDir: ".",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  reporter: [["list"]],
  timeout: 60_000,
  use: {
    baseURL: process.env.WEB_E2E_BASE_URL ?? "http://127.0.0.1:4100",
    trace: "retain-on-failure",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
});
