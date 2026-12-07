import { afterAll, vi } from "vitest";
import { stopFrontDoors } from "./app.ts";

/**
 * FORK-ONLY (jonasbove/theta, the Rust port; ADR 0007 in rust/docs/adr/).
 * Not part of upstream's suite: vitest.config.ts lists this file only when
 * THETA_SUITE_OVER_HTTP is set.
 *
 * It replaces `buildServer()` for every test file with one that starts a
 * FRONT DOOR (rust/app: Rust answers the wired routes, the original answers
 * the rest) against this run's database and returns an object whose
 * `inject()` sends the request there over a real socket. The test files are
 * not edited: they import `buildServer` from `src/server.ts` as before, and
 * get this one.
 *
 * The other exports of `src/server.ts` stay the real ones.
 */
vi.mock("../../src/server.ts", async (importOriginal) => {
  const { buildServerOverHttp } = await import("./app.ts");
  return {
    ...(await importOriginal<typeof import("../../src/server.ts")>()),
    buildServer: buildServerOverHttp,
  };
});

/**
 * Not every file closes its app, and test/setup-file.ts fails the NEXT file
 * when this one leaves database connections open: a front door and the
 * original behind it each hold a pool.
 */
afterAll(stopFrontDoors);
