/**
 * Vitest setup file for capture-test-inputs.sh: wraps the original's renderer,
 * excerpt and mention-text exports so every call the original's OWN tests make
 * is appended to $BODY_CAPTURE_FILE as `{fn, args}`. The tests still run
 * against the real functions; nothing is stubbed. FORK-ONLY, and never loaded
 * by the backend's own vitest config.
 *
 * The script copies this file into backend/.body-capture/ for the run (a file
 * out here cannot resolve `vitest`), which is why the paths below are relative
 * to that directory.
 */
import { appendFileSync } from "node:fs";
import { vi } from "vitest";

const out = process.env["BODY_CAPTURE_FILE"];
if (!out) throw new Error("BODY_CAPTURE_FILE is not set");

/** JSON with a `Map` spelled `{"$map": [[k, v], …]}` (custom emoji, labels). */
function encode(value: unknown): unknown {
  if (value instanceof Map) return { $map: [...value.entries()].map(([k, v]) => [k, encode(v)]) };
  if (Array.isArray(value)) return value.map(encode);
  if (value && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, encode(v)]));
  }
  return value === undefined ? null : value;
}

function wrapAll<T extends Record<string, unknown>>(mod: T, names: string[]): T {
  const wrapped: Record<string, unknown> = { ...mod };
  for (const fn of names) {
    const real = mod[fn] as (...args: unknown[]) => unknown;
    wrapped[fn] = (...args: unknown[]) => {
      appendFileSync(out as string, `${JSON.stringify({ fn, args: encode(args) })}\n`);
      return real(...args);
    };
  }
  return wrapped as T;
}

vi.mock("../src/lib/markdown.ts", async (importOriginal) =>
  wrapAll(await importOriginal<Record<string, unknown>>(), [
    "renderBody",
    "renderMarkdown",
    "blocksToHtml",
    "extractMentionRefs",
    "extractMentions",
    "extractMentionUserIds",
    "mentionShown",
    "htmlMentionsEveryone",
  ]),
);
vi.mock("../src/modules/content/excerpt.ts", async (importOriginal) =>
  wrapAll(await importOriginal<Record<string, unknown>>(), [
    "excerpt",
    "excerptCutAnywhere",
    "excerptFromHtml",
    "plainTextFromHtml",
    "plainTextWithBreaks",
  ]),
);
vi.mock("../src/modules/content/mention-text.ts", async (importOriginal) =>
  wrapAll(await importOriginal<Record<string, unknown>>(), ["mentionIdsInText", "applyMentionLabels"]),
);
