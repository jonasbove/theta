/**
 * THE WEB PAGES' TEXT, from next-app's own message modules: the words
 * `rust/crates/theta-web` shows, in Danish, English and Greenlandic, as
 * next-app has them. Nothing is copied by hand: the modules are compiled with
 * next-app's own TypeScript (they hold JSX, which Node cannot strip) and
 * evaluated, and the keys theta-web uses are picked out. A function message
 * (a plural) is called for a few values, so the Rust port of it can be held to
 * it.
 *
 *   node rust/scripts/web/messages.mjs           # prints
 *   node rust/scripts/web/messages.mjs --write   # rewrites the committed file
 *
 * The committed file is `rust/crates/theta-web/src/messages.json`; theta-web
 * embeds it, and its test fails when it is not what this prints.
 */
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "../../..");
const nextApp = join(repo, "next-app");
const require = createRequire(join(nextApp, "package.json"));
const ts = require("typescript");

/** Which keys of which module, and how to sample a function message. */
const PICK = {
  auth: {
    file: "lib/i18n/messages/auth.tsx",
    keys: [
      "email", "password", "showPassword", "rateLimited", "somethingWentWrong",
      "signInTitle", "forgotPassword", "invalidCredentials", "signingIn", "signIn",
      "signInHeading", "newHere",
    ],
  },
  groupHeader: { file: "lib/i18n/messages/cGroupHeader.ts", keys: ["tabDocuments"] },
  groupDocuments: { file: "lib/i18n/messages/groupDocuments.ts", keys: ["fileCount", "documentsTitle"] },
};
/**
 * Function messages are called for these values; the Rust port of each is
 * held to the answers. The names cover how Greenlandic picks a case ending
 * (`klCase`): a vowel, a consonant, digits that read with either, and the
 * hundreds and thousands rule.
 */
const SAMPLES = {
  fileCount: [0, 1, 2, 21, 1000],
  documentsTitle: [
    "Haveklubben Østerbro", "Digitale frivillige", "Kor", "Hold 1", "Hold 2", "Hold 5",
    "Hold 11", "Hold 20", "Hold 30", "Hold 48", "Hold 100", "Hold 1000", "Hold 1100", "ÆBLE", "",
  ],
};
const DEPS = ["lib/i18n/core.ts", "lib/i18n/capture.ts"];

// Compiled into a scratch directory INSIDE next-app, so `react/jsx-runtime`
// resolves from its node_modules; the relative imports keep their layout.
const scratch = mkdtempSync(join(nextApp, ".web-messages-"));
try {
  for (const file of [...DEPS, ...Object.values(PICK).map((p) => p.file)]) {
    const out = ts.transpileModule(readFileSync(join(nextApp, file), "utf8"), {
      compilerOptions: {
        module: ts.ModuleKind.ESNext,
        target: ts.ScriptTarget.ES2022,
        jsx: ts.JsxEmit.ReactJSX,
        verbatimModuleSyntax: false,
      },
    }).outputText.replace(/from "(\.\.?\/[^"]+)"/g, (_, spec) => `from "${spec}.mjs"`);
    const dest = join(scratch, file.replace(/\.tsx?$/, ".mjs"));
    mkdirSync(dirname(dest), { recursive: true });
    writeFileSync(dest, out);
  }
  const result = { da: {}, en: {}, kl: {} };
  for (const [area, { file, keys }] of Object.entries(PICK)) {
    const messages = (await import(pathToFileURL(join(scratch, file.replace(/\.tsx?$/, ".mjs"))).href)).default;
    for (const locale of Object.keys(result)) {
      const side = messages[locale];
      if (!side) throw new Error(`${file}: no ${locale}`);
      for (const key of keys) {
        const value = side[key];
        const name = `${area}.${key}`;
        if (typeof value === "string") result[locale][name] = value;
        else if (typeof value === "function" && SAMPLES[key]) {
          result[locale][name] = Object.fromEntries(SAMPLES[key].map((v) => [String(v), value(v)]));
        } else throw new Error(`${file}: ${locale}.${key} is not a string or a sampled function`);
      }
    }
  }
  const text = `${JSON.stringify(result, null, 2)}\n`;
  const committed = join(repo, "rust/crates/theta-web/src/messages.json");
  if (process.argv.includes("--write")) writeFileSync(committed, text);
  else process.stdout.write(text);
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
