/**
 * The backend's own vitest config plus capture-setup.mts. Used only by
 * capture-test-inputs.sh, which copies both into backend/.body-capture/ for
 * the run; the paths are relative to that directory.
 */
import { fileURLToPath } from "node:url";
import { mergeConfig } from "vitest/config";
import base from "../vitest.config.ts";

export default mergeConfig(base, {
  test: { setupFiles: [fileURLToPath(new URL("./capture-setup.mts", import.meta.url))] },
});
