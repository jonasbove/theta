# Handoff: run 1 of the Rust port

Written 2026-12-07, about 14:45 UTC. Everything here was true then. Check any
state (branches, CI runs, issues, the recording) before acting on it.

## Where things are

- Branch `rust-port` on `jonasbove/theta`, pushed. `main` is untouched and
  equals upstream `1baff45` (`v2026.12.01`). Nothing was sent to upstream.
- Slice 0 is in: `GET /api/v1/groups/{ref}/documents/folders` is answered by
  Rust behind the front door. [#2](https://github.com/jonasbove/theta/issues/2)
  is its ticket; the review findings and what was done about them are in a
  comment there.
- Parity: backend 2 / 695 rows, frontend 0 / 143 (`PARITY.md`).
- Replay at the end of the run: reads 936/936 and writes 21/21 through the
  front door; 33 reads and 1 write answered by Rust, the rest by fallback.
- CI (`Rust port` workflow on the fork) was green for the first push of the
  branch; check the latest run for the head commit.

## Read these instead of this file

- What the port is, the gates and how to run them, the working method:
  [`rust/docs/rust-port.md`](../rust-port.md).
- The decisions: [`rust/docs/adr/`](../adr/). The words: [`GLOSSARY.md`](../../../GLOSSARY.md).
- The plan: spec [#1](https://github.com/jonasbove/theta/issues/1) and its
  sub-issues #3 to #15, with blocking edges. Unblocked now: #3, #4 (agent),
  #9, #14, #15 (owner decisions).
- What `rust-anything analyze` said about `backend/`: `rust/analysis/`.

## Before you trust the recording

Run the canary first: `rust-anything app replay .` and
`rust-anything app replay rust/writes`. The snapshot has two events with dates
relative to the day it was seeded and sessions that expire in 2099; the event
dates are the likeliest thing to rot. If the canary fails, re-record
(`rust/scripts/replay/record.sh`) before anything else, and expect every
recorded id to change if you also rebuild the snapshot.

The replay scripts use one database, `theta_replay`, and reset it on every
server start. Do not run two replays, or a replay and a recording, at once.

## Things that cost time in this run

- `app wire` builds and replays the front door without the environment
  `front-door.sh` sets, so it fails at startup with "DATABASE_URL is not set".
  Wire with `--skip-gate --no-check`, then build and replay yourself.
  `--skip-gate` is needed anyway: a database-backed route has no unit-level
  gate in Rust Anything, and the audit log (`rust/audit.jsonl`) records that.
- Wire routes WITHOUT a method (`--route '/api/v1/…'`) and match the method in
  the glue. axum adds an `Allow` header on a method router's fallback, which
  the original does not send.
- `rust/app/src/units/mod.rs` is rewritten by every wire. Keep hand-written
  code in `units/theta_server.rs`, `port.rs` and `main.rs`.
- Do not edit `record.sh` while it runs (bash reads it as it goes), and do not
  `pkill -f` a pattern that matches your own shell.
- pg-boss polls every 2 s, so mail only shows up in a recording that pauses
  after each request; that is why writes are a separate, paced recording.
- A write answers with the time it happened, and the recorder wildcards only
  what differed between its two runs, a minute apart: the date and hour were
  frozen into the writes recording and CI went red at the top of the hour.
  The writes are now recorded with `--normalize timestamps`. The reads keep
  exact dates on purpose; if the canary fails on a date, that is why.
  (Run 3, #100: what the reads count back from TODAY is now normalized or
  asked for a fixed window; see the calendar note in `record.sh`.)
- Values that vary between runs can coincide in the recorder's two runs and
  get frozen into a case. The normalizers in `record.sh` cover the ones found
  (request id, signed media URL, `lastSeenAt`); a new flaky case in the canary
  probably needs another.
- Local tooling is not on PATH by default here: pnpm, gitleaks and oasdiff
  were fetched into a scratch directory for the run. Node is 26 locally (the
  original warns about it); CI uses 22.

## Not done, and not hidden

- The egui UI was built for desktop and wasm32 but never driven: no test
  clicks through it, and the wasm build was not loaded in a browser. The
  client crate was run end to end against the front door from an example
  binary. See #13 and #14.
- Review findings on slice 0 that were deferred, not fixed: the visibility
  SQL fragments are repeated across queries instead of composed once, and
  privacy level, audience and membership status are strings (both belong to
  #3 or the first slice that adds a third query); the replay report gives
  only a total fallback rate, not which routes fell back.
- The repository's own backend test suite does not run against Rust (#15).
- Rate limiting and the session cache are off in the recording and unported (#9).
- The front door starts the original as a child process; there is no mode for
  an already-running original yet (#13).
- `scripts/check-publishable.sh` reports 7 `staff-email` findings, all in
  upstream `next-app/` files this branch does not touch; nothing under the
  port's paths is flagged.

## Suggested skills

Read `.claude/skills/<name>/SKILL.md` and follow it (skills added to a
repository mid-session do not appear in the Skill tool):

- `tdd` and `implement` for the next ticket (#3 or #4 first).
- `diagnosing-bugs` for any replay mismatch.
- `code-review` against the ticket before closing it.
- `domain-modeling` when a new term or a hard-to-reverse decision appears.
- `handoff` at the end: write `rust/docs/handoffs/run-2.md`.
