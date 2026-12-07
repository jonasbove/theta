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
`.github/workflows/rust-port.yml`). No upstream file is edited.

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
- **`rust/crates/theta-server`** is the port itself: a library with no socket
  of its own. Each module names the TypeScript it was ported from.
- **A wired route is declared once**, as a row of `WIRED` in
  `theta-server/src/wired.rs`: the operation it answers (method and path as
  `backend/openapi.json` keys them) and its handler. The front door reads the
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
- **The privacy model is the first constraint.** A Rust handler accepts the
  session Fastify issued (the `_t` cookie or `Authorization: Bearer`, hashed
  with the same HKDF/HMAC key ring, looked up in the same `sessions` table,
  with the same `last_seen_at` stamping) and runs every query in a transaction
  that has `set_config('app.user_id', <viewer>, true)`, which is what the RLS
  policies key on. It connects as the unprivileged `theta_app` role and
  refuses to start as a role that bypasses RLS.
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
| `rust/scripts/parity/` | The generator and inventories behind `PARITY.md`, and `problem-vectors.mts`: the original's problem catalogue, messages and locale rule as vectors (`theta-server/tests/vectors/problem-catalogue.json`), which the catalogue test runs to hold Rust to them |
| `rust/scripts/dm/` | The original's DM cipher as a filter (`original-cipher.mts`): the DM crypto tests run it to compare Rust with the TypeScript it was ported from |
| `rust/scripts/body/` | The scripts that have the original compute the body renderer's vectors (`rust/crates/theta-server/tests/body/`) and data tables |
| `rust/docs/` | This file, the decision records (`adr/`) and the run handoffs (`handoffs/`) |
| `rust/analysis/` | `rust-anything analyze --whole-app` output for `backend/` |

## The gates

| Gate | Command | Proves |
| --- | --- | --- |
| Canary | `rust-anything app replay .` and `… replay rust/writes` | The original still answers its own recording. If this fails, the recording is stale; fix that before reading anything else. |
| Replay | `bash rust/scripts/replay/replay.sh reads` and `… replay.sh writes` (each is `rust-anything app replay <recording> --build "bash …/front-door.sh <mode>"` plus the routes file) | The front door answers every recorded request with the same status, headers, body, outbound mail/HTTP and database state. `replay-report.md` has the fallback rate, the share still answered by Fastify; `replay-routes.md` beside it names the routes: which were answered by Rust, which fell back, and which cases of a wired route fell back. |
| Slice tests | `cd rust && cargo test --workspace` | The problem catalogue, every message in three languages and the locale rule against vectors the original computes (needs `node` and `backend/node_modules`); session carriers and edge cases, the RLS viewer not outliving its transaction, the visibility matrix (who gets 404), RLS as a backstop without the handler's predicate, the wired routes' fallback rules, and the contract test below. `cd rust/app && cargo test` checks that the paths the front door routes to Rust are the declared ones. |
| Contract (responses) | part of `cargo test -p theta-server` (`responses_match_the_openapi_contract`) | Walks the wired routes: each handler's real responses validate against its operation's response schemas in `backend/openapi.json`. It fails for a wired operation whose cases (`contract_cases`) do not answer every status it has to prove: each success the operation documents, and each status its rule of visibility denies with (`x-theta-visibility`: 404 for a group rule, 401 for `authenticated`, 401 and 403 for `staff`). The document lists the same eleven error statuses on every operation, so "every documented status" is not a usable bar. |
| Contract (document) | `pnpm contract:check` | The repository's own four gates. They compare documents generated from the Zod schemas, so they guard the contract the Rust side is held to; they do not exercise Rust. |
| Lint | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` (and the same in `rust/app`) | |
| wasm | `cargo build -p theta-egui --target wasm32-unknown-unknown` | The client stays browser-compatible. |
| Body vectors | part of `cargo test -p theta-server` (`body::tests`) | `theta-server/src/body.rs` renders HTML, blocks, mention scan and excerpts byte for byte as the original does, over a corpus the original answered (`rust/scripts/body/make-vectors.sh` recomputes it; rerun after the snapshot changes), and its sanitizer strips what the original's strips, per tag, attribute and URL scheme. Nothing regenerates the vectors in CI: a stale file shows up when the script is next run. |
| Parity | `node rust/scripts/parity/generate.mjs --check` | `PARITY.md` is what the generator writes from `overrides.json`. |

CI (`.github/workflows/rust-port.yml`, fork only) runs all of them, on pushes
to `rust-port` and pull requests into it. For `pnpm contract:check` it
installs a pinned oasdiff, fetches `main` to compare against, and passes only
when the script says all four gates ran: without oasdiff, or without a base
document, the script itself exits 0. CI also fails when a committed
`replay-report.md` or `replay-routes.md` is not the one its own replay writes,
so run the replay through `replay.sh` and commit all four files.

## Running it

```sh
docker compose up -d                       # Postgres
(cd backend && pnpm install)
cargo install rust-anything --version 5.2.0 --locked
rust/scripts/replay/setup-template.sh      # Drizzle schema + committed snapshot -> theta_replay_template
(cd rust/app && cargo build --release)
rust-anything app replay .                                                       # canary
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
- **`db-dump.sh`** prints, after every request, the row count and a hash of
  each table that differs from the snapshot, so "this read stamped
  `last_seen_at` and nothing else" is part of what is compared.
- **Reads** (`rust/app-cases`, ~3500 requests): every `GET` in `openapi.json` as
  anonymous, a member, a stranger and a platform admin; every group-scoped
  read (`/groups/{ref}/…`) also as each persona where they stand, once by the
  bearer carrier, over the six live groups by id and four of them by slug
  (the matrix is `scoped` in `gen-inputs.mjs`); `/me` and `/sessions` as every
  persona by both carriers; session edge cases; the wired routes' edge cases.
- **Writes** (`rust/writes`, 33 requests): sign-in (also as a suspended, a
  deleted and an unactivated account), sign-up, password reset, posting,
  commenting, RSVP, messaging, folders; recorded with a pause after each
  request, because mail and push leave through pg-boss, which polls every 2 s.
- **Re-record** with `rust/scripts/replay/record.sh` and nothing else.

What the recording does not cover is listed where it is decided
(`original.sh`, `gen-inputs.mjs`, `db-dump.sh`): rate limiting and the session
cache are switched off (both are per-process memory), routes that call third
parties are not requested, and the `pgboss` schema is not dumped. Those have
their own rows in `PARITY.md`.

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
| `to-spec`, then `to-tickets` | The port's spec is [issue #1](https://github.com/jonasbove/theta/issues/1). `PARITY.md` rows are cut into tracer-bullet tickets, one issue per slice, each a sub-issue of the spec with its blocking edges. **Every ticket's acceptance criteria are the gates**: canary, `app replay` at 100% with its routes no longer falling back, the contract test and `pnpm contract:check`, `cargo fmt`/`clippy`/`test` and the wasm build, the ledger updated; plus negative visibility tests wherever a viewer could see something they should not. `PARITY.md` rows link to their issue. |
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
3. Declare the route: one row in `WIRED` (`theta-server/src/wired.rs`). Then
   tell the front door about the path; `cd rust/app && cargo test` prints the
   command while the two disagree
   (`rust-anything app wire . theta-server --skip-gate --no-check --route '/api/v1/…'`,
   without a method). No fallback rule is written per route. Replay: 100%
   passed, lower fallback rate, and the route under "Routes on wired paths" in
   `replay-routes.md`.
4. Add the operation's cases to `contract_cases`; the contract test fails for
   a wired operation until they answer every status it has to prove.
5. Set the rows in `rust/scripts/parity/overrides.json` (with the issue link),
   regenerate `PARITY.md`, commit the new `replay-report.md` and
   `replay-routes.md` with it.
6. Run `code-review` against the ticket, act on the findings, record them on
   the issue, and close it.

`RUST_ANYTHING_UNIT_THETA_SERVER=original` sends every wired route back to
Fastify without a rebuild.
