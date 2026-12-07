# A row is ported only when a named gate proves it

Nothing in the port counts as done because somebody says so. `PARITY.md` has one row per thing to port, pinned to an upstream baseline, and a row's status may only say `rust-replay-100%` or `done (verified by <gate>)` when a command anyone can rerun has passed: the replay of recorded HTTP traffic through the front door (status, headers, body, outbound mail and HTTP, database state), the contract test of the handler's responses against `backend/openapi.json`, and tests that show who must NOT see a thing. Parity is the share of such rows. We chose this because a port of this size is done by many sessions, human and agent, and "looks equivalent" does not survive that; and because the cost of a visibility regression in a community platform is a leak, not a bug.

## Considered Options

- **Run the existing backend test suite against Rust.** Not the only gate, because its test files drive Fastify in-process and half of them reach into the process. It became a gate beside the replay once the suite could send its requests over HTTP: [ADR 0007](0007-the-originals-test-suite-runs-over-http.md).

## Consequences

- A slice starts by making sure the recording exercises it; code that no case reaches cannot be marked done.
- Behaviour the recording deliberately switches off (rate limiting, the session cache) or cannot see (third-party calls) stays not-done until it has a gate of its own.
- The canary (the original replayed against its own recording) runs first in CI. When it fails, the recording is stale and nothing else is trusted.
