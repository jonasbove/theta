# Rust migration plan: backend (TypeScript/JavaScript)

1 package, 515 source files (95144 lines), 254 test files, 0 UI files, grouped into 55 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 17 | 38 | 0 | 0 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `src/modules/places/` | 170 | 76 | 86 | 2 | napi-rs | Async and promises (3); Dynamic typing (1); Insertion-ordered maps and object keys (1) |
| 2 | `src/modules/verification/` | 68 | 67 | 88 | 1 | napi-rs | Async and promises (8); Callback-shaped APIs (1); Exceptions (1) |
| 3 | `src/sentry.ts` | 77 | 67 | 69 | 11 | napi-rs | String offsets and slicing (4); Insertion-ordered maps and object keys (3); Async and promises (2) |
| 4 | `src/modules/documents/` | 56 | 63 | 97 | 0 | napi-rs | Dynamic typing (3) |
| 5 | `src/modules/bots/` | 72 | 63 | 93 | 0 | napi-rs | Async and promises (7); Exceptions (1); Clock and random numbers (1) |
| 6 | `src/crypto/` | 100 | 62 | 74 | 4 | napi-rs | String offsets and slicing (6); Insertion-ordered maps and object keys (2); Class inheritance (1) |
| 7 | `semgrep/` | 75 | 61 | 89 | 0 | napi-rs | Async and promises (37); Dynamic typing (1) |
| 8 | `src/server.ts` | 138 | 61 | 66 | 139 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (15); Insertion-ordered maps and object keys (1) |
| 9 | `scripts/` | 219 | 60 | 61 | 1 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (2); Insertion-ordered maps and object keys (9) |
| 10 | `src/modules/reactions/` | 156 | 55 | 74 | 0 | napi-rs | Regex features the `regex` crate lacks (2); String offsets and slicing (1); Dynamic typing (4) |

### `src/modules/places/`

170 lines in 2 files, wave 0, priority 76, readiness 86, bridge **napi-rs**.

- 1 import uses aliases or virtual modules and was not followed.
- Import cycle with src/routes/, src/modules/moderation/, src/modules/documents/, src/modules/bots/, src/experiments/messenger-import/, src/routes/v1/, src/modules/llm-bot/tools/, src/modules/llm-bot/, src/modules/feedback/, src/modules/verification/, src/modules/interop/oidc/, src/modules/interop/apps/, src/modules/interop/, src/modules/interop/verification/, src/modules/groups/, src/modules/events/, src/modules/link-previews/, src/experiments/news/, src/sentry.ts, src/modules/uploads/, src/modules/media/, src/modules/reactions/, src/schemas/, src/experiments/calls/, src/modules/notifications/, src/modules/mail/, src/modules/auth/, src/db/, src/modules/dms/, src/modules/content/, src/modules/discovery/, src/http/, src/modules/users/, src/messages/, src/lib/, src/crypto/, src/crypto/dm/, src/config.ts, src/auth/, src/data/, src/db/schema/: port them together.
- Imports `src/config.ts`, `src/http/`, `src/schemas/`: port them first, or port them together.
- 2 test files import it directly.
- Async and promises x3: `src/modules/places/search.ts:67`, `src/modules/places/search.ts:76`, `src/modules/places/search.ts:88`
- Dynamic typing x1: `src/modules/places/search.ts:99`
- Insertion-ordered maps and object keys x1: `src/modules/places/areas.ts:11`
- Number semantics x15: `src/modules/places/areas.ts:43`, `src/modules/places/areas.ts:56`, `src/modules/places/areas.ts:115`
- Exceptions x6: `src/modules/places/search.ts:72`, `src/modules/places/search.ts:75`, `src/modules/places/search.ts:84`
- JSON round-trips x1: `src/modules/places/search.ts:79`

### `src/modules/verification/`

68 lines in 3 files, wave 0, priority 67, readiness 88, bridge **napi-rs**.

- Import cycle with src/routes/, src/modules/moderation/, src/modules/documents/, src/modules/bots/, src/experiments/messenger-import/, src/routes/v1/, src/modules/llm-bot/tools/, src/modules/llm-bot/, src/modules/feedback/, src/modules/places/, src/modules/interop/oidc/, src/modules/interop/apps/, src/modules/interop/, src/modules/interop/verification/, src/modules/groups/, src/modules/events/, src/modules/link-previews/, src/experiments/news/, src/sentry.ts, src/modules/uploads/, src/modules/media/, src/modules/reactions/, src/schemas/, src/experiments/calls/, src/modules/notifications/, src/modules/mail/, src/modules/auth/, src/db/, src/modules/dms/, src/modules/content/, src/modules/discovery/, src/http/, src/modules/users/, src/messages/, src/lib/, src/crypto/, src/crypto/dm/, src/config.ts, src/auth/, src/data/, src/db/schema/: port them together.
- Imports `src/config.ts`, `src/data/`, `src/lib/`, `src/modules/mail/`: port them first, or port them together.
- 1 test file imports it directly.
- Async and promises x8: `src/modules/verification/alert.ts:16`, `src/modules/verification/alert.ts:25`, `src/modules/verification/alert.ts:29`
- Callback-shaped APIs x1: `src/modules/verification/alert.ts:22`
- Exceptions x1: `src/modules/verification/alert.ts:24`
- Clock and random numbers x1: `src/modules/verification/policy.ts:18`

### `src/sentry.ts`

77 lines in 1 file, wave 0, priority 67, readiness 69, bridge **napi-rs**.

- 1 npm dependency not in the crate table: check it by hand.
- Import cycle with src/routes/, src/modules/moderation/, src/modules/documents/, src/modules/bots/, src/experiments/messenger-import/, src/routes/v1/, src/modules/llm-bot/tools/, src/modules/llm-bot/, src/modules/feedback/, src/modules/places/, src/modules/verification/, src/modules/interop/oidc/, src/modules/interop/apps/, src/modules/interop/, src/modules/interop/verification/, src/modules/groups/, src/modules/events/, src/modules/link-previews/, src/experiments/news/, src/modules/uploads/, src/modules/media/, src/modules/reactions/, src/schemas/, src/experiments/calls/, src/modules/notifications/, src/modules/mail/, src/modules/auth/, src/db/, src/modules/dms/, src/modules/content/, src/modules/discovery/, src/http/, src/modules/users/, src/messages/, src/lib/, src/crypto/, src/crypto/dm/, src/config.ts, src/auth/, src/data/, src/db/schema/: port them together.
- Imports `src/config.ts`, `src/http/`: port them first, or port them together.
- 11 test files import it directly.
- String offsets and slicing x4: `src/sentry.ts:126`, `src/sentry.ts:127`, `src/sentry.ts:154`
- Insertion-ordered maps and object keys x3: `src/sentry.ts:100`, `src/sentry.ts:131`
- Async and promises x2: `src/sentry.ts:187`, `src/sentry.ts:190`
- State outside the arguments (globals, environment) x1: `src/sentry.ts:81`
- Exceptions x1: `src/sentry.ts:189`

### `src/modules/documents/`

56 lines in 2 files, wave 0, priority 63, readiness 97, bridge **napi-rs**.

- Import cycle with src/routes/, src/modules/moderation/, src/modules/bots/, src/experiments/messenger-import/, src/routes/v1/, src/modules/llm-bot/tools/, src/modules/llm-bot/, src/modules/feedback/, src/modules/places/, src/modules/verification/, src/modules/interop/oidc/, src/modules/interop/apps/, src/modules/interop/, src/modules/interop/verification/, src/modules/groups/, src/modules/events/, src/modules/link-previews/, src/experiments/news/, src/sentry.ts, src/modules/uploads/, src/modules/media/, src/modules/reactions/, src/schemas/, src/experiments/calls/, src/modules/notifications/, src/modules/mail/, src/modules/auth/, src/db/, src/modules/dms/, src/modules/content/, src/modules/discovery/, src/http/, src/modules/users/, src/messages/, src/lib/, src/crypto/, src/crypto/dm/, src/config.ts, src/auth/, src/data/, src/db/schema/: port them together.
- Imports `src/data/`, `src/modules/groups/`, `src/modules/media/`, `src/modules/users/`, `src/schemas/`: port them first, or port them together.
- Dynamic typing x3: `src/modules/documents/capabilities.ts:41`, `src/modules/documents/capabilities.ts:49`, `src/modules/documents/serialize.ts:50`

### `src/modules/bots/`

72 lines in 3 files, wave 0, priority 63, readiness 93, bridge **napi-rs**.

- Import cycle with src/routes/, src/modules/moderation/, src/modules/documents/, src/experiments/messenger-import/, src/routes/v1/, src/modules/llm-bot/tools/, src/modules/llm-bot/, src/modules/feedback/, src/modules/places/, src/modules/verification/, src/modules/interop/oidc/, src/modules/interop/apps/, src/modules/interop/, src/modules/interop/verification/, src/modules/groups/, src/modules/events/, src/modules/link-previews/, src/experiments/news/, src/sentry.ts, src/modules/uploads/, src/modules/media/, src/modules/reactions/, src/schemas/, src/experiments/calls/, src/modules/notifications/, src/modules/mail/, src/modules/auth/, src/db/, src/modules/dms/, src/modules/content/, src/modules/discovery/, src/http/, src/modules/users/, src/messages/, src/lib/, src/crypto/, src/crypto/dm/, src/config.ts, src/auth/, src/data/, src/db/schema/: port them together.
- Imports `src/data/`, `src/http/`, `src/modules/llm-bot/tools/`, `src/modules/users/`, `src/schemas/`: port them first, or port them together.
- Async and promises x7: `src/modules/bots/gate.ts:26`, `src/modules/bots/gate.ts:30`, `src/modules/bots/lifecycle.ts:27`
- Exceptions x1: `src/modules/bots/gate.ts:31`
- Clock and random numbers x1: `src/modules/bots/lifecycle.ts:55`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. @theta/backend (`.`, node, 254 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `src/modules/documents/` | ready | 56 | 97 | napi-rs | Dynamic typing (3) |
| 0 | `src/modules/bots/` | ready | 72 | 93 | napi-rs | Async and promises (7); Exceptions (1) |
| 0 | `semgrep/` | ready | 75 | 89 | napi-rs | Async and promises (37); Dynamic typing (1) |
| 0 | `src/modules/verification/` | ready | 68 | 88 | napi-rs | Async and promises (8); Callback-shaped APIs (1) |
| 0 | `src/modules/places/` | ready | 170 | 86 | napi-rs | Async and promises (3); Dynamic typing (1) |
| 0 | `src/routes/` | caution | 132 | 79 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `src/crypto/` | ready | 100 | 74 | napi-rs | String offsets and slicing (6); Insertion-ordered maps and object keys (2) |
| 0 | `src/modules/reactions/` | ready | 156 | 74 | napi-rs | Regex features the `regex` crate lacks (2); String offsets and slicing (1) |
| 0 | `src/sentry.ts` | ready | 77 | 69 | napi-rs | String offsets and slicing (4); Insertion-ordered maps and object keys (3) |
| 0 | `src/modules/users/` | ready | 255 | 61 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (1) |
| 0 | `src/modules/moderation/` | ready | 546 | 60 | napi-rs | Async and promises (37); Dynamic typing (27) |
| 0 | `src/experiments/messenger-import/` | caution | 690 | 50 | napi-rs | Date parsing (1); Async and promises (86) |
| 0 | `src/modules/auth/` | ready | 351 | 50 | napi-rs | String offsets and slicing (6); Regex features the `regex` crate lacks (1) |
| 0 | `src/modules/llm-bot/tools/` | caution | 395 | 44 | napi-rs | Date parsing (8); String offsets and slicing (3) |
| 0 | `src/modules/interop/verification/` | caution | 573 | 43 | napi-rs | Date parsing (1); Async and promises (51) |
| 0 | `src/modules/discovery/` | caution | 427 | 42 | napi-rs | Date parsing (5); String offsets and slicing (4) |
| 0 | `src/modules/interop/` | caution | 588 | 42 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 0 | `src/config.ts` | caution | 543 | 40 | napi-rs | Regex features the `regex` crate lacks (3); Date parsing (3) |
| 0 | `src/experiments/calls/` | caution | 756 | 39 | napi-rs | Date parsing (1); Async and promises (108) |
| 0 | `src/modules/link-previews/` | caution | 507 | 39 | napi-rs | Regex features the `regex` crate lacks (5); String offsets and slicing (3) |
| 0 | `src/modules/interop/oidc/` | caution | 671 | 38 | napi-rs | String offsets and slicing (1); Date parsing (1) |
| 0 | `src/crypto/dm/` | caution | 558 | 32 | napi-rs | String offsets and slicing (3); Async and promises (49) |
| 0 | `src/modules/interop/apps/` | caution | 921 | 30 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `src/modules/feedback/` | caution | 853 | 28 | napi-rs | Intl and locale-aware strings (2); String offsets and slicing (1) |
| 0 | `src/db/schema/` | caution | 3112 | 26 | napi-rs | Clock and random numbers (1) |
| 0 | `src/modules/llm-bot/` | caution | 720 | 26 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (2) |
| 0 | `src/modules/media/` | caution | 622 | 23 | napi-rs | Regex features the `regex` crate lacks (6); String offsets and slicing (4) |
| 0 | `src/experiments/news/` | caution | 1182 | 16 | napi-rs | Date parsing (6); Regex features the `regex` crate lacks (5) |
| 0 | `src/modules/groups/` | caution | 1090 | 13 | napi-rs | Regex features the `regex` crate lacks (4); String offsets and slicing (2) |
| 0 | `src/modules/events/` | caution | 982 | 9 | napi-rs | Intl and locale-aware strings (7); Date parsing (7) |
| 0 | `src/auth/` | caution | 949 | 0 | napi-rs | Regex features the `regex` crate lacks (15); String offsets and slicing (9) |
| 0 | `src/data/` | caution | 25594 | 0 | napi-rs | String offsets and slicing (46); Date parsing (45) |
| 0 | `src/db/` | caution | 1283 | 0 | napi-rs | String offsets and slicing (1); Date parsing (1) |
| 0 | `src/http/` | caution | 2172 | 0 | napi-rs | String offsets and slicing (21); Regex features the `regex` crate lacks (2) |
| 0 | `src/lib/` | caution | 1205 | 0 | napi-rs | String offsets and slicing (28); Regex features the `regex` crate lacks (10) |
| 0 | `src/messages/` | caution | 3104 | 0 | napi-rs | String offsets and slicing (7); Intl and locale-aware strings (2) |
| 0 | `src/modules/content/` | caution | 1655 | 0 | napi-rs | Regex features the `regex` crate lacks (18); String offsets and slicing (11) |
| 0 | `src/modules/dms/` | caution | 1034 | 0 | napi-rs | String offsets and slicing (7); Regex features the `regex` crate lacks (6) |
| 0 | `src/modules/mail/` | caution | 1538 | 0 | napi-rs | String offsets and slicing (9); Regex features the `regex` crate lacks (2) |
| 0 | `src/modules/notifications/` | caution | 7670 | 0 | napi-rs | String offsets and slicing (25); Date parsing (24) |
| 0 | `src/modules/uploads/` | caution | 2839 | 0 | napi-rs | String offsets and slicing (11); Intl and locale-aware strings (1) |
| 0 | `src/routes/v1/` | caution | 20984 | 0 | napi-rs | Date parsing (25); String offsets and slicing (20) |
| 0 | `src/schemas/` | caution | 3985 | 0 | napi-rs | Regex features the `regex` crate lacks (7); String offsets and slicing (1) |
| 1 | `src/worker.ts` | ready | 75 | 86 | napi-rs | String offsets and slicing (1); Async and promises (7) |
| 1 | `src/bunny-migration-main.ts` | ready | 48 | 85 | napi-rs | String offsets and slicing (1); Async and promises (7) |
| 1 | `src/routes/webhooks/` | caution | 95 | 74 | napi-rs | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 1 | `tools/feed-bench/` | ready | 139 | 63 | napi-rs | String offsets and slicing (5); Regex features the `regex` crate lacks (1) |
| 1 | `tools/body-blocks/` | caution | 501 | 35 | napi-rs | String offsets and slicing (14); Regex features the `regex` crate lacks (14) |
| 1 | `tools/render-audit/` | caution | 648 | 20 | napi-rs | Regex features the `regex` crate lacks (40); String offsets and slicing (30) |
| 2 | `src/server.ts` | ready | 138 | 66 | napi-rs | Regex features the `regex` crate lacks (1); Async and promises (15) |
| 3 | `src/index.ts` | ready | 90 | 91 | napi-rs | Async and promises (12); State outside the arguments (globals, environment) (1) |
| 3 | `scripts/` | ready | 219 | 61 | napi-rs | String offsets and slicing (2); Regex features the `regex` crate lacks (2) |
| 3 | `tools/seed-local/` | caution | 518 | 39 | napi-rs | Date parsing (4); Intl and locale-aware strings (2) |
| 3 | `tools/` | caution | 777 | 37 | napi-rs | String offsets and slicing (9); Date parsing (1) |
| 3 | `tools/perf-verify/` | caution | 636 | 15 | napi-rs | String offsets and slicing (25); Async and promises (120) |

## npm dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `@aws-sdk/client-s3` | 2 | ? | unknown |  |
| `@prometheus-io/client` | 2 | ? | unknown |  |
| `fastify-type-provider-zod` | 2 | ? | unknown |  |
| `@aws-sdk/lib-storage` | 1 | ? | unknown |  |
| `@aws-sdk/s3-request-presigner` | 1 | ? | unknown |  |
| `@fastify/cookie` | 1 | ? | unknown |  |
| `@fastify/cors` | 1 | ? | unknown |  |
| `@fastify/multipart` | 1 | ? | unknown |  |
| `@fastify/rate-limit` | 1 | ? | unknown |  |
| `@fastify/swagger` | 1 | ? | unknown |  |
| `@sentry/node` | 1 | ? | unknown |  |
| `argon2` | 1 | ? | unknown |  |
| `drizzle-kit` | 1 | ? | unknown |  |
| `livekit-server-sdk` | 1 | ? | unknown |  |
| `nodemailer` | 1 | ? | unknown |  |
| `oidc-provider` | 1 | ? | unknown |  |
| `pg-boss` | 1 | ? | unknown |  |
| `pino-std-serializers` | 1 | ? | unknown |  |
| `sanitize-html` | 1 | ? | unknown |  |
| `yazl` | 1 | ? | unknown |  |
| `zod` | 13 | serde, garde | partial | Schemas become types plus validation; error messages will differ. |
| `drizzle-orm` | 7 | sqlx, diesel, sea-orm | partial | an ORM's dynamic queries need redesign |
| `markdown-it` | 2 | pulldown-cmark, comrak | partial | The HTML differs by flavour and plugins: compare on your own documents. |
| `fast-xml-parser` | 1 | quick-xml | partial | The first two return JS objects; quick-xml is a pull parser, so the result shape is yours to build. |
| `fastify` | 1 | axum | partial | Middleware ports by hand. |
| `postgres` | 7 | tokio-postgres, sqlx | good |  |
| `jose` | 1 | jsonwebtoken | good |  |
| `sharp` | 1 | image | good |  |
| `undici` | 1 | reqwest | good |  |

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config, in the original language's regex syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **Intl and locale-aware strings** (High): `Intl.Segmenter`, `Intl.Collator`, `normalize` and the `toLocale*` methods run on the engine's ICU data. ICU4X (`icu_segmenter`, `icu_collator`, `icu_normalizer`) covers them, but engines still differ at the edges: V8 splits a katakana compound such as "ドラゴンクエスト" with its CJK dictionary where ICU4X keeps it whole. Record CJK, Thai and accented inputs, and list a difference you accept in `known-diffs.jsonl`.
- **Date parsing** (High): `Date.parse` and `new Date(string)` accept implementation-defined formats: V8 takes `Wed, 25 Nov 2026 10:00:00 GMT`, `May 1, 21` and `Wed Sep 1 2021 08:43:51 (Coordinated Universal Time)`, rolls `2026-02-30` over to 2 March, and reads a date-time without a zone in local time. No crate parses the same set. Port the formats the data really holds, and test them with a generator of date strings, not only the recorded cases: dates inside other encodings rarely come out of `record` or `fuzz`.
- **URL and encoding APIs** (Medium): `new URL` and `URLSearchParams` follow the WHATWG URL standard: the `url` crate does too (`host` with a default port dropped, IDNA to Punycode, `query_pairs` for `searchParams`). `atob` validates its input before decoding, `TextDecoder` replaces bad UTF-8 and drops a leading BOM, `btoa` takes Latin-1: port each exactly, and record malformed inputs.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.

## Whole app

Shape: **server**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| `scripts/generate-boundaries.mjs` | cli | `#!/usr/bin/env node` at scripts/generate-boundaries.mjs:1 |
| `src/index.ts` | server | `.listen(` at src/index.ts:203 |
| `src/lib/metrics-server.ts` | server | `createServer(` at src/lib/metrics-server.ts:18 |
| `src/routes/v1/uploads.ts` | server | `.listen(` at src/routes/v1/uploads.ts:337 |
| `tools/perf-verify/concurrency.ts` | server | `.listen(` at tools/perf-verify/concurrency.ts:50 |
| `tools/perf-verify/feed-only.ts` | server | `.listen(` at tools/perf-verify/feed-only.ts:48 |
| `tools/perf-verify/http-bench.ts` | server | `.listen(` at tools/perf-verify/http-bench.ts:169 |
| `tools/perf-verify/query-count.ts` | server | `.listen(` at tools/perf-verify/query-count.ts:42 |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `@aws-sdk/client-s3` | yes | 2 | ? | unknown |  |
| `@prometheus-io/client` | yes | 2 | ? | unknown |  |
| `fastify-type-provider-zod` | yes | 2 | ? | unknown |  |
| `@aws-sdk/lib-storage` | yes | 1 | ? | unknown |  |
| `@aws-sdk/s3-request-presigner` | yes | 1 | ? | unknown |  |
| `@fastify/cookie` | yes | 1 | ? | unknown |  |
| `@fastify/cors` | yes | 1 | ? | unknown |  |
| `@fastify/multipart` | yes | 1 | ? | unknown |  |
| `@fastify/rate-limit` | yes | 1 | ? | unknown |  |
| `@fastify/swagger` | yes | 1 | ? | unknown |  |
| `@sentry/node` | yes | 1 | ? | unknown |  |
| `argon2` | yes | 1 | ? | unknown |  |
| `drizzle-kit` | no | 1 | ? | unknown |  |
| `livekit-server-sdk` | yes | 1 | ? | unknown |  |
| `nodemailer` | yes | 1 | ? | unknown |  |
| `oidc-provider` | yes | 1 | ? | unknown |  |
| `pg-boss` | yes | 1 | ? | unknown |  |
| `pino-std-serializers` | yes | 1 | ? | unknown |  |
| `sanitize-html` | yes | 1 | ? | unknown |  |
| `yazl` | yes | 1 | ? | unknown |  |
| `web-push` | yes | 0 | ? | unknown |  |
| `zod` | yes | 13 | serde, garde | partial | Schemas become types plus validation; error messages will differ. |
| `drizzle-orm` | yes | 7 | sqlx, diesel, sea-orm | partial | an ORM's dynamic queries need redesign |
| `markdown-it` | yes | 2 | pulldown-cmark, comrak | partial | The HTML differs by flavour and plugins: compare on your own documents. |
| `fast-xml-parser` | yes | 1 | quick-xml | partial | The first two return JS objects; quick-xml is a pull parser, so the result shape is yours to build. |
| `fastify` | yes | 1 | axum | partial | Middleware ports by hand. |
| `postgres` | yes | 7 | tokio-postgres, sqlx | good |  |
| `jose` | yes | 1 | jsonwebtoken | good |  |
| `sharp` | yes | 1 | image | good |  |
| `undici` | yes | 1 | reqwest | good |  |

### Pieces, in port order

- wave 0: `semgrep/` (75 lines)
- wave 0: `src/auth/`, `src/config.ts`, `src/crypto/`, `src/crypto/dm/`, `src/data/`, `src/db/`, `src/db/schema/`, `src/experiments/calls/`, `src/experiments/messenger-import/`, `src/experiments/news/`, `src/http/`, `src/lib/`, `src/messages/`, `src/modules/auth/`, `src/modules/bots/`, `src/modules/content/`, `src/modules/discovery/`, `src/modules/dms/`, `src/modules/documents/`, `src/modules/events/`, `src/modules/feedback/`, `src/modules/groups/`, `src/modules/interop/`, `src/modules/interop/apps/`, `src/modules/interop/oidc/`, `src/modules/interop/verification/`, `src/modules/link-previews/`, `src/modules/llm-bot/`, `src/modules/llm-bot/tools/`, `src/modules/mail/`, `src/modules/media/`, `src/modules/moderation/`, `src/modules/notifications/`, `src/modules/places/`, `src/modules/reactions/`, `src/modules/uploads/`, `src/modules/users/`, `src/modules/verification/`, `src/routes/`, `src/routes/v1/`, `src/schemas/`, `src/sentry.ts`, tangled: one piece (91185 lines)
- wave 1: `src/bunny-migration-main.ts` (48 lines)
- wave 1: `src/routes/webhooks/` (95 lines)
- wave 1: `src/worker.ts` (75 lines)
- wave 1: `tools/body-blocks/` (501 lines)
- wave 1: `tools/feed-bench/` (139 lines)
- wave 1: `tools/render-audit/` (648 lines)
- wave 2: `src/server.ts` (138 lines)
- wave 3: `scripts/` (219 lines)
- wave 3: `src/index.ts` (90 lines)
- wave 3: `tools/` (777 lines)
- wave 3: `tools/perf-verify/` (636 lines)
- wave 3: `tools/seed-local/` (518 lines)

### Decisions for the user

**D1** (shape): The app is a server, entered through scripts/generate-boundaries.mjs, src/index.ts, src/lib/metrics-server.ts, src/routes/v1/uploads.ts, tools/perf-verify/concurrency.ts, tools/perf-verify/feed-only.ts, tools/perf-verify/http-bench.ts, tools/perf-verify/query-count.ts. Port every entry point, in that shape?

> Yes: an axum front door (`app front-door`) takes the server over first

**D2** (dependency @aws-sdk/client-s3): Which crate replaces @aws-sdk/client-s3 (used by 2 units)?

> Research it against primary sources into rust/research/@aws-sdk-client-s3.md before porting what uses it

**D3** (dependency @prometheus-io/client): Which crate replaces @prometheus-io/client (used by 2 units)?

> Research it against primary sources into rust/research/@prometheus-io-client.md before porting what uses it

**D4** (dependency fastify-type-provider-zod): Which crate replaces fastify-type-provider-zod (used by 2 units)?

> Research it against primary sources into rust/research/fastify-type-provider-zod.md before porting what uses it

**D5** (dependency @aws-sdk/lib-storage): Which crate replaces @aws-sdk/lib-storage (used by 1 unit)?

> Research it against primary sources into rust/research/@aws-sdk-lib-storage.md before porting what uses it

**D6** (dependency @aws-sdk/s3-request-presigner): Which crate replaces @aws-sdk/s3-request-presigner (used by 1 unit)?

> Research it against primary sources into rust/research/@aws-sdk-s3-request-presigner.md before porting what uses it

**D7** (dependency @fastify/cookie): Which crate replaces @fastify/cookie (used by 1 unit)?

> Research it against primary sources into rust/research/@fastify-cookie.md before porting what uses it

**D8** (dependency @fastify/cors): Which crate replaces @fastify/cors (used by 1 unit)?

> Research it against primary sources into rust/research/@fastify-cors.md before porting what uses it

**D9** (dependency @fastify/multipart): Which crate replaces @fastify/multipart (used by 1 unit)?

> Research it against primary sources into rust/research/@fastify-multipart.md before porting what uses it

**D10** (dependency @fastify/rate-limit): Which crate replaces @fastify/rate-limit (used by 1 unit)?

> Research it against primary sources into rust/research/@fastify-rate-limit.md before porting what uses it

**D11** (dependency @fastify/swagger): Which crate replaces @fastify/swagger (used by 1 unit)?

> Research it against primary sources into rust/research/@fastify-swagger.md before porting what uses it

**D12** (dependency @sentry/node): Which crate replaces @sentry/node (used by 1 unit)?

> Research it against primary sources into rust/research/@sentry-node.md before porting what uses it

**D13** (dependency argon2): Which crate replaces argon2 (used by 1 unit)?

> Research it against primary sources into rust/research/argon2.md before porting what uses it

**D14** (dependency drizzle-kit): Which crate replaces drizzle-kit (used by 1 unit)?

> Research it against primary sources into rust/research/drizzle-kit.md before porting what uses it

**D15** (dependency livekit-server-sdk): Which crate replaces livekit-server-sdk (used by 1 unit)?

> Research it against primary sources into rust/research/livekit-server-sdk.md before porting what uses it

**D16** (dependency nodemailer): Which crate replaces nodemailer (used by 1 unit)?

> Research it against primary sources into rust/research/nodemailer.md before porting what uses it

**D17** (dependency oidc-provider): Which crate replaces oidc-provider (used by 1 unit)?

> Research it against primary sources into rust/research/oidc-provider.md before porting what uses it

**D18** (dependency pg-boss): Which crate replaces pg-boss (used by 1 unit)?

> Research it against primary sources into rust/research/pg-boss.md before porting what uses it

**D19** (dependency pino-std-serializers): Which crate replaces pino-std-serializers (used by 1 unit)?

> Research it against primary sources into rust/research/pino-std-serializers.md before porting what uses it

**D20** (dependency sanitize-html): Which crate replaces sanitize-html (used by 1 unit)?

> Research it against primary sources into rust/research/sanitize-html.md before porting what uses it

**D21** (dependency yazl): Which crate replaces yazl (used by 1 unit)?

> Research it against primary sources into rust/research/yazl.md before porting what uses it

**D22** (dependency web-push): Which crate replaces web-push (declared, no unit imports it)?

> Research it against primary sources into rust/research/web-push.md before porting what uses it

**D23** (dependency zod): zod maps to serde, garde only in part (used by 13 units; Schemas become types plus validation; error messages will differ). Use it?

> Use serde, garde, and record cases for the behavior it does not cover

**D24** (dependency drizzle-orm): drizzle-orm maps to sqlx, diesel, sea-orm only in part (used by 7 units; an ORM's dynamic queries need redesign). Use it?

> Use sqlx, diesel, sea-orm, and record cases for the behavior it does not cover

**D25** (dependency markdown-it): markdown-it maps to pulldown-cmark, comrak only in part (used by 2 units; The HTML differs by flavour and plugins: compare on your own documents). Use it?

> Use pulldown-cmark, comrak, and record cases for the behavior it does not cover

**D26** (dependency fast-xml-parser): fast-xml-parser maps to quick-xml only in part (used by 1 unit; The first two return JS objects; quick-xml is a pull parser, so the result shape is yours to build). Use it?

> Use quick-xml, and record cases for the behavior it does not cover

**D27** (dependency fastify): fastify maps to axum only in part (used by 1 unit; Middleware ports by hand). Use it?

> Use axum, and record cases for the behavior it does not cover

**D28** (tangled units): src/auth/, src/config.ts, src/crypto/, src/crypto/dm/, src/data/, src/db/, src/db/schema/, src/experiments/calls/, src/experiments/messenger-import/, src/experiments/news/, src/http/, src/lib/, src/messages/, src/modules/auth/, src/modules/bots/, src/modules/content/, src/modules/discovery/, src/modules/dms/, src/modules/documents/, src/modules/events/, src/modules/feedback/, src/modules/groups/, src/modules/interop/, src/modules/interop/apps/, src/modules/interop/oidc/, src/modules/interop/verification/, src/modules/link-previews/, src/modules/llm-bot/, src/modules/llm-bot/tools/, src/modules/mail/, src/modules/media/, src/modules/moderation/, src/modules/notifications/, src/modules/places/, src/modules/reactions/, src/modules/uploads/, src/modules/users/, src/modules/verification/, src/routes/, src/routes/v1/, src/schemas/, src/sentry.ts import each other (91185 lines). Port them as one piece?

> Yes: one piece in wave 0, no glue between its parts

