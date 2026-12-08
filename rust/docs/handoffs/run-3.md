# Handoff: run 3 of the Rust port

Written 2026-12-08, about 11:30 UTC, by the run-3 orchestrator (Opus). Everything here was
true then. Check every branch, PR, issue and CI run before acting on it.

The run stopped on the owner's order because tokens were running out: no new tickets were
started, in-flight work was committed and pushed, and each worker left a status comment on
its PR or issue.

## What merged in run 3

Times are UTC.

| PR | Ticket | What | Merged |
| --- | --- | --- | --- |
| #125 | #100 | The reads recording answers the same on any day (date normalizers, a fixed `/events` window) | 06:52 |
| #98 | #24 | Count the listed groups through Rust, the first public route | 07:10 |
| #130 | | The run-2 handoff; the owner's frontend decisions as ADRs 0008, 0009 and 0010 | 07:24 |
| #132 | #126 | The writes recording and replay run without the cron schedules (`THETA_JOBS_CRON=off`) | 08:26 |
| #137 | #134 | Session tokens out of the tree: `${session:<name>}` placeholders and gitleaks rules | 09:31 |
| #136 | #120 | Desktop CI: egui on Ubuntu, macOS and Windows, plus a FreeBSD build | 10:19 |
| #91 | #26 | A place's outline through Rust | 10:20 |
| #135 | #108 | `PARITY.md` counts the frontend per app: web (dioxus), mobile (dioxus), desktop (egui) | 11:53 |
| #138 | #133 | The suite's port race fixed; `THETA_PORT_RANGE` per worktree | 11:53 |

That is nine merged PRs and seven tickets closed (#100, #24, #126, #134, #120, #26, #108, #133); #130 was docs.
**CI on rust-port: check it before anything else.** The push run for #91's merge (`bfcda6ae`, run 48038767231) failed in the suite over HTTP. One whole file failed (`test/api-v1-group-pins.test.ts`), which is the port-race signature that #138 fixes; #135 and #138 were merged after it without that run being checked. The run for `4d5b36bb`, which includes #138, was queued when this was written. If it is red, stop merging, then diagnose or revert before anything else.

## Parity

- Backend: 7 / 695 at run-2 end, now 9 / 695 (1.3%) at `4d5b36bb`; PR #131 makes it 10 / 695. By section: 1.1 OpenAPI operations 5 / 342, 4.1 RLS policies 1 / 148, 4.4 cross-cutting HTTP 3 / 33, everything else 0 (`PARITY.md`).
- Frontend: 0. From #108 (PR #135) the frontend is counted per app, in three columns:
  `web (dioxus)`, `mobile (dioxus)` and `desktop (egui)`.

## Open work, in the order to resume it

The merge queue is serial. Every merge rewrites the generated files, so the next PR rebases
onto the new tip, regenerates and runs the full gates. To overlap CI, stack the next PR on the
head of the one that is about to merge. Each PR's latest status comment has its exact next step.

1. **PR #131 (#23, event host groups).** Restacked and re-recorded on placeholders, then rebased
   by the orchestrator onto `4d5b36bb` (only `PARITY.md` regenerated), head `370f2860`. Replay
   reads 3592/3592, writes 60/60, suite 66/66 and canary were green locally, but the full gate
   run did not finish. Merge it when its CI is green.
2. **PR #141 (#22, e-mail preferences).** Green on `ca5a5614`. It re-records both recordings
   and adds the `${mail-sig:<name>}` placeholder kind. Restack it after #131.
3. **PR #94 (#6, /me, /meta).** Only the source is restacked, at `4729fad9`. It needs a
   re-record on the placeholder scheme, then the full gates. It closes #6; #96 tracks `/sessions`.
4. **Branch `port/96-sessions-recorded` (#96).** Stacked on #94, with no PR yet. Re-record,
   then `suite.mjs check` passes, then gates, then open the PR.
5. **PR #110 (#8, documents).** Green only on its old base, `e4b08ea3`. Drop commit
   `d6bd5422`: it copies #94's files. Then run `sessions.mjs hide`, re-record and gate.
6. **PR #140 (#102, the Dioxus web tracer).** Part of #102; the rest is #127, #128 and #129.
   It needs a rebase. The Accessibility AA checklist needs the 320 px / 200 % zoom check before
   its line can be ticked. Its new `web` CI job has not run green yet.
7. **PR #143 (#139, CI from about 30 to about 10 minutes).** In progress; see its status
   comment. This is the biggest throughput lever: the 30-minute `Rust workspace` job was the
   merge bottleneck all run.
8. **Branch `port/37-read-notifications` (#37).** Stacked on #94; see the status on #37.

## Rules a run must know

- **Session tokens (#134).** Recorded cases carry `${session:<name>}` (and `${mail-sig:<name>}`
  once #141 lands), never `k1.` tokens. `setup-template.sh` mints the values into the gitignored
  `rust/app-cases/.sessions.env`. `record.sh`, `replay.sh` and the canary run through
  `sessions.sh run --`. A branch made before #137 rebases, takes rust-port's generated files,
  and runs `node rust/scripts/replay/sessions.mjs hide` (idempotent, no re-record), then
  `check`. The gitleaks rules `theta-session-token` and `theta-session-bearer` run in
  pre-commit and in CI. The owner decided to keep the derived tokens and not to rewrite
  history. The GitGuardian incident is the owner's to resolve as a test credential.
- **Ports (#133, PR #138).** The suite's flake was a port race: another server took a freed
  port and answered the readiness check. #138 fixes it and adds `THETA_PORT_RANGE=lo-hi`. With
  #138 on the base, export a disjoint range per worker: w1 21000–22999, w2 23000–24999,
  w3 25000–26999, w4 27000–28999.
- **Frontends (ADRs 0009 and 0010).** Dioxus is the web and mobile frontend; egui is the
  desktop frontend. Until the Dioxus tracer #102 lands, slices skip their screens and file a
  "Screens (Dioxus web + egui desktop)" follow-up.
- **Mobile.** The bake-off #123 (Dioxus mobile vs Tauri v2) is first in the epic #111 and is
  blocked on #102. The owner picks the winner.
- **Writes and the clock.** The writes no longer depend on cron (#126). The reads no longer
  depend on the date (#100).
- **Memory pressure.** Four workers and their suites leave about 2 to 5 GB free. Run with
  `SUITE_SHARDS=2`.

## Stale remote branches (tokens)

GitGuardian fired a second time. The cause was pushes of branches built on bases from before #137: their trees still carry plaintext `k1.` tokens. The owner's coordinator installed a local, untracked pre-push hook in the shared `.git/hooks`. It refuses a push whose tip has literal tokens under `rust/`. Do not bypass it with `--no-verify`. Push only branches rebased onto `09f318df` or later that have been through `sessions.mjs hide`.

- Once their work has been restacked, delete these stale remote branches. Do not delete them before that.
  - `port/37-read-notifications`, `port/6-me-meta-sessions`, `port/96-sessions-recorded`, `port/8-browse-documents`, `port/22-email-preferences-read`
  - the `wip/6-*` branches
  - the `port/*` branches that have already merged
  - Deleting a branch does not remove its commits from GitHub; history is the owner's call. For example, `b14a1567` (#37, with invitation links) can still be fetched by its sha.
- Follow-up for #22 (PR #141): its `email_preferences.rs` golden vectors are allowlisted by exact value and trip `theta-session-token` on older commits such as `0bd19805`. Before #141 merges, check that its pushed history introduces no token the rules refuse. The cleaner fix is to derive those vectors at test time instead of committing them. The mail-link signatures in the recordings use `${mail-sig:<name>}`.

## Problems this run

- Orchestration fixes cost time: #100, the date rot found at the start; #134, the token leak,
  which froze four PRs for about 1.5 h; #133, the port race.
- Workers' agents ran out of context mid-task three times (w1, w2, w3). Each one's work was
  saved and a fresh agent took over. Give agents one or two tickets, not a queue.
- Workers that sent to `main` reached the owner's coordinator instead of the orchestrator.
  Workers report through their hand-back only.
- `ready-for-human` decisions are still open: the winner of the mobile bake-off (#123), and
  mobile signing and credentials (#119).

## Suggested skills

`tdd` and `implement` per ticket, `diagnosing-bugs` for replay mismatches, `code-review`
before every merge, `pr` for bodies, `handoff` at the end (read `.claude/skills/<name>/SKILL.md`).
