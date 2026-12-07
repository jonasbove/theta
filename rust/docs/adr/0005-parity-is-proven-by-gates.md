# A row is ported only when a named gate proves it

Nothing in the port counts as done because somebody says so. `PARITY.md` has one row per thing to port, pinned to an upstream baseline, and a row's status may only say `rust-replay-100%` or `done (verified by <gate>)` when a command anyone can rerun has passed: the replay of recorded HTTP traffic through the front door (status, headers, body, outbound mail and HTTP, database state), the contract test of the handler's responses against `backend/openapi.json`, and tests that show who must NOT see a thing. Parity is the share of such rows. We chose this because a port of this size is done by many sessions, human and agent, and "looks equivalent" does not survive that; and because the cost of a visibility regression in a community platform is a leak, not a bug.

## Considered Options

- **Port the existing backend test suite and run it against Rust.** Kept as a later option, not the gate: 123 of its test files drive Fastify in-process with per-test databases, so they cannot target another process without a bridge.

## Consequences

- A slice starts by making sure the recording exercises it; code that no case reaches cannot be marked done.
- Behaviour the recording deliberately switches off (rate limiting, the session cache) or cannot see (third-party calls) stays not-done until it has a gate of its own.
- The canary (the original replayed against its own recording) runs first in CI. When it fails, the recording is stale and nothing else is trusted.
