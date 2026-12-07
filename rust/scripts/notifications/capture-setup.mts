/**
 * Vitest setup file for capture-test-inputs.sh: wraps the original's
 * notification renderer so every call the original's OWN tests make is
 * appended to $NOTIFICATION_CAPTURE_FILE as `{fn, args}`. The tests still run
 * against the real functions; nothing is stubbed. FORK-ONLY, and never loaded
 * by the backend's own vitest config.
 *
 * Only calls that come in from another module are seen (`renderNotification`
 * calling `notificationHref` inside render.ts is not), which is all the
 * corpus needs: make-vectors.mts replays each recorded call in every locale.
 *
 * The script copies this file into backend/.notification-capture/ for the run
 * (a file out here cannot resolve `vitest`), which is why the path below is
 * relative to that directory.
 */
import { appendFileSync } from "node:fs";
import { vi } from "vitest";

const out = process.env["NOTIFICATION_CAPTURE_FILE"];
if (!out) throw new Error("NOTIFICATION_CAPTURE_FILE is not set");

vi.mock("../src/modules/notifications/render.ts", async (importOriginal) => {
  const mod = await importOriginal<Record<string, unknown>>();
  const wrapped: Record<string, unknown> = { ...mod };
  for (const fn of ["renderNotification", "notificationExcerpt", "notificationHref", "storedGroup"]) {
    const real = mod[fn] as (...args: unknown[]) => unknown;
    wrapped[fn] = (...args: unknown[]) => {
      // JSON drops an `undefined` property and spells an `undefined` argument
      // `null`; the renderer reads both the same way.
      appendFileSync(out as string, `${JSON.stringify({ fn, args })}\n`);
      return real(...args);
    };
  }
  return wrapped;
});
