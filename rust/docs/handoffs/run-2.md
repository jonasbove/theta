# Handoff: run 2 of the Rust port

Written 2026-12-08, 07:55 (Europe/Copenhagen), by the run-3 orchestrator, because
run 2 ended without one. Everything here was true then. Check any state (branches,
pull requests, issues, CI, the recording) before acting on it.

## How run 2 ended

Run 2 (an orchestrator and four parallel workers, all on Fable) was stopped by a usage
limit at about 23:30 on 2026-12-07, mid-ticket. Nothing was lost:

- **w1** had just claimed #18 and had committed nothing; #18 was released.
- **w3** was in the middle of an interactive rebase of `port/6-me-meta-sessions` onto
  `e4b08ea3`, with the first of two picks conflicted and its conflicts rewritten in the
  working tree but not staged. That tree was saved as `wip/6-w3-midrebase-snapshot`
  (`6a34770d`, parents `e4b08ea3` and `84a59c05`) and the branch's unpushed head as
  `wip/6-pre-rebase-84a59c05`, both pushed; then the rebase was aborted. The saved
  resolution took whole sides in `wired.rs`, `units/mod.rs` and the tests, so it was not
  used; the rebase was redone in run 3.
- **w2** (#24, PR #98) and **w4** (#26, PR #91) had pushed open pull requests.

Run 3 finished the three open pull requests first:

- The reads recording had started to rot by date (see Problems), so the first merge of
  run 3 was the fix, #100 (PR #125, merged 07:52).
- PR #98 (#24): rebased onto #82 and #95 (#95 made `groups::load_access` private, so a
  `load_by_ref` was added), reviewed again, gates green, stacked on #125. In the queue.
- PR #91 (#26): rebased, `JsNumber` shared with the shell (`src/js_number.rs`), gates
  green. In the queue. The writes-canary failure it saw once in CI did not reproduce.
- PR #94 (#6): the rebase was redone by hand from `84a59c05`, the reads re-recorded, gates
  green. Its old CI failure was only stale replay reports. In the queue; it closes #6,
  and #96 tracks `/sessions`.

Their merges, and the parity they bring, are in `run-3.md`.

## What run 2 merged

Thirteen pull requests between 15:44 and 22:33 UTC on 2026-12-07 (6 h 49 min), ten tickets
closed. Times are UTC, opened to merged.

| PR | Ticket | What | Opened → merged |
| --- | --- | --- | --- |
| #16 | | The port's docs moved under `rust/docs` | 15:24 → 15:44 (20 min) |
| #81 | | Backend parity rows linked to their tickets | 16:05 → 16:33 (28 min) |
| #79 | #3 | Wired routes declared once; fallback rules and contract tests from the OpenAPI document | 16:03 → 16:49 (46 min) |
| #83 | #20 | DM text sealed and opened in Rust | 17:18 → 17:39 (21 min) |
| #86 | | Fork banner in the README | 18:06 → 18:16 (10 min) |
| #85 | #19 | The body renderer, byte for byte | 18:02 → 18:16 (14 min) |
| #88 | #17 | The whole problem catalogue in three languages | 18:27 → 18:40 (14 min) |
| #84 | #4 | The widened snapshot (slugs, every membership status, personas) | 17:55 → 19:38 (1 h 43) |
| #89 | #15 | The original's test suite over HTTP against the front door | 18:37 → 19:58 (1 h 21) |
| #90 | #21 | Every notification type worded in Rust | 18:57 → 19:58 (1 h 01) |
| #93 | #5 | A group's rules: the page rule and the first cursor-paged list | 20:28 → 20:56 (28 min) |
| #82 | #9 | The request limiter and session cache shared through Postgres | 16:48 → 21:54 (5 h 06) |
| #95 | #7 | A group's shell with every capability | 20:34 → 22:33 (1 h 59) |

Throughput: 13 merges in 6.8 h, about 1.9 per hour; median opened-to-merged 46 min.
The long ones were the cross-cutting changes (#82, #84, #89) that every other branch had to
rebase over.

## Parity

- Backend at run-1 end: 2 / 695 rows (0.3%).
- Backend at run-2 end (`e4b08ea3`, before the three open PRs): 7 / 695 (1.0%).
- Backend once run 2's open PRs are merged: see `run-3.md` (PR #98's head alone reports 8 / 695).

Most of run 2 was foundations, not routes: the problem catalogue, the body renderer, DM
crypto, the notification catalogue, wired-route declaration, the widened snapshot, the
suite over HTTP and shared state. Those count few parity rows but every later slice uses
them.

## Problems run 2 hit

- **The usage limit** killed everything at once, mid-rebase. A worker that is mid-rebase
  leaves the worktree in a state only a careful reader can recover; see above.
- **GitHub Actions on the fork** sometimes ends runs in `startup_failure` before any step;
  rerun them. The `Rust port` job takes about 30 minutes.
- **The writes canary** failed once in CI on PR #91 (`w19-rule-as-member`, `w20-logout`,
  `w21-me-after-logout`: effects, lines added) and passed locally. Run 3 did not reproduce it: four local runs on the rebased branch were 60/60, and the failure was against the older 21-case writes recording, since re-recorded with 60 cases. Treat it as a CI-only flake until it recurs, and diagnose it then rather than rerunning.
- **Generated files conflict on every rebase** (recordings, replay reports, `PARITY.md`,
  `wired.rs` rows, `units/mod.rs`, `audit.jsonl`). Regenerate them; never merge them by hand.
- **Stale replay reports**: PR #94's last red CI run failed only at "the committed replay reports are current" (reports from before `/me` and `/meta` were wired). Commit the reports `replay.sh` writes, after the last change.
- **The recording rots by date**: from 2026-12-08 the original no longer answers `r010-admin-stats-karin` (`GET /admin/stats`, a 30-day window ending on the recording day), so the canary is red on `rust-port` itself. Found at the start of run 3; fixed by #100.
- **Disk**: each worktree's `rust/target` plus `rust/app/target` is 6 to 10 GB; `/home` was
  at 93%. sccache (`/home/jonasbove/.cache/sccache-theta`) makes deleting them cheap.

## Decisions the owner took at the start of run 3

Recorded on the issues and in ADRs 0008 to 0010 (2026-12-08):

- **#96**: `GET /sessions` is proven by dedicated recorded cases (several viewers, revoked, expired and deleted-account sessions), and ADR 0007 is amended so the suite gate accepts a route whose evidence is its own recorded cases. #6 closes when PR #94 merges; #96 tracks the rest.
- **Frontends**: Dioxus replaces `next-app` on the web and replaces the Expo app on Android, iOS and iPadOS. egui is the native desktop app on macOS, Windows, Linux and FreeBSD, using AccessKit. See ADR 0009 and ADR 0010. #14 is closed as decided. The Dioxus web tracer is #102, the accessibility and web epic is #101, the mobile epic is #111 with its bake-off spike #123, desktop CI is #120, and the three-column `PARITY.md` frontend is #108.
- **Per-slice scope**: a slice also builds its screens in Dioxus web and egui desktop. Until the tracer lands, it files a follow-up ticket for that part instead. The screens of slices already merged are #103 to #107.

## Where to look

- The port, its gates and how to run them: [`rust/docs/rust-port.md`](../rust-port.md).
- Decisions: [`rust/docs/adr/`](../adr/); words: [`GLOSSARY.md`](../../../GLOSSARY.md).
- The plan: spec [#1](https://github.com/jonasbove/theta/issues/1) and its sub-issues with
  blocking edges; the next slice is any open ticket whose blockers are closed.
- Run 3's handoff, `run-3.md`, follows this one.

## Suggested skills

`tdd` and `implement` for the next ticket, `diagnosing-bugs` for a replay mismatch,
`code-review` before every merge, `pr` for the body, `handoff` at the end of the run
(read `.claude/skills/<name>/SKILL.md`).
