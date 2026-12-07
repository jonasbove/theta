# The original's test suite runs over HTTP against the front door

The original's backend suite is the largest statement of what Theta's API must do, and it drove Fastify in-process (`buildServer()` and `app.inject()`), so none of it could test Rust. With `THETA_SUITE_OVER_HTTP` set, `buildServer()` in a test file now starts a front door on the run's throwaway database and returns a stand-in whose `inject()` sends the request there over a socket; unset, which is all upstream ever runs, the suite is unchanged. We chose this (the owner's decision on [#15](https://github.com/jonasbove/theta/issues/15)) because it makes a wired route answer to the tests upstream wrote for it, with fixtures the recording does not have, at the cost of one gated `setupFiles` entry in an upstream file.

A front door is started per `buildServer()` call, not per run, and that is the costly half of the decision (a few seconds per test file): the suite truncates the database between files and resets identities, so an original that outlived a file would answer the next one from its caches, and a test that sets a variable and builds a second app must get a server that has it. How the pieces fit is in [`rust-port.md`](../rust-port.md#the-suite-over-http).

## Considered Options

- **Record cases from the suite's requests and replay them.** Rejected: a recorded case freezes the response, while a test states what matters about it (this viewer gets 404, that list has two rows in this order), and the suite's fixtures draw random names and ids, so a recording of it would have to be normalised until little is compared. It would also need the same edit to the harness to capture the requests.
- **Leave the suite as the original's own and widen the recording by hand.** This is what [ADR 0005](0005-parity-is-proven-by-gates.md) assumed. Rejected: every slice would re-derive by hand the cases upstream already wrote, and the negative visibility tests, the ones a port most needs, are the ones a hand-made recording is likeliest to miss. The recording stays: it compares whole responses, headers, outbound mail and database state, which the suite does not.
- **Port the tests to Rust.** Rejected for now: two suites to keep in step with an upstream that keeps moving, and the translation would itself be unproven.
- **One long-lived front door per run, or a front door that proxies to an already-running original (#13).** Rejected for the suite: the per-file truncation and the tests' own environment changes need a fresh pair of processes; see above.
- **Run a file with some of its tests left out.** Not done: a file is in the gate whole or not at all, so a file with one test that reads the in-process mail outbox is out with all its others. Per-test selection would mean editing upstream's test files or keeping test names in the list.

## Consequences

- A test that does more than ask over HTTP is not proven by this gate. A file that mocks a module, spies on a function, stubs `fetch`, installs the in-process mail outbox or job queue, reads the server's log, or resets a cache by calling into `src/` acts on the vitest process, and the server is now another process. Such a file either fails (listed `fails`, with the reason) or passes with those assertions proving nothing about the server (an outbox that is expected to be empty is empty). The `http` rows that use such a seam say so in their note.
- `inject({ remoteAddress })` cannot be honoured, and the stand-in has only `inject()`, `ready()` and `close()`; anything else throws and names itself.
- A `fails` row whose reason is a difference between the front door and the original is a finding with its own issue, not a permanent entry. The first is [#87](https://github.com/jonasbove/theta/issues/87).
- `backend/test/fork-over-http/` is inside upstream's `tsc` project (`test/**/*.ts`), so upstream's typecheck compiles it also with the variable unset. It has to type-check; it changes nothing that runs.
- A slice is not done until the files that ask for its routes pass over HTTP with Rust answering; this is in every ticket's acceptance criteria and in CI.
- Upstream's Backend CI runs on the fork's pull requests with the variable unset and must stay green: it is the proof that the default path is unchanged.
