# Rust accepts Fastify's sessions and sets the same RLS viewer, rather than having auth of its own

A Rust handler authenticates with the session Fastify issued: the same `_t` cookie or bearer token, hashed with the same HKDF-derived key from `THETA_MASTER_KEYS`, looked up in the same `sessions` table, with the same last-seen stamping. It then runs every query in a transaction that sets `app.user_id` with `set_config(..., true)`, connected as the unprivileged `theta_app` role, and refuses to start as a role that bypasses row-level security. We chose this because both processes serve the same person in the same browser tab during the port, and because the database's RLS policies are the backstop of the privacy model: a second, parallel notion of "who is asking" would be a second place for that model to be wrong.

## Considered Options

- **A token exchange or signed header from the front door to Rust handlers.** Rejected: it adds a credential that exists only for the port and must be removed again.
- **Rust connects with a privileged role and enforces visibility in code only.** Rejected: it removes the backstop exactly where new, unproven code runs.

## Consequences

- The key ring, the token hash and the session lookup are ported byte for byte and pinned by golden vectors computed by the original.
- Rust repeats the original's application-level visibility predicates in its own SQL as well. RLS decides which rows exist; the predicates decide the status code, and the two disagree on purpose in places (platform staff pass some policies but not the content rule).
