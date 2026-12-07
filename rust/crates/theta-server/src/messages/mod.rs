//! The sentences more than one area answers with, in Danish, English and
//! Greenlandic. Ported from `backend/src/messages/`: `problems.ts`,
//! `errors.ts`, `http.ts` and `shared.ts`, the tables a problem can carry
//! without a route of its own. An area's own table (`groups.ts`, `posts.ts`,
//! …) is ported with the area, as a type that implements
//! [`Localized`](crate::locale::Localized) in the area's module.
//!
//! Every sentence here is held to the original's by
//! `tests/problem_catalogue.rs`. The Greenlandic side is what the original
//! SENDS: a key it lists as `klPending` (not yet reviewed) goes out in
//! Danish, so it is Danish here.

pub mod errors;
pub mod http;
pub(crate) mod problems;
pub mod shared;
