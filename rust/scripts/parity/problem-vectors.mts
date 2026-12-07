/**
 * The ORIGINAL's problem catalogue, its messages and its locale rule, as
 * vectors: what `rust/crates/theta-server/tests/problem_catalogue.rs` holds
 * the Rust port (`theta-server/src/problem.rs`, `locale.rs`, `messages/`) to,
 * byte for byte.
 *
 * Nothing here restates the original. It starts a Fastify instance with the
 * original's OWN pieces (`installLocale`, `installErrorHandler`, and a
 * `/api/v1` scope with the type provider's compilers, `installProblemHandler`
 * and routes registered through `defineRoute`, as `routes/v1/index.ts` does),
 * raises every problem inside it, and records what came out of the socket
 * side of `inject()`: status, the headers a problem sets, and the body as
 * the string it was sent as. The message tables are read through `t()` in
 * each locale, so `klPending` (unreviewed Greenlandic goes out in Danish) is
 * already applied.
 *
 * Run it from `backend/` so the imports resolve `node_modules`:
 *
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/problem-vectors.mts           # prints
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/problem-vectors.mts --write   # rewrites the committed file
 *
 * The committed file is `rust/crates/theta-server/tests/vectors/problem-catalogue.json`.
 * The Rust test runs this script too and fails when its output is not the
 * committed file, so a code or a message the original gains cannot go
 * unnoticed. It needs no database and no network.
 *
 * Sections of the output:
 *   catalogue   every problem code and its default status
 *   problems    one entry per (what was raised, locale): `raise` is the recipe
 *               the Rust test follows, the rest is what the original answered
 *   legacy      the same for the `/theta/*` shape (`http/errors.ts`)
 *   locales     the locale rule: account's locale, `Cookie` header -> locale
 *   messages    every key of the message tables a problem body can carry
 *               without a route of its own, in da, en and kl
 *   issues      Zod's field messages for issues JSON cannot produce
 *   i18n        `klNum`, `klCase` and the Intl tags
 */
import { writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// The original's modules open nothing at import, but `db/client.ts` refuses
// to load without a URL. Nothing below ever connects to it.
process.env.DATABASE_URL ??= "postgres://vectors@127.0.0.1:1/vectors";

const here = dirname(fileURLToPath(import.meta.url));
const backend = resolve(here, "../../../backend");
const require = createRequire(resolve(backend, "package.json"));
const pkg = async (name: string) => import(pathToFileURL(require.resolve(name)).href);
const src = async (path: string) => import(pathToFileURL(resolve(backend, "src", path)).href);

const Fastify = (await pkg("fastify")).default;
const cookie = (await pkg("@fastify/cookie")).default;
const { z } = await pkg("zod");
const zodVersion: string = require("zod/package.json").version;
const { validatorCompiler, serializerCompiler } = await pkg("fastify-type-provider-zod");

await src("config.ts"); // installs Zod's per-locale messages (`z.config`)
const { installLocale } = await src("http/locale.ts");
const i18n = await src("lib/i18n.ts");
const problems = await src("http/problems.ts");
const errors = await src("http/errors.ts");
const { defineRoute } = await src("http/define-route.ts");
const { ok } = await src("http/envelope.ts");
const tables = {
  problems: (await src("messages/problems.ts")).default,
  errors: (await src("messages/errors.ts")).default,
  http: (await src("messages/http.ts")).default,
  shared: (await src("messages/shared.ts")).default,
};
const { t, withLocale, LOCALES, INTL_TAG, klNum, klCase, currentLocale } = i18n;
const { Problem, PROBLEM_CODES, statusForProblem } = problems;

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
type Raise = { [key: string]: Json };

// ------------------------------------------------------------- raw issues

/** `util.parsedType` is not exported from the package root. */
function receivedOf(input: unknown): Json {
  if (typeof input === "number") {
    if (Number.isNaN(input)) return { type: "nan" };
    if (!Number.isFinite(input)) return { type: "number", nonFinite: String(input) };
    return { type: "number" };
  }
  if (typeof input === "object") {
    if (input === null) return { type: "null" };
    if (Array.isArray(input)) return { type: "array" };
    const proto = Object.getPrototypeOf(input);
    if (proto !== Object.prototype && "constructor" in input && input.constructor) {
      return { type: (input.constructor as { name: string }).name };
    }
  }
  return { type: typeof input };
}

/**
 * A Zod issue as the Rust test can rebuild it: the fields its message is
 * made from, with the input replaced by its type. If Zod starts reading a
 * field that is not kept here, Rust cannot follow and the test fails, which
 * is the point. `text` is set when the message is not Zod's: a sentence the
 * schema wrote itself, which Rust carries as text too.
 */
const ISSUE_FIELDS: Record<string, string[]> = {
  invalid_type: ["expected"],
  invalid_value: ["values"],
  too_big: ["origin", "maximum", "inclusive", "exact"],
  too_small: ["origin", "minimum", "inclusive", "exact"],
  invalid_format: ["format", "prefix", "suffix", "includes"],
  not_multiple_of: ["divisor"],
  unrecognized_keys: ["keys"],
  invalid_key: ["origin"],
  invalid_element: ["origin"],
  invalid_union: ["options", "inclusive"],
};
function rawIssue(issue: Record<string, unknown>, message?: string): { [key: string]: Json } {
  const raw: Record<string, unknown> = { code: issue.code, path: (issue.path as unknown[]).map(String) };
  for (const key of ISSUE_FIELDS[issue.code as string] ?? []) {
    if (issue[key] !== undefined) raw[key] = issue[key];
  }
  if (issue.code === "invalid_type") raw.received = receivedOf(issue.input);
  if (issue.format === "regex") raw.pattern = issue.pattern;
  // What JSON cannot hold: a bigint bound prints as its digits, and the
  // values of a literal are tagged.
  for (const key of ["maximum", "minimum", "divisor"]) {
    if (typeof raw[key] === "bigint") raw[key] = Number(raw[key]);
  }
  if (Array.isArray(raw.values)) {
    raw.values = raw.values.map((v) =>
      typeof v === "bigint" ? { bigint: String(v) } : v === undefined ? { undefined: true } : v,
    );
  }
  if (message !== undefined) {
    const zods = (["da", "en"] as const).map((l) => z.locales[l]().localeError(issue));
    if (!zods.includes(message)) raw.text = message;
  }
  return JSON.parse(JSON.stringify(raw));
}

// ------------------------------------------------------------- the harness

let captured: { where: string; issues: Record<string, unknown>[] } | null = null;

const app = Fastify({ genReqId: () => "req_vector" });
await app.register(cookie);
installLocale(app);
errors.installErrorHandler(app);
app.decorateRequest("authUser", null);
// Where the auth plugin's hook sits: after the locale scope is entered.
app.addHook("onRequest", async (request: any) => {
  const locale = request.headers["x-vector-account-locale"];
  if (typeof locale === "string") request.authUser = { locale };
});

/** What a route throws for a `raise` recipe. Runs inside the request's locale scope. */
function thrown(raise: Raise): unknown {
  if ("problem" in raise) {
    const p = raise.problem as any;
    const fields = p.fields?.map((f: any) => ({
      path: f.path,
      code: f.code,
      message: f.message ?? (t(tables.problems) as any)[f.code],
    }));
    const { code, ...options } = p;
    return new Problem(code, { ...options, ...(fields ? { fields } : {}) });
  }
  if ("legacy" in raise) {
    const l = raise.legacy as any;
    const make: Record<string, (...m: string[]) => Error> = {
      bad_request: errors.badRequest,
      not_signed_in: errors.notSignedIn,
      invalid_credentials: errors.invalidCredentials,
      forbidden: errors.forbidden,
      bad_csrf: errors.badCsrf,
      not_found: errors.notFound,
      conflict: errors.conflict,
      unprocessable: errors.unprocessable,
      rate_limited: errors.rateLimited,
      bad_gateway: errors.badGateway,
      not_implemented: errors.notImplemented,
    };
    // `internal_error` has no constructor in errors.ts: the handler builds it.
    const err =
      l.code === "internal_error"
        ? new errors.ApiError(500, "internal_error", l.messages)
        : make[l.code](...l.messages);
    // As `installRateLimit` does (http/rate-limit.ts).
    if (l.retryAfterSeconds !== undefined) (err as any).retryAfterSeconds = l.retryAfterSeconds;
    return err;
  }
  // The driver's error is never the one thrown: Drizzle wraps it.
  if ("checkViolation" in raise) {
    const pg = { code: "23514", ...(raise.checkViolation === null ? {} : { constraint_name: raise.checkViolation }) };
    return new Error("Failed query: …", { cause: pg });
  }
  if ("policyRefusal" in raise) {
    return new Error("Failed query: …", { cause: { code: "42501", message: 'new row violates row-level security policy for table "x"' } });
  }
  if ("thrown" in raise) {
    const e = raise.thrown as any;
    return Object.assign(new Error(e.message ?? ""), {
      ...(e.statusCode === undefined ? {} : { statusCode: e.statusCode }),
      ...(e.retryAfterSeconds === undefined ? {} : { retryAfterSeconds: e.retryAfterSeconds }),
    });
  }
  if ("zodError" in raise) {
    const parsed = handSchema.safeParse(raise.zodError, { reportInput: true });
    captured = { where: "body", issues: parsed.error!.issues as any };
    return handSchema.safeParse(raise.zodError).error;
  }
  throw new Error(`unknown recipe ${JSON.stringify(raise)}`);
}

/** The schema a repository "parses by hand" in the `zodError` recipe. */
const handSchema = z.object({ title: z.string().max(3), tags: z.array(z.string()).min(1), by: z.record(z.string(), z.number()) });

interface Case {
  where: "body" | "querystring" | "params" | "headers";
  schema: unknown;
  /** The JSON body, the query string, or the path segment. */
  send: Json;
}
const s = z;
const body = (schema: unknown, send: Json): Case => ({ where: "body", schema, send });
const one = (field: unknown, value: Json | undefined): Case =>
  body(s.object({ value: field }), value === undefined ? {} : { value });

/** Every kind of issue a JSON request can produce, and where it can stand. */
const cases: Case[] = [
  // invalid_type, by what was expected and what arrived.
  one(s.string(), 5),
  one(s.string(), undefined),
  one(s.string(), null),
  one(s.string(), [1]),
  one(s.string(), {}),
  one(s.string(), true),
  one(s.number(), "5"),
  one(s.number().int(), 1.5),
  one(s.int(), "x"),
  one(s.boolean(), "true"),
  one(s.array(s.string()), "a"),
  one(s.object({ a: s.string() }), "a"),
  one(s.null(), 0),
  one(s.iso.datetime({ offset: true }), 7),
  body(s.object({ a: s.string() }), [1]),
  body(s.object({ a: s.string() }), "text"),
  // invalid_value.
  one(s.literal("a"), "b"),
  one(s.literal(5), 6),
  one(s.literal(true), false),
  one(s.enum(["public", "private", "secret"]), "open"),
  one(s.enum(['sa"id', "back\\slash"]), "x"),
  one(s.literal(["a", 1, null, true]), "x"),
  // too_big, too_small.
  one(s.string().max(255), "x".repeat(256)),
  one(s.string().min(2), "x"),
  one(s.string().length(4), "abcde"),
  one(s.string().length(4), "abc"),
  one(s.number().max(10), 11),
  one(s.number().min(10), 9),
  one(s.number().lt(10), 10),
  one(s.number().gt(10), 10),
  one(s.number().int().positive(), 0),
  one(s.number().int().max(1.5e21), 2e21),
  one(s.number().min(0.0000001), 0),
  one(s.number().min(-2.5), -3),
  one(s.int(), 9007199254740993),
  one(s.array(s.string()).max(1), ["a", "b"]),
  one(s.array(s.string()).min(2), ["a"]),
  one(s.array(s.string()).length(2), ["a"]),
  one(s.array(s.string()).nonempty(), []),
  // invalid_format.
  one(s.email(), "nope"),
  one(s.url(), "nope"),
  one(s.uuid(), "nope"),
  one(s.iso.datetime({ offset: true }), "yesterday"),
  one(s.iso.date(), "yesterday"),
  one(s.iso.time(), "noon"),
  one(s.string().regex(/^[a-z0-9-]+$/), "Æ!"),
  one(s.string().startsWith("grp_"), "x"),
  one(s.string().endsWith('"q"'), "x"),
  one(s.string().includes("@"), "x"),
  one(s.base64url(), "*"),
  one(s.e164(), "12"),
  one(s.ipv4(), "x"),
  one(s.jwt(), "x"),
  one(s.string().lowercase(), "A"),
  // not_multiple_of.
  one(s.number().multipleOf(5), 7),
  one(s.number().multipleOf(0.5), 0.75),
  // unrecognized_keys, on a body: a field problem, not `unknownParameter`.
  body(s.strictObject({ a: s.string() }), { a: "x", extra: 1 }),
  body(s.strictObject({ a: s.string() }), { a: "x", extra: 1, 'mo"re': 2 }),
  one(s.strictObject({}), { nested: 1 }),
  // invalid_key, invalid_union.
  one(s.record(s.string().regex(/^a/), s.number()), { b: 1 }),
  one(s.union([s.string(), s.number()]), true),
  one(s.discriminatedUnion("kind", [s.object({ kind: s.literal("a") }), s.object({ kind: s.literal("b"), n: s.number() })]), { kind: "c" }),
  one(s.discriminatedUnion("kind", [s.object({ kind: s.literal("a") }), s.object({ kind: s.literal("b"), n: s.number() })]), { kind: "b" }),
  one(s.xor([s.object({ a: s.string() }), s.object({ b: s.string() })]), { a: "x", b: "y" }),
  // custom: Zod's sentence, and the schema's own.
  one(s.string().refine(() => false), "x"),
  one(s.string().min(1, "Skriv en titel."), ""),
  one(s.string().refine(() => false, { error: () => (currentLocale() === "en" ? "Say more." : "Sig mere.") }), "x"),
  // Paths, and more than one issue.
  body(s.object({ attachments: s.array(s.object({ uploadId: s.number().int() })) }), { attachments: [{ uploadId: 1 }, { uploadId: "x" }] }),
  body(s.object({ title: s.string().max(3), tags: s.array(s.string()).min(1), when: s.iso.datetime() }), { title: "long title", tags: [], when: 5 }),
  body(s.strictObject({ a: s.string() }), { a: 1, b: 2 }),

  // The query string: an unknown key is `unknownParameter`, named.
  { where: "querystring", schema: undefined, send: "statuss=pending" },
  { where: "querystring", schema: undefined, send: "b=1&a=2&b=3" },
  { where: "querystring", schema: undefined, send: "%C3%A6=1&q%22=2&back%5Cslash=3" },
  { where: "querystring", schema: s.strictObject({ limit: s.coerce.number().int().max(100).optional() }), send: "limit=500" },
  { where: "querystring", schema: s.strictObject({ limit: s.coerce.number().int().max(100).optional() }), send: "limit=500&cursr=x" },
  { where: "querystring", schema: s.strictObject({ status: s.enum(["pending", "active"]) }), send: "" },
  { where: "querystring", schema: s.strictObject({ status: s.enum(["pending", "active"]) }), send: "status=done" },
  { where: "querystring", schema: s.object({ since: s.iso.datetime({ offset: true }) }), send: "since=now" },
  // A path parameter: malformed, not refused.
  { where: "params", schema: s.object({ id: s.coerce.number().int().positive() }), send: "abc" },
  { where: "params", schema: s.object({ id: s.coerce.number().int().positive() }), send: "-4" },
  { where: "params", schema: s.object({ id: s.string().max(3) }), send: "toolong" },
  // A key that is empty, and one with a slash in it: the path of a request's
  // issue is rebuilt from `/a/b`, so the first is dropped and the second splits.
  { where: "querystring", schema: undefined, send: "=1" },
  one(s.record(s.string(), s.number()), { "a/b": "x", "": "y" }),
  // No route validates its headers today (`defineRoute` takes no schema for
  // them), but the mapping has the arm.
  { where: "headers", schema: s.object({ "x-vector": s.string().max(3) }), send: "toolong" },
];

await app.register(
  async (scope: any) => {
    scope.setValidatorCompiler((route: any) => {
      const validate = validatorCompiler(route);
      return (data: unknown) => {
        const parsed = route.schema.safeParse(data, { reportInput: true });
        if (!parsed.success && captured === null) {
          captured = { where: route.httpPart, issues: parsed.error.issues };
        }
        return validate(data);
      };
    });
    scope.setSerializerCompiler(serializerCompiler);
    problems.installProblemHandler(scope);

    const nothing = { data: z.null() };
    defineRoute(scope, {
      method: "POST",
      url: "/raise",
      summary: "vectors",
      visibility: { kind: "public" },
      unverified: "allowed",
      schema: { body: z.any() },
      response: nothing,
      handler: async (request: any) => {
        throw thrown(request.body);
      },
    });
    cases.forEach((c, i) => {
      const common = { summary: "vectors", visibility: { kind: "public" } as const, response: nothing, handler: async () => ok(null) };
      if (c.where === "body") {
        defineRoute(scope, { ...common, method: "POST", url: `/v/${i}`, unverified: "allowed", schema: { body: c.schema } });
      } else if (c.where === "querystring") {
        defineRoute(scope, { ...common, method: "GET", url: `/v/${i}`, ...(c.schema ? { schema: { querystring: c.schema } } : {}) });
      } else if (c.where === "params") {
        defineRoute(scope, { ...common, method: "GET", url: `/v/${i}/:id`, schema: { params: c.schema } });
      } else {
        scope.get(`/v/${i}`, { schema: { headers: c.schema } }, async () => ok(null));
      }
    });
    scope.get("/locale", async () => ({ locale: currentLocale() }));
  },
  { prefix: "/api/v1" },
);
app.post("/legacy/raise", async (request: any) => {
  throw thrown(request.body);
});
await app.ready();

interface Answer {
  status: number;
  contentType: string | null;
  wwwAuthenticate: string | null;
  retryAfter: string | null;
  body: string;
}
async function answer(request: Record<string, unknown>, locale: string): Promise<Answer> {
  const res = await app.inject({
    ...request,
    headers: { ...(request.headers as object), cookie: `theta_locale=${locale}` },
  });
  const header = (name: string) => (res.headers[name] === undefined ? null : String(res.headers[name]));
  return {
    status: res.statusCode,
    contentType: header("content-type"),
    wwwAuthenticate: header("www-authenticate"),
    retryAfter: header("retry-after"),
    body: res.body,
  };
}

// --------------------------------------------------------------- problems

const provider = { slug: "dn", name: "Danmarks Naturfredningsforening", verifyLabel: "Bekræft medlemskab", signupLabel: "Bliv medlem" };
const recipes: Raise[] = [
  ...PROBLEM_CODES.map((code: string) => ({ problem: { code } })),
  // What a call site may add to a code: a sentence, a status, the extras.
  { problem: { code: "membershipRequired", message: 'Du skal være medlem af "Æblelunden" \\ 🌳 \u0007\ttab.' } },
  { problem: { code: "notFound", status: 410 } },
  { problem: { code: "appRefused", status: 422, message: "Allerede godkendt af Mette." } },
  { problem: { code: "forbidden", status: 401 } },
  { problem: { code: "rateLimited", retryAfter: 60 } },
  { problem: { code: "rateLimited", retryAfter: 0 } },
  { problem: { code: "dmUnavailable", retryAfter: 5 } },
  { problem: { code: "verificationRequired", provider } },
  { problem: { code: "verificationRequired", provider: { ...provider, signupLabel: null } } },
  { problem: { code: "cprAlreadyBound", takeover: { maskedEmail: "m•••@example.org", token: "tok_abc" } } },
  { problem: { code: "callInProgress", callId: 4711 } },
  {
    problem: {
      code: "validationFailed",
      fields: [
        { path: "attachments.1.uploadId", code: "notOwned" },
        { path: "point", code: "pinOutsideDenmark" },
        { path: "title", code: "validationFailed", message: "Skriv en titel." },
      ],
    },
  },
  { problem: { code: "validationFailed", fields: [] } },
  { problem: { code: "readOnlyField", fields: [{ path: "createdAt", code: "readOnlyField" }] } },
  {
    problem: {
      code: "callInProgress",
      status: 409,
      message: "Alt på én gang.",
      fields: [{ path: "a", code: "conflict" }],
      retryAfter: 3,
      provider,
      takeover: { maskedEmail: "a•••@example.org", token: "t" },
      callId: 9,
    },
  },
  // The mapping of what is not a problem when it is thrown.
  ...["groups_max_depth", "groups_no_cycle", "memberships_parent_required", "groups_parent_live", "some_other_check", null].map(
    (name) => ({ checkViolation: name }),
  ),
  { policyRefusal: true },
  ...["bad_request", "not_signed_in", "invalid_credentials", "forbidden", "bad_csrf", "not_found", "conflict", "unprocessable", "rate_limited", "bad_gateway", "not_implemented"].flatMap(
    (code) => [{ legacy: { code, messages: [] } }, { legacy: { code, messages: ["Første linje.", "Anden linje."] } }],
  ),
  // Only the legacy handler builds this one, and always with its sentence.
  { legacy: { code: "internal_error", messages: ["Der opstod en serverfejl."] } },
  { legacy: { code: "rate_limited", messages: ["Vent lidt."], retryAfterSeconds: 60 } },
  { legacy: { code: "rate_limited", messages: [], retryAfterSeconds: 12.2 } },
  { legacy: { code: "rate_limited", messages: [], retryAfterSeconds: 0 } },
  { legacy: { code: "rate_limited", messages: [], retryAfterSeconds: -1 } },
  { thrown: { statusCode: 413 } },
  { thrown: { statusCode: 415, message: "ignored" } },
  { thrown: { statusCode: 429 } },
  { thrown: { statusCode: 429, retryAfterSeconds: 7.5 } },
  { thrown: { statusCode: 400, message: "Body cannot be empty when content-type is set to 'application/json'" } },
  { thrown: { statusCode: 418 } },
  { thrown: { statusCode: 404, message: "Route not found" } },
  { thrown: { statusCode: 500, message: "a plain bug" } },
  { thrown: { statusCode: 503, message: "upstream" } },
  { thrown: { message: "no status at all" } },
  // A `ZodError` thrown by hand keeps its path as it is: no slash rule.
  { zodError: { title: "long title", tags: [], by: { "a/b": "x", "": "y" } } },
];

const out: Record<string, Json> = {
  generatedBy: "rust/scripts/parity/problem-vectors.mts",
  zod: zodVersion,
  locales: [...LOCALES],
  catalogue: PROBLEM_CODES.map((code: string) => ({ code, status: statusForProblem(code) })),
};

const problemVectors: Json[] = [];
const legacyVectors: Json[] = [];
for (const raise of recipes) {
  for (const locale of LOCALES) {
    captured = null;
    const v1 = await answer({ method: "POST", url: "/api/v1/raise", payload: raise }, locale);
    const recipe: Raise =
      "zodError" in raise ? { validation: { where: "body", byHand: true, issues: issuesOf(v1, false) } } : raise;
    problemVectors.push({ raise: recipe, locale, ...v1 });

    captured = null;
    const legacy = await answer({ method: "POST", url: "/legacy/raise", payload: raise }, locale);
    const legacyRecipe: Raise =
      "zodError" in raise ? { validation: { where: "body", byHand: true, issues: issuesOf(legacy, true) } } : raise;
    legacyVectors.push({ raise: legacyRecipe, locale, ...legacy });
  }
}

/** The captured issues, each with the message the answer carried for it. */
function issuesOf(res: Answer, legacy: boolean): Json[] {
  if (captured === null) throw new Error(`nothing was refused: ${res.body}`);
  const sent = JSON.parse(res.body);
  return captured.issues.map((issue, i) => {
    const path = (issue.path as unknown[]).map(String).join(".");
    const message: string = legacy
      ? sent.errors[i].slice(path ? path.length + 2 : 0)
      : sent.error.fields[i].message;
    return rawIssue(issue, message);
  });
}

for (const [i, c] of cases.entries()) {
  for (const locale of LOCALES) {
    captured = null;
    const request =
      c.where === "body"
        ? { method: "POST", url: `/api/v1/v/${i}`, payload: JSON.stringify(c.send), headers: { "content-type": "application/json" } }
        : c.where === "querystring"
          ? { method: "GET", url: `/api/v1/v/${i}?${c.send}` }
          : c.where === "params"
            ? { method: "GET", url: `/api/v1/v/${i}/${c.send}` }
            : { method: "GET", url: `/api/v1/v/${i}`, headers: { "x-vector": c.send } };
    const res = await answer(request, locale);
    problemVectors.push({ raise: { validation: { where: c.where, issues: issuesOf(res, false) } }, locale, ...res });
  }
}
// A path nothing answers, under /api/v1 and outside it.
for (const locale of LOCALES) {
  problemVectors.push({ raise: { unrouted: true }, locale, ...(await answer({ method: "GET", url: "/api/v1/nothing/here" }, locale)) });
  legacyVectors.push({ raise: { unrouted: true }, locale, ...(await answer({ method: "GET", url: "/nothing/here" }, locale)) });
}
out.problems = problemVectors;
out.legacy = legacyVectors;

// ----------------------------------------------------------- the locale rule

const cookieHeaders = [
  null,
  "theta_locale=da",
  "theta_locale=en",
  "theta_locale=kl",
  "theta_locale=fr",
  "theta_locale=EN",
  "theta_locale=",
  "theta_locale=%65n",
  "theta_locale=%ZZ",
  'theta_locale="kl"',
  "other=1; theta_locale=kl",
  "theta_locale=en; theta_locale=kl",
  " theta_locale = kl ",
  "Theta_Locale=kl",
  "theta_locale=en-GB",
  "theta_locale; theta_locale=kl",
  "\ttheta_locale\t=\ten\t;",
  "a=b=c; theta_locale=en",
];
const ruleVectors: Json[] = [];
for (const account of [null, ...LOCALES]) {
  for (const header of cookieHeaders) {
    const res = await app.inject({
      method: "GET",
      url: "/api/v1/locale",
      headers: { ...(account ? { "x-vector-account-locale": account } : {}), ...(header === null ? {} : { cookie: header }) },
    });
    ruleVectors.push({ account, cookie: header, locale: JSON.parse(res.body).locale });
  }
}
out.localeRule = ruleVectors;

// ------------------------------------------------------------ the messages

/** The arguments each message that takes any is rendered with. */
const klCounts = [0, 1, 2, 3, 4, 5, 7, 9, 10, 11, 12, 13, 19, 20, 21, 30, 39, 40, 48, 50, 60, 70, 80, 90, 99, 100, 101, 113, 200, 1000, 1001, 1100, 1234, 2000, 10000, 100000, 1000000, 1234567];
const args: Record<string, Json[][]> = {
  "problems.unknownParameterNamed": [["statuss"], ["a, b"], ['q", back\\slash, æ']],
  "http.idempotencyKeyLength": [[1, 255], [16, 128]],
  "http.tooManyRequests": klCounts.map((n) => [n]),
  "http.tooManyAttempts": klCounts.map((n) => [n]),
  "shared.unnamedUser": [[7], [1234567]],
};
const messageVectors: Json[] = [];
for (const [table, messages] of Object.entries(tables)) {
  for (const [key, value] of Object.entries(messages.da)) {
    const calls = typeof value === "function" ? args[`${table}.${key}`] : [[]];
    if (!calls) throw new Error(`${table}.${key} takes arguments this script does not know; add them to \`args\``);
    for (const call of calls) {
      const sides: Record<string, Json> = {};
      for (const locale of LOCALES) {
        const side = withLocale(locale, () => (t(messages) as any)[key]);
        sides[locale] = typeof side === "function" ? side(...call) : side;
      }
      messageVectors.push({ table, key, args: call, ...sides });
    }
  }
}
out.messages = messageVectors;

// --------------------------------------- Zod issues a JSON request cannot make

const synthetic: Record<string, unknown>[] = [
  { code: "invalid_type", expected: "number", input: Number.NaN },
  { code: "invalid_type", expected: "number", input: Number.POSITIVE_INFINITY },
  { code: "invalid_type", expected: "number", input: Number.NEGATIVE_INFINITY },
  { code: "invalid_type", expected: "nan", input: 1 },
  { code: "invalid_type", expected: "date", input: "x" },
  { code: "invalid_type", expected: "string", input: new Date(0) },
  { code: "invalid_type", expected: "string", input: new Map() },
  { code: "invalid_type", expected: "set", input: new Set() },
  { code: "invalid_type", expected: "file", input: 10n },
  { code: "invalid_type", expected: "Date", input: "x" },
  { code: "invalid_type", expected: "Uint8Array", input: [] },
  { code: "invalid_type", expected: "bigint", input: () => 1 },
  { code: "invalid_value", values: [undefined] },
  { code: "invalid_value", values: [10n, "a"] },
  { code: "invalid_value", values: [] },
  { code: "invalid_value", values: [1.5, -0, 1e21, 1e-7] },
  { code: "too_big", origin: "set", maximum: 2, inclusive: true },
  { code: "too_big", origin: "map", maximum: 2, inclusive: false },
  { code: "too_big", origin: "file", maximum: 1048576, inclusive: true },
  { code: "too_big", origin: "bigint", maximum: 10n, inclusive: true },
  { code: "too_big", origin: "date", maximum: 0, inclusive: true },
  { code: "too_big", origin: "number", maximum: 5, inclusive: true, exact: true },
  { code: "too_small", origin: "set", minimum: 2, inclusive: true, exact: true },
  { code: "too_small", origin: "map", minimum: 2, inclusive: true },
  { code: "too_small", origin: "file", minimum: 1, inclusive: false },
  { code: "too_small", origin: "date", minimum: 1e21, inclusive: true },
  { code: "too_small", origin: "number", minimum: 1e-7, inclusive: false },
  ...["regex", "email", "url", "emoji", "uuid", "uuidv4", "uuidv6", "nanoid", "guid", "cuid", "cuid2", "ulid", "xid", "ksuid", "datetime", "date", "time", "duration", "ipv4", "ipv6", "mac", "cidrv4", "cidrv6", "base64", "base64url", "json_string", "e164", "credit_card", "currency_code", "iban", "jwt", "template_literal", "lowercase", "something_new"].map(
    (format) => ({ code: "invalid_format", format, ...(format === "regex" ? { pattern: "/^a$/" } : {}) }),
  ),
  { code: "invalid_key", origin: "map" },
  { code: "invalid_element", origin: "map" },
  { code: "invalid_element", origin: "set" },
  { code: "invalid_union" },
  { code: "invalid_union", options: [] },
  { code: "invalid_union", options: ["a", 1, true], discriminator: "kind" },
  { code: "invalid_union", inclusive: false },
  { code: "not_multiple_of", divisor: 3n },
  { code: "unrecognized_keys", keys: [] },
  { code: "custom" },
  { code: "a_code_zod_gains_later" },
];
out.issues = synthetic.map((issue) => {
  const full = { path: [], ...issue };
  const sides: Record<string, Json> = {};
  for (const locale of LOCALES) {
    // Through `z.config`, as a schema reaches it: config.ts chose the side.
    sides[locale] = withLocale(locale, () => z.config().localeError(full));
  }
  return { issue: rawIssue(full), ...sides };
});

// ------------------------------------------------------------------ i18n

const names = ["Anna", "Jens", "Æblø", "Skovens Venner", "Y", "y", "Å", "å", "É", "", "<strong>Bo</strong>", "<strong>Jens</strong></a>", "Jens<br", "a>b<c>", "x<a<b>", "a<b>c>", "Gruppe 13", "Gruppe 48", "Blok 100", "Blok 1000", "Vej 7B", "<b>Hold 2</b>", "Hold 0", "Nr. 123456789012345678901234567890", "٣"];
out.i18n = {
  intlTags: INTL_TAG,
  klNum: klCounts.map((n) => ({ n, out: klNum(n, "-t", "-it") })),
  klCase: names.map((name) => ({ name, out: klCase(name, "-mut", "-imut") })),
};

// One vector a line, so a changed sentence is a one-line diff.
const json = `{\n${Object.entries(out)
  .map(([key, value]) =>
    Array.isArray(value) && typeof value[0] === "object"
      ? `${JSON.stringify(key)}: [\n${value.map((v) => JSON.stringify(v)).join(",\n")}\n]`
      : `${JSON.stringify(key)}: ${JSON.stringify(value)}`,
  )
  .join(",\n")}\n}\n`;
if (process.argv.includes("--write")) {
  writeFileSync(resolve(here, "../../crates/theta-server/tests/vectors/problem-catalogue.json"), json);
}
await app.close();
// The original's modules keep handles open (pools, timers), so the process
// is ended by hand, once the pipe has taken everything.
if (process.argv.includes("--write")) process.exit(0);
process.stdout.write(json, () => process.exit(0));
