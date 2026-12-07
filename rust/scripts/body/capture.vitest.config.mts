/**
 * The backend's own vitest config plus the `capture-setup.mts` beside it.
 * Used only by the capture-test-inputs.sh scripts (this directory's and
 * `../notifications/`), which copy it and their own setup file into a
 * scratch directory under backend/ for the run; the paths are relative to
 * that directory.
 */
import { fileURLToPath } from "node:url";
import { mergeConfig } from "vitest/config";
import base from "../vitest.config.ts";

export default mergeConfig(base, {
  test: { setupFiles: [fileURLToPath(new URL("./capture-setup.mts", import.meta.url))] },
});
