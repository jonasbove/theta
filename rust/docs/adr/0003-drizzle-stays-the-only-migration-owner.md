# Drizzle stays the only owner of the schema until the port is complete

The Rust code uses the schema as the Drizzle migrations in `backend/drizzle` leave it and never migrates: no `sqlx migrate`, no schema of its own, and queries are checked at run time against a database Drizzle built rather than at compile time against a schema file kept in `rust/`. We chose this because two migration owners over one database is a standing risk of drift for the whole length of the port, and because upstream ships migrations continuously; the fork must be able to merge them without a Rust-side counterpart. Ownership moves once, at the very end, when no TypeScript reads the database any more.

## Consequences

- The replay snapshot is DATA only, loaded into a schema built by `pnpm db:migrate`; a migration that changes what the rows look like fails the snapshot check and forces a new recording.
- A slice that needs a schema change has to make it as a Drizzle migration, upstream-style, or wait.
