/**
 * The replay snapshot's PERSONAS: every made-up person, and where they stand.
 * One list, read by widen-snapshot.mts (which creates the ones the seed does
 * not), make-fixtures.mts (one pre-made session each) and, through
 * `make-fixtures.mts --tokens`, gen-inputs.mjs.
 *
 * Where a name could carry the standing it does, so a case name reads
 * without this file: Pernille is Pending, Ida Invited, Bent Banned, Erik
 * Expelled, Susanne Suspended (as a member), Mads a Moderator, Asta an Admin
 * of the parent only, Stig platform Staff, Dorte Deleted, Ulla Unactivated,
 * Emma English, Gorm has the Gammel (legacy) password hash. Kasper's account
 * is suspended and Nuka's language is Greenlandic.
 *
 * `standing` is for the reader; the rows are made in widen-snapshot.mts. The
 * three groups a status persona stands in are Haveklubben Østerbro (public),
 * Digitale frivillige (private) and Planlægning af sommerfesten (secret).
 */
/** When everything that must not run out ends: sessions and suspensions. */
export const FAR = "2099-01-01T00:00:00Z";
export const emailOf = (key: string) => `${key}@theta.test`;

export interface Persona {
  key: string;
  first: string;
  last: string;
  /** Created by backend/tools/seed-local, not by widen-snapshot.mts. */
  seeded?: true;
  /** The session's name where it is not the persona's key, and why it fails. */
  session?: { name: string; expires?: string; revoked?: string };
  standing: string;
}

export const PERSONAS: Persona[] = [
  { key: "mette", first: "Mette", last: "Jensen", seeded: true, standing: "member of every group; admin of the public group and its private sub-group" },
  { key: "ole", first: "Ole", last: "Pedersen", seeded: true, standing: "member of the public group only: the stranger to the private and secret ones" },
  { key: "anne", first: "Anne", last: "Larsen", seeded: true, standing: "member of the public parent and its open sub-group, not of its private sub-group" },
  { key: "karin", first: "Karin", last: "Holm", seeded: true, standing: "platform staff; admin of the private and the secret group, outside the public one" },
  { key: "jens", first: "Jens", last: "Nielsen", seeded: true, session: { name: "jens-revoked", revoked: "2026-12-01T00:00:00Z" }, standing: "a member whose only session is revoked" },
  { key: "soeren", first: "Søren", last: "Madsen", seeded: true, session: { name: "soeren-expired", expires: "2026-12-01T00:00:00Z" }, standing: "a member whose only session has expired" },

  { key: "pernille", first: "Pernille", last: "Friis", standing: "PENDING in the private and the secret group; outside the public one" },
  { key: "ida", first: "Ida", last: "Lund", standing: "INVITED to the public, the private and the secret group" },
  { key: "bent", first: "Bent", last: "Krogh", standing: "BANNED (permanently) from all three" },
  { key: "erik", first: "Erik", last: "Dahl", standing: "EXPELLED from all three" },
  { key: "susanne", first: "Susanne", last: "Bach", standing: "active member of all three, SUSPENDED in each until 2099" },
  { key: "mads", first: "Mads", last: "Møller", standing: "MODERATOR of all three" },
  { key: "asta", first: "Asta", last: "Winther", standing: "ADMIN of the public parent only: inherited admin over its sub-groups, no row in them" },
  { key: "kasper", first: "Kasper", last: "Juhl", standing: "member of the public and the private group; the ACCOUNT is suspended until 2099" },
  { key: "dorte", first: "Dorte", last: "Brandt", standing: "member of the public and the private group; the ACCOUNT is deleted" },
  { key: "ulla", first: "Ulla", last: "Schmidt", standing: "member of the public and the private group; the ACCOUNT was never activated" },
  { key: "emma", first: "Emma", last: "Clausen", standing: "member of the public group; stored locale `en`" },
  { key: "nuka", first: "Nuka", last: "Petersen", standing: "member of the public group; stored locale `kl`" },
  { key: "stig", first: "Stig", last: "Thomsen", standing: "platform STAFF (site moderator) and a member of no group at all" },
  { key: "gorm", first: "Gorm", last: "Olsen", standing: "member of the public group; the password is stored as a legacy PBKDF2 hash" },
];
