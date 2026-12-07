# The backend is ported behind a front door that falls back to the original

The Rust backend replaces Fastify route by route, not in one cutover: a Rust process (Rust Anything's `app front-door`, axum) owns the listening port, answers the routes that have been wired, and proxies everything else to the original, which stays unchanged and shares the same Postgres. We chose this because Theta has 342 operations, a privacy model that must never regress, and an upstream that keeps moving; a path-based strangler lets every step be small, proven by replay, and reversible with an environment variable.

A wired route also falls back when the original would have answered before its handler ran (router limits, schema validation the port has not reproduced) or when the Rust handler fails. A bug in the port then degrades to the old behaviour, and the replay report's fallback rate shows it.

## Considered Options

- **Rewrite, then switch.** Rejected: parity could only be claimed at the end, and upstream changes for months would have to be chased in a codebase nobody runs.
- **Rust modules inside the Node process (napi-rs), unit by unit.** This is what `rust-anything analyze` suggests per unit. Rejected as the main path: the analysis puts nearly every backend unit in one import cycle, and the value at risk is in SQL and HTTP behaviour, which a process boundary tests better than a function boundary.
- **Fastify in front, calling Rust for some routes.** Rejected: the end state needs Rust to own the socket, and the fallback direction would have to be reversed later.

## Consequences

- State that lives in one process's memory (the rate limiter, the sign-in limits, the session cache, the poll floor) is not shared between the two by itself. It is shared through Postgres: [ADR 0006](0006-shared-state-lives-in-postgres.md).
- The generated front door starts the original as a child process. A deployment needs it to proxy to an already-running original instead; that is not built yet.
