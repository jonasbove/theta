# The Rust port

This fork (`jonasbove/theta`, branch `rust-port`) ports Theta's Fastify/TypeScript
backend to Rust and grows an egui client beside the Next.js app, one slice at a
time, until both are at full parity with upstream. Parity is measured by tools,
not claimed: [`PARITY.md`](../../PARITY.md) has one row per thing to port and says
which gate proved each one.

Baseline: upstream `v2026.12.01` (`1baff45`). `main` on the fork stays a clean
mirror of upstream; everything here lives on `rust-port`, in new top-level
paths (`rust/`, `PARITY.md`, `GLOSSARY.md`, `CLAUDE.md`, `.claude/skills/`,
`rust/docs/` (this file, `adr/`, `handoffs/`), `docs/agents/`,
`.github/workflows/rust-port.yml`, `backend/test/fork-over-http/`,
`next-app/e2e-fork/`). Upstream
files are edited in five places. `backend/vitest.config.ts` gets one more
`setupFiles` entry, and only when `THETA_SUITE_OVER_HTTP` is set
([ADR 0007](adr/0007-the-originals-test-suite-runs-over-http.md)). And for the
state the two processes share
([ADR 0006](adr/0006-shared-state-lives-in-postgres.md)): a migration
(`backend/drizzle/0183_shared_state.sql` with its journal entry and snapshot),
`backend/src/db/shared-state.ts` and its test, and marked fork-only hunks in
`backend/src/http/rate-limit.ts` (an import and one option) and
`backend/src/auth/session-cache.ts` (an import, two calls and one private
function), all behind `THETA_SHARED_STATE=postgres`; unset, the original is
upstream's. For the replay's writes (#126): `backend/src/fork-jobs-cron.ts` and
its test, and a marked fork-only import and call in `backend/src/index.ts`,
behind `THETA_JOBS_CRON=off` (the queue works, no cron schedule is installed);
unset, the original schedules as upstream.
And against committed session tokens
([#134](https://github.com/jonasbove/theta/issues/134)): `.gitleaks.toml`
gains the `theta-session-token` and `theta-session-bearer` rules and their
allowlists, all limited to `rust/`, and `scripts/git-hooks/pre-commit` runs
gitleaks on a staged change to `rust/` (so the hook checks more than the
ratchets CONVENTIONS.md describes, on the fork only). Upstream has no
`rust/`, so neither ever fires there.

## Architecture

```
            ┌───────────────── front door (rust/app, axum) ─────────────────┐
 client ──▶ │ wired route?  yes ─▶ theta-server (Rust) ──┐                  │
            │               no  ─▶ proxy ─▶ Fastify (original, unchanged)   │
            └────────────────────────────────────────────┼──────────────────┘
                                                         ▼
                                              one Postgres, one schema
                                    (Drizzle is the only migration owner)
```

- **Backend: a path-based strangler.** The front door owns the listening port.
  It was scaffolded by [Rust Anything](https://rustanything.ai)
  (`app front-door`) and routes are moved over one at a time (`app wire`). A
  route that is not wired, and any request a wired handler cannot answer (it
  returns an error instead of a response), goes to the original.
- **Shared state lives in Postgres.** The request limiter's counters are rows
  both processes count through one SQL function, and a session forgotten in
  one process is announced to the other on a Postgres channel, so a request
  answered by Rust and one answered by the original spend the same allowance
  and a sign-out reaches both caches
  ([ADR 0006](adr/0006-shared-state-lives-in-postgres.md)). The front door
  reaches a wired route's handler through `theta_server::request::answer`
  (`wired::Route::answer`), which resolves the session and counts the request
  before the handler runs.
- **`rust/crates/theta-server`** is the port itself: a library with no socket
  of its own. Each module names the TypeScript it was ported from.
- **A wired route is declared once**, as a row of `WIRED` in
  `theta-server/src/wired.rs`: the operation it answers (method and path as
  `backend/openapi.json` keys them), whether its session may come from the
  session cache, and its handler. The front door reads the
  operation's path and query parameters from the document (`openapi.rs`, the
  document is compiled in) and derives the fallback rules from them: a query
  key the operation does not declare, or a value its schema refuses, goes to
  the original, which answers the 400 in its own words. The rules that are the
  original's router and hooks rather than its schemas (a percent-escape, a
  path parameter over 100 characters, a 1 to 14 digit id that may be a legacy
  id, credential headers outside ASCII, `Origin` when CORS is configured)
  hold for every wired route and are written once in the same module.
- **A refusal is raised by name.** `theta-server/src/problem.rs` holds the
  original's whole problem catalogue: every code, its status and its sentence
  in Danish, English and Greenlandic. A handler answers
  `Problem::NotFound.into_response(locale, &request_id)`, or adds to a code
  with `.detail()` (a sentence of its own, fields, a retry hint); it cannot
  make up a code, and a slice does not edit the catalogue. The sentences a
  slice needs that are its own area's implement `Localized` in the slice's
  module; the ones every area shares are in `theta-server/src/messages/`.
  When upstream adds a code or changes a sentence, the catalogue test fails
  and says how to regenerate the vectors.
- **A collection is cursor-paged, one way.** `theta-server/src/paging.rs` is
  the original's `cursor.ts`: a handler names its collection and everything
  that decides its rows and order (`Cursors::of`), reads `?cursor=` with
  `decode` (every bad cursor is the one `400 cursorMismatch`), asks the
  database for one row more than the page, and answers with `ok_page`. The
  sort key travels as text and the handler casts it in its own query. A
  cursor is signed under the `cursor` key of the active key id
  (`THETA_ACTIVE_KEY_ID`), so either process reads the other's; the paging
  test runs the original to prove it, in both directions.
- **The privacy model is the first constraint.** A Rust handler accepts the
  session Fastify issued (the `_t` cookie or `Authorization: Bearer`, hashed
  with the same HKDF/HMAC key ring, looked up in the same `sessions` table,
  with the same `last_seen_at` stamping) and runs every query in a transaction
  that has `set_config('app.user_id', <viewer>, true)`, which is what the RLS
  policies key on. It connects as the unprivileged `theta_app` role and
  refuses to start as a role that bypasses RLS.
- **Web: Dioxus, same-origin.** `rust/crates/theta-web` renders next-app's
  pages on the server and hydrates them to wasm (ADR 0009). The front door
  links its server half and answers a GET of one of its page paths (and of
  its bundle under `/assets`, `/wasm`, `/css`) itself; every other method on
  those paths goes to the original. It is off unless `DIOXUS_PUBLIC_PATH`
  names a bundle `rust/scripts/web/build.sh` built, so the recordings and the
  suite never see it. While rendering, a page asks `/api/v1` of the front
  door over loopback as the browser (its `Cookie` forwarded, its address in
  `X-Forwarded-For`); in the browser it asks its own origin. A write from a
  page the front door served carries an `Origin` equal to its `Host`, and a
  front door that serves pages passes that `Host` on, so the original's
  same-origin rule holds (one that does not leaves every request as it was).
- **Frontend: a parallel client.** egui cannot replace Next.js page by page, so
  `rust/crates/theta-egui` (with `theta-types` and `theta-client`) is a second
  client of the same `/api/v1`. It builds for the desktop and for
  `wasm32-unknown-unknown`; the web build is the eventual replacement for
  `next-app`. Its README states what egui cannot yet do for web accessibility.

## Layout

| Path | What |
| --- | --- |
| `rust/Cargo.toml`, `rust/crates/*` | The cargo workspace: `theta-server`, `theta-types`, `theta-client`, `theta-egui` |
| `rust/app/` | The front door (its own cargo package; generated once, then ours) |
| `rust/app-cases/` | The READS recording: `inputs.jsonl`, `http/*` cases, `fixtures/` (the database snapshot), `replay-report.md`, `replay-routes.md` |
| `rust/writes/` | The WRITES recording (paced, with mail and push effects) |
| `rust/scripts/replay/` | Snapshot, reset, dump, record and launch scripts |
| `rust/scripts/suite/` | The original's test suite over HTTP: the gate (`over-http.sh`), the list of test files and what each is (`files.tsv`), the original's launcher for it |
| `backend/test/fork-over-http/` | Fork-only: what `buildServer()` is in a test when `THETA_SUITE_OVER_HTTP` is set (a front door, and `inject()` over a socket) |
| `rust/scripts/parity/` | The generator and inventories behind `PARITY.md`, and `problem-vectors.mts`: the original's problem catalogue, messages and locale rule as vectors (`theta-server/tests/vectors/problem-catalogue.json`), which the catalogue test runs to hold Rust to them; and `cursor-vectors.mts`, the same for the original's cursors (`theta-server/tests/vectors/cursor.json`, `tests/paging.rs`), with a `--decode` mode that reads cursors Rust minted |
| `rust/crates/theta-web/` | The web pages (Dioxus 0.7.10): `src/` the pages, `src/messages.json` and `public/css/tokens.css` generated from next-app |
| `rust/scripts/web/` | The web's scripts: `build.sh` (the bundle, `dx`), `serve.sh` (the front door with the pages, on a clone of the snapshot), `e2e.sh` (the frontend gate), `messages.mjs` and `tokens.mjs` (next-app's words and colours) |
| `next-app/e2e-fork/` | Fork-only: the frontend gate's Playwright specs, run against next-app and against Dioxus |
| `rust/scripts/dm/` | The original's DM cipher as a filter (`original-cipher.mts`): the DM crypto tests run it to compare Rust with the TypeScript it was ported from |
| `rust/scripts/body/` | The scripts that have the original compute the body renderer's vectors (`rust/crates/theta-server/tests/body/`) and data tables |
| `rust/scripts/notifications/` | The scripts that have the original compute the notification catalogue's registry and vectors (`rust/crates/theta-server/tests/notification_catalogue/`) |
| `rust/docs/` | This file, the decision records (`adr/`) and the run handoffs (`handoffs/`) |
| `rust/analysis/` | `rust-anything analyze --whole-app` output for `backend/` |

## The gates

| Gate | Command | Proves |
| --- | --- | --- |
| Canary | `rust-anything app replay .` and `… replay rust/writes` | The original still answers its own recording. If this fails, the recording is stale; fix that before reading anything else. |
| Replay | `bash rust/scripts/replay/replay.sh reads` and `… replay.sh writes` (each is `rust-anything app replay <recording> --build "bash …/front-door.sh <mode>"` plus the routes file) | The front door answers every recorded request with the same status, headers, body, outbound mail/HTTP and database state. `replay-report.md` has the fallback rate, the share still answered by Fastify; `replay-routes.md` beside it names the routes: which were answered by Rust, which fell back, and which cases of a wired route fell back. |
| Suite over HTTP | `bash rust/scripts/suite/over-http.sh wired` while porting, `… over-http.sh all` before a pull request and in CI | The original's own backend tests pass with every `app.inject()` sent to a front door, each test file on the suite's usual throwaway database. `files.tsv` has a row per test file and says what each is (`http` files are the gate; see [The suite over HTTP](#the-suite-over-http)). The run refuses to start when the list and `backend/test` disagree, and fails when a wired route got no answer from Rust; it prints, per wired route, how many of the suite's requests Rust answered and how many fell back. `wired` runs the `http` files that ask for a wired route. |
| Slice tests | `cd rust && cargo test --workspace` | The problem catalogue, every message in three languages and the locale rule against vectors the original computes (needs `node` and `backend/node_modules`); cursors, fingerprints and the `page` object against the original's `cursor.ts` in both directions; who reads a group's rules, `can`, and cursor chaining; session carriers and edge cases, the RLS viewer not outliving its transaction, the visibility matrix (who gets 404), RLS as a backstop without the handler's predicate, the wired routes' fallback rules, and the contract test below. `cd rust/app && cargo test` checks that the paths the front door routes to Rust are the declared ones. |
| Shared state | `cargo test -p theta-server --test shared_state`, and `pnpm vitest run test/fork-shared-state.test.ts` in `backend/` | Requests split between the two processes reach the limit where one process would; the 429 is the original's and the contract's; a session forgotten in one process is dropped from the other's cache; with `THETA_SHARED_STATE` unset the original touches none of it. The vitest half runs in upstream's `CI Backend` workflow, which runs on every pull request that touches `backend/`. |
| Contract (responses) | part of `cargo test -p theta-server` (`responses_match_the_openapi_contract`) | Walks the wired routes: each handler's real responses validate against its operation's response schemas in `backend/openapi.json`. It fails for a wired operation whose cases (`contract_cases`) do not answer every status it has to prove: each success the operation documents, and each status its rule of visibility denies with (`x-theta-visibility`: 404 for a group rule, 401 for `authenticated`, 401 and 403 for `staff`). The document lists the same eleven error statuses on every operation, so "every documented status" is not a usable bar. |
| Contract (document) | `pnpm contract:check` | The repository's own four gates. They compare documents generated from the Zod schemas, so they guard the contract the Rust side is held to; they do not exercise Rust. |
| Lint | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` (and the same in `rust/app`) | |
| wasm | `cargo build -p theta-egui --target wasm32-unknown-unknown` | The client stays browser-compatible. |
| Body vectors | part of `cargo test -p theta-server` (`body::tests`) | `theta-server/src/body.rs` renders HTML, blocks, mention scan and excerpts byte for byte as the original does, over a corpus the original answered (`rust/scripts/body/make-vectors.sh` recomputes it; rerun after the snapshot changes), and its sanitizer strips what the original's strips, per tag, attribute and URL scheme. Nothing regenerates the vectors in CI: a stale file shows up when the script is next run. |
| Notification vectors | part of `cargo test -p theta-server` (`--test notification_catalogue`) | `theta-server/src/notification_catalogue.rs` has every notification type the original has, classified as the original classifies it, and renders each one's sentence, excerpt, link and template byte for byte as the original does in Danish, English and Greenlandic, over a corpus the original answered (`rust/scripts/notifications/make-vectors.sh` recomputes it). Nothing regenerates the files in CI, but the test reads the original's source: it fails when `types.ts` declares other types than Rust has, and when any file the answers came from has changed since they were computed. |
| Web | `bash rust/scripts/web/e2e.sh` | See [The frontend gates](#the-frontend-gates). |
| Parity | `node rust/scripts/parity/generate.mjs --check` | `PARITY.md` is what the generator writes from `overrides.json`. |

CI (`.github/workflows/rust-port.yml`, fork only) runs all of them, on pushes
to `rust-port` and pull requests into it. For `pnpm contract:check` it
installs a pinned oasdiff, fetches `main` to compare against, and passes only
when the script says all four gates ran: without oasdiff, or without a base
document, the script itself exits 0. The suite over HTTP is a job of its own (`suite-over-http`, the whole `http`
list in three shards), beside the first, so it adds no time to it. CI also fails when a committed
`replay-report.md` or `replay-routes.md` is not the one its own replay writes,
so run the replay through `replay.sh` and commit all four files.

## Running it

```sh
docker compose up -d                       # Postgres
(cd backend && pnpm install)
cargo install rust-anything --version 5.2.0 --locked
rust/scripts/replay/setup-template.sh      # Drizzle schema + committed snapshot -> theta_replay_template
(cd rust/app && cargo build --release)
bash rust/scripts/replay/sessions.sh run -- rust-anything app replay .           # canary
bash rust/scripts/replay/replay.sh reads                                         # the front door
(cd rust && cargo test --workspace)
```

The front door as a dev server (Rust on `:4000`, Fastify behind it), against
the replay database: `PORT=4000 bash rust/scripts/replay/front-door.sh`.
The egui client: `cd rust && cargo run -p theta-egui`, or
`cd rust/crates/theta-egui && trunk serve` for the web build.

## The recording

- **The database is a snapshot.** `rust/app-cases/fixtures/seed-data.sql` is the
  data of `backend/tools/seed-local`, widened by `widen-snapshot.mts` and
  finished by `make-fixtures.mts`. `setup-template.sh` runs the Drizzle
  migrations and loads it; `db-reset.sh` clones that template before every
  server start. The seed draws random ids, so `make-snapshot.sh` (a new
  snapshot) always means recording again.
- **The personas** are listed in `rust/scripts/replay/personas.mts`, each with
  where they stand, and named for it where a name could be (Pernille is
  pending, Ida invited, Bent banned, Erik expelled, Susanne a suspended
  member, Mads a moderator, Asta an admin of the parent only, Stig platform
  staff in no group, Dorte's account is deleted, Ulla's unactivated, Kasper's
  suspended, Emma's language is English, Nuka's Greenlandic, Gorm's password
  is a legacy PBKDF2 hash). The status personas stand in a public, a private
  and a secret group; refer to a persona by that key in case names, tests
  and tickets.
- **The groups**: Haveklubben Østerbro (public) with three sub-groups, one per
  audience: Bestyrelsen (private, members-only), Nøgleholdet (public,
  members-only) and Kompostholdet (public, open); Digitale frivillige
  (private); Planlægning af sommerfesten (secret); Nedlagt forening
  (soft-deleted). Each of these has a legacy slug, and the first three
  top-level ones an old short id for the legacy-id shim (4201 to 4203). They
  hold rules, document folders and files, custom emoji (`gulerod`), a pinned
  post and one broadcast from Haveklubben into its sub-groups; Haveklubben has
  a cover and Kompostholdet hides two tabs.
- **Dates that decide something are absolute** (suspensions and sessions end
  in 2099). The two seeded events are still relative to the day of seeding.
- **Sessions are pre-made** because a recorded request has fixed headers. The
  tokens are derived from the persona's name and are valid only under the
  published dev key ring against this snapshot.
- **No token is in a tracked file** ([#134](https://github.com/jonasbove/theta/issues/134)).
  A case names its session: `Cookie = "_t=${session:mette}"`, or
  `${session-secret:mette}` for a token's secret without its key id. The
  tokens are minted into `rust/app-cases/.sessions.env` (gitignored) by
  `setup-template.sh` and `make-snapshot.sh`; the snapshot holds their
  hashes. Rust Anything reads a case file as it is, so the tokens are put
  into the files only while something reads them:
  `bash rust/scripts/replay/sessions.sh run -- <command>` (also for
  `app replay --case <name>`). `record.sh` and `replay.sh` do it themselves,
  and `gen-inputs.mjs` writes the placeholders. A run that was killed leaves
  the tokens in: `sessions.sh hide` takes them out. The `theta-session-token`
  rule in `.gitleaks.toml` (pre-commit and CI Publishable) refuses a token
  in `rust/`.
- **A branch with cases recorded before #134**, after rebasing onto it: take
  `rust-port`'s generated files as always, then `node rust/scripts/replay/sessions.mjs hide`.
  It turns every persona's token in both recordings into its placeholder, is
  idempotent, needs no re-record, and fails on a session-length token no
  persona owns (a token minted some other way belongs in the case as a
  placeholder of its own, or out of it).
- **`db-dump.sh`** prints, after every request, the row count and a hash of
  each table that differs from the snapshot, so "this read stamped
  `last_seen_at` and nothing else" is part of what is compared.
- **Reads** (`rust/app-cases`, ~3500 requests): every `GET` in `openapi.json` as
  anonymous, a member, a stranger and a platform admin; every group-scoped
  read (`/groups/{ref}/…`) also as each persona where they stand, once by the
  bearer carrier, over the six live groups by id and four of them by slug
  (the matrix is `scoped` in `gen-inputs.mjs`); `/me` and `/sessions` as every
  persona by both carriers; session edge cases; the wired routes' edge cases.
- **Writes** (`rust/writes`, 60 requests; its case folder is
  `rust/writes/rust/app-cases/`, because the recorder keeps one per root): sign-in (also as a suspended, a
  deleted and an unactivated account), sign-up, password reset, posting,
  commenting, RSVP, messaging, folders; recorded with a pause after each
  request, because mail and push leave through pg-boss, which polls every 2 s.
- **Re-record** with `rust/scripts/replay/record.sh` and nothing else.

- **The limiter and the session cache are on**, shared through Postgres, with
  the settings in `env.sh` (`replay_shared_settings`): a window longer than
  any recording, so `x-ratelimit-remaining` depends on the order of the
  requests alone, and an allowance of 20 for the writes, whose `w50` cases run
  one caller out of it across both processes. The limiter's clock
  (`x-ratelimit-reset`, `retry-after`, the seconds in a 429) is a wildcard in
  every case; `record.sh` says why.
- **A migration that only adds tables** changes `snapshot-dump.txt` by the new
  tables' lines and nothing else: `setup-template.sh --refresh-dump` accepts
  exactly that, and then record again. Anything else is a new snapshot
  (`make-snapshot.sh`).

What the recording does not cover is listed where it is decided
(`original.sh`, `gen-inputs.mjs`, `db-dump.sh`): the sign-in limits, the bound
on password work and the adaptive poll floor are the original's own memory
still ([#80](https://github.com/jonasbove/theta/issues/80)), routes that call
third parties are not requested, and the `pgboss` schema is not dumped. Those
have their own rows in `PARITY.md`.

## The suite over HTTP

Set `THETA_SUITE_OVER_HTTP` and the original's backend tests send every
`app.inject()` to a front door ([ADR 0007](adr/0007-the-originals-test-suite-runs-over-http.md)).
`bash rust/scripts/suite/over-http.sh` is the way to run it.

- **One front door per `buildServer()` call**, started with the test process's environment as it is at that moment, stopped by `app.close()` or at the end of the file. Not one per run: the suite truncates the database between files and resets identities, and an original that outlived a file would answer the next one from its caches; a test that sets a variable and builds a second app must get a server that has it. The price is a few seconds per file.
- **The upstream edit is one `setupFiles` entry in `backend/vitest.config.ts`**, present only when the variable is set, **and nothing else.** The setup file replaces the `buildServer` export of `src/server.ts` for the test files (`vi.mock`); no test file and no source file is edited. The code is in `backend/test/fork-over-http/`, which has to be inside `backend/` to resolve `vitest` and `fastify`.
- **`inject()` is still light-my-request**, the library behind Fastify's own `inject()`, with a dispatch function that forwards to the front door. The options a test passes and the response object it reads are therefore the same code as in-process.
- **The front door starts the original through `rust/scripts/suite/original.sh`** when the variable is set (`rust/app/src/original.rs`). The recording's `original.sh` fixes the database, `NODE_ENV` and the limiter; the suite's original must keep what the test set.
- **The database is the suite's own**: one `theta_test_<pid>` per vitest process, created, migrated and dropped by upstream's `global-setup.ts`, emptied before every file by upstream's `setup-file.ts`. The Rust side and the original both get its URL from the test's environment. Shards are separate vitest processes, so each has its own database.
- **Which files run is a committed list**, `rust/scripts/suite/files.tsv`, one row per test file: `http` (runs over HTTP and passes: the gate), `fails` (calls `buildServer()` but does not pass over HTTP, with the reason) or `in-process` (never calls `buildServer()`, so it sends nothing). The gate refuses to start when the list and `backend/test` disagree.
- **That Rust answered is measured, not assumed**: the harness logs every request it sends and the front door logs every request it passes to the original; the difference is what Rust answered, reported per wired route. The gate fails when a wired route got no answer from Rust.
- **The statuses of `files.tsv`**: `http` (calls `buildServer()` and passes over HTTP: the gate), `fails` (sends requests but does not pass; the note names the test-process seams found in the file and its first failure), `cannot` (needs the Fastify instance itself: `listen`, `register`, the server's log; it never reaches a front door) and `in-process` (never calls `buildServer()`). An `http` row with a note also checks something through a seam of the test process; that part proves nothing about the server.
- **A new upstream test file** stops the gate until it has a row: run it (`THETA_SUITE_OVER_HTTP=1 TEST_PG_PORT=… pnpm exec vitest run test/<file>` in `backend/`, or add it as `fails` and run `over-http.sh fails`) and list it as what it turned out to be.
- **What it costs**: the whole `http` list takes 2 to 4 minutes in three shards on a developer machine, against about 5 s more per file than in-process. CI runs it as its own job.

## The frontend gates

The web's counterpart of `app replay` (ADR 0009). `bash rust/scripts/web/e2e.sh`
builds theta-web's bundle (`build.sh`, `dx` 0.7.10, the version `dioxus` is
pinned to) and the front door, and runs the same Playwright specs twice, each
leg on its own clone of the replay snapshot with the snapshot's personas:

- **against Dioxus**: the front door with the pages on (`serve.sh`);
- **against next-app**, the parity target: `next dev` with its `/api/v1`
  proxied to a second front door (with `CORS_ORIGINS` naming next-app's origin,
  because next-app's proxy sends the API's own `Host`).

A spec that passes on next-app and fails on Dioxus is a difference in the
port. The specs:

- upstream's `e2e-port/smoke.spec.ts` "the login form signs a real user in";
- `next-app/e2e-fork/` (fork-only, beside upstream's suites; no upstream file
  imports it): signing in through the form and following the session to a
  private group's folders, a wrong password, the password's eye, a group's
  folders signed out and their absence for a stranger;
- axe-core (next-app's own copy) on each page as the browser rendered it, with
  the WCAG 2.0/2.1 A and AA rules of `next-app/app/__tests__/axe/` and colour
  contrast on (a real browser computes colours; jsdom does not);
- Theta's house rules, REPORTED and not gated, as `scripts/a11y/check.mjs
  house` reports them for next-app's source: text at 7:1, in the light theme
  and with forced colours.

`scripts/a11y/check.mjs` itself reads next-app's source and colour tokens; it
cannot see a Dioxus page. Its contrast arithmetic still covers these pages
because theta-web uses only next-app's tokens: `public/css/tokens.css` is
generated from `next-app/app/globals.css` (`rust/scripts/web/tokens.mjs`), and
a test fails when it is stale. The words are next-app's in the same way
(`rust/scripts/web/messages.mjs`, compiled with next-app's own TypeScript): a
plural or a case ending is ported to Rust and held to the answers next-app's
function gives.

CI runs it as the `web` job, with the server and wasm builds of theta-web.
Locally: Chromium under `PLAYWRIGHT_BROWSERS_PATH` (default
`~/.cache/ms-playwright`; `pnpm --dir next-app exec playwright install chromium`),
`dx` 0.7.10 on `PATH` (`cargo install --locked --root <dir> dioxus-cli@0.7.10`),
and `WEB_PORT` (default 4100) and the three ports after it.

What the two pages do not do yet is in their modules' headers and in the
tickets under [#101](https://github.com/jonasbove/theta/issues/101): [#127](https://github.com/jonasbove/theta/issues/127) (sign-in), [#128](https://github.com/jonasbove/theta/issues/128) (the documents tab), [#129](https://github.com/jonasbove/theta/issues/129) (static accessibility checks for theta-web, the web column).

## Working method

Two toolsets, each for what it is good at. [Rust Anything](https://rustanything.ai)
proves behaviour: it records the original and replays a build against the
recording. [Matt Pocock's skills](https://github.com/mattpocock/skills)
(`.claude/skills/`, MIT) shape the work around that proof. Setup is in
[`CLAUDE.md`](../../CLAUDE.md) and `docs/agents/`: issues are GitHub Issues on
`jonasbove/theta` (always `--repo jonasbove/theta`), the five default triage
labels, one `GLOSSARY.md` and ADRs in `rust/docs/adr/`.

| Skill | Where it is used in the port |
| --- | --- |
| `domain-modeling` | [`GLOSSARY.md`](../../GLOSSARY.md) holds Theta's domain words (group, membership, viewer, shell, content, the rules of visibility) and the port's own (front door, wired route, fallback, slice, recording, replay, canary). [`rust/docs/adr/`](adr/) holds the decisions: the strangler front door, reusing Fastify's session and RLS viewer, Drizzle as the only migration owner, the wasm-first egui client, parity by gates. A new term or a hard-to-reverse decision is written down when it is settled, not afterwards. |
| `to-spec`, then `to-tickets` | The port's spec is [issue #1](https://github.com/jonasbove/theta/issues/1). `PARITY.md` rows are cut into tracer-bullet tickets, one issue per slice, each a sub-issue of the spec with its blocking edges. **Every ticket's acceptance criteria are the gates**: canary, `app replay` at 100% with its routes no longer falling back, the original's suite over HTTP with Rust answering its routes, the contract test and `pnpm contract:check`, `cargo fmt`/`clippy`/`test` and the wasm build, the ledger updated; plus negative visibility tests wherever a viewer could see something they should not. `PARITY.md` rows link to their issue. |
| `tdd` with `implement` / `implement-spec` | A slice is red, green, refactor. The red tests exist before any Rust does: the recorded cases the route still answers by fallback, and the negative visibility and RLS tests written for the slice. Wire the route and the replay goes red wherever Rust differs from the original; make it green; then refactor under it. |
| `codebase-design` | The seams of `theta-server`: deep modules with small interfaces (who is asking; a transaction as this viewer; one module per domain area with its SQL and rules; the wire envelope). |
| `diagnosing-bugs` | A replay mismatch. The report names the case, the field and the first differing byte; `app replay --case <name>` is the fast loop. Slice 0's examples: the original stamps `users.updated_at` with `last_seen_at` (found by the database dump, invisible in the response), and Fastify's router answers an over-long path parameter with a 414 before any handler runs. |
| `code-review` | On every slice, against its issue, on both axes: Standards (this repository's conventions, the ADRs, the glossary) and Spec (the issue's acceptance criteria), by two fresh sub-agents. The findings and what was done about each go on the issue or pull request. |
| `pr` | Pull-request bodies on the fork (they still end with the Claude Code attribution line). |
| `triage` | New issues on the fork: `needs-triage` until they are a ticket with gates (`ready-for-agent`) or a decision for the owner (`ready-for-human`). |
| `improve-codebase-architecture`, `grilling` | Between waves: before cutting the next set of tickets, and when a decision needs the owner. |
| `handoff` | Every run ends with `rust/docs/handoffs/run-N.md`: what is true now, what to check before trusting it, and what to do next. It points at issues, ADRs and commits instead of repeating them. |

The order of work is the tracker's: the next slice is any open ticket under the
spec whose blockers are all closed.

## Porting a slice

1. Take the next unblocked ticket. Make sure the recording exercises its rows
   (add cases to `gen-inputs.mjs` and re-record if not; the canary must stay at
   100%). Those cases, and the negative tests you write now, are the red tests.
2. Port into `theta-server`, with tests. Visibility-sensitive code needs
   negative tests: who must NOT see it.
   Build the slice's screen(s) as well, in Dioxus web (`theta-web`, gated by
   upstream's end-to-end and accessibility checks for the flow) and in egui
   desktop (`theta-egui`, gated by state and logic tests and AccessKit labels),
   both on `theta-client` ([ADR 0009](adr/0009-dioxus-replaces-next-app-on-the-web-egui-stays-on-the-desktop.md)).
   Until the Dioxus tracer (#102) lands, file the frontend part as a follow-up.
3. Declare the route: one row in `WIRED` (`theta-server/src/wired.rs`). Then
   tell the front door about the path; `cd rust/app && cargo test` prints the
   command while the two disagree
   (`rust-anything app wire . theta-server --skip-gate --no-check --route '/api/v1/…'`,
   without a method). No fallback rule is written per route. Replay: 100%
   passed, lower fallback rate, and the route under "Routes on wired paths" in
   `replay-routes.md`.
   Then the original's tests for the route: `bash rust/scripts/suite/over-http.sh wired`
   must pass and count requests answered by Rust on the new route. A `fails`
   row in `rust/scripts/suite/files.tsv` that asks for the route is worth a
   look (`over-http.sh fails` says which pass now); a test of the route that
   fails only over HTTP is a difference between Rust and the original until
   shown otherwise (`RUST_ANYTHING_UNIT_THETA_SERVER=original bash … over-http.sh wired`
   is the control run).
4. Add the operation's cases to `contract_cases`; the contract test fails for
   a wired operation until they answer every status it has to prove.
5. Set the rows in `rust/scripts/parity/overrides.json` (with the issue link),
   regenerate `PARITY.md`, commit the new `replay-report.md` and
   `replay-routes.md` with it.
6. Run `code-review` against the ticket, act on the findings, record them on
   the issue, and close it.

`RUST_ANYTHING_UNIT_THETA_SERVER=original` sends every wired route back to
Fastify without a rebuild.
