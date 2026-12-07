/**
 * Computes the files the Rust notification catalogue is held to (issue #21),
 * by calling the ORIGINAL. FORK-ONLY. Run by make-vectors.sh from backend/,
 * never by hand.
 *
 *   node --experimental-strip-types make-vectors.mts <out dir>
 *
 * catalogue.json  every type the original's registry has: id, wire name,
 *                 legacy name, preference group, per-group override, mute
 *                 category and every `*_TYPES` list it is on; the hash of each
 *                 source file the answers came from, and the ICU that
 *                 formatted the dates.
 * vectors.jsonl   one call per line, answered in all three locales:
 *                 `{fn, now, args, out: {da, en, kl}}`, plus `declined` (why)
 *                 on a line the Rust side is expected to decline.
 *                   render       -> {key, params: [[name, value], …], text, href}
 *                                   or {throws: message}
 *                   excerpt      -> string | null
 *                   href         -> string
 *                   storedGroup  -> {id, name} | null
 *                 `params` is spelled as pairs because its ORDER is on the wire.
 *
 * The corpus, in this order:
 *   1. every call the original's own tests make (corpus/original-tests.jsonl,
 *      recorded by capture-test-inputs.sh);
 *   2. a grid generated from `NOTIFICATION_TYPES` itself, so a type upstream
 *      adds gets vectors on the next run: every type, with every payload field
 *      any arm reads present, absent, alone, in pairs and at each of its other
 *      values, as the bell calls the renderer (live group, actor label, a
 *      post or a comment) and as the push and mail jobs do (the stored group,
 *      no label); then every type with one, two and many actors. A grid input
 *      is kept only when the original answers it differently from every input
 *      kept before it for the same type and call shape;
 *   3. the adversarial set at the bottom of this file: unknown type ids, the
 *      labels the server wrote itself, names and titles that steer a
 *      Greenlandic ending, the clock at a year's end and at both DST changes,
 *      and what the Rust side declines.
 *
 * THE CLOCK IS AN INPUT. `formatSuspensionEnd` and `seriesDay` print the year
 * only when it is not this one, and ask `new Date()` which one this is. `Date`
 * is pinned for the whole run and every line records its `now`.
 */
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [outDir] = process.argv.slice(2);
if (!outDir) throw new Error("usage: make-vectors.mts <out dir>");

const here = import.meta.dirname;
const repo = join(here, "../../..");
const backend = join(repo, "backend");

// --- the pinned clock -------------------------------------------------------
const DEFAULT_NOW = "2026-12-07T12:00:00.000Z";
const RealDate = Date;
let nowMs = RealDate.parse(DEFAULT_NOW);
// Only `new Date()` and `Date.now()` are answered from the pin.
globalThis.Date = class extends RealDate {
  constructor(...args: unknown[]) {
    if (args.length === 0) super(nowMs);
    else super(...(args as [number]));
  }
  static override now(): number {
    return nowMs;
  }
} as DateConstructor;

// --- the original -----------------------------------------------------------
/** Every file the answers below come from; `catalogue.json` holds their hashes. */
const SOURCES = [
  "backend/src/modules/notifications/types.ts",
  "backend/src/modules/notifications/render.ts",
  "backend/src/messages/notifications.ts",
  "backend/src/messages/shared.ts",
  "backend/src/lib/i18n.ts",
  "backend/src/lib/anonymous.ts",
  "backend/src/modules/users/display-name.ts",
  "backend/src/modules/groups/path.ts",
  "backend/src/modules/groups/suspension.ts",
  "backend/src/modules/events/series.ts",
];
const types = await import(join(backend, "src/modules/notifications/types.ts"));
const render = await import(join(backend, "src/modules/notifications/render.ts"));
const { withLocale, LOCALES } = await import(join(backend, "src/lib/i18n.ts"));

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
type Data = Record<string, Json>;
type Group = { id: number; name: string } | null;
interface Input {
  notificationId: number;
  notificationType: number;
  rootPostId: number | null;
  postId: number | null;
  data: Data;
  group: Group;
  actorName: string | null;
  otherActorCount: number;
  otherActorNames: string[];
  memberPostIds?: number[];
  replyCounts?: { onPost: number; onComment: number };
}

/** One call, answered in every locale at `now`. */
function answer(fn: string, args: unknown[], now: string): Record<string, unknown> {
  nowMs = RealDate.parse(now);
  const out: Record<string, unknown> = {};
  for (const locale of LOCALES) {
    out[locale] = withLocale(locale, () => {
      if (fn === "render") {
        try {
          const r = render.renderNotification(args[0]);
          return { key: r.key, params: Object.entries(r.params), text: r.text, href: r.href };
        } catch (error) {
          return { throws: (error as Error).message };
        }
      }
      if (fn === "excerpt") return render.notificationExcerpt(args[0], args[1]);
      if (fn === "href") return render.notificationHref(args[0]);
      if (fn === "storedGroup") return render.storedGroup(args[0], args[1]);
      throw new Error(`no such call: ${fn}`);
    });
  }
  return out;
}

const lines: string[] = [];
function emit(fn: string, args: unknown[], opts: { now?: string; declined?: string } = {}): void {
  const now = opts.now ?? DEFAULT_NOW;
  const out = answer(fn, args, now);
  lines.push(JSON.stringify({ fn, now, args, out, ...(opts.declined ? { declined: opts.declined } : {}) }));
}

// --- 1. what the original's own tests asked ---------------------------------
const FN_OF: Record<string, string> = {
  renderNotification: "render",
  notificationExcerpt: "excerpt",
  notificationHref: "href",
  storedGroup: "storedGroup",
};
let captured = 0;
for (const line of readFileSync(join(here, "corpus/original-tests.jsonl"), "utf8").split("\n")) {
  if (!line) continue;
  const call = JSON.parse(line) as { fn: string; args: unknown[] };
  const fn = FN_OF[call.fn];
  if (!fn) throw new Error(`original-tests.jsonl has a call this script does not know: ${call.fn}`);
  emit(fn, call.args);
  captured++;
}

// --- 2. the grid ------------------------------------------------------------
/**
 * Every `data` field an arm of the renderer reads, with the values it tells
 * apart. The first value is the one a row "with everything" carries.
 */
const FIELDS: Record<string, Json[]> = {
  display_name: ["Ada Nielsen", "", "Anonym", "Bruger 42"],
  topic_title: ["Sommerfest", ""],
  event_title: ["Fællesspisning", "", "Yoga"],
  reaction: ["❤️", ""],
  review_note: ["Hold tonen", ""],
  rule_position: [2, "2"],
  rule_title: ["Vær venlig", ""],
  reported_display_name: ["Bo Berg", "Anonym", ""],
  is_reply_to_comment: [true, false, "true"],
  automatic: [true, false, 1],
  until: ["2026-12-24T10:26:00.000Z", "2027-02-01T08:05:00.000Z", ""],
  reason: ["Gentagne overtrædelser", ""],
  rejoin: [true, false],
  removal: ["deleted", "hidden", "other", ""],
  category: ["threats", "hate_speech", "child_sexual_material", "intimate_images", "fraud", "other", "unlisted", ""],
  group: ["Horne Land", ""],
  group_id: [7, 0, "7"],
  is_comment: [true, false],
  author_name: ["Cy Dahl", "Anonym", ""],
  outcome: ["removed", "dismissed"],
  shared: [true, false],
  sub_group_name: ["Horne Ungdom", ""],
  conversation_id: [55, "55", null],
  app_name: ["Kalender", ""],
  text: ["Mødet er flyttet", ""],
  href: ["https://app.example/x?y=1", "/grupper/7/opslag/3", ""],
  is_group: [true, false],
  added: [true, false],
  membership: ["left", "rejoined", "other"],
  call_started: ["audio", "", 1],
  missed_call: ["video", "audio", "", 1],
  series_repeat: ["weekly", "biweekly", "triweekly", "monthly", "yearly", ""],
  starts_at: ["2026-12-15T16:00:00.000Z", "2027-03-11T07:30:00.000Z", ""],
  cancelled_from: ["2026-12-19T23:30:00.000Z", "2027-01-05T10:00:00.000Z", ""],
  message: ["Der er desværre fuldt", ""],
  event_id: [31, "31"],
  invite_token: ["tok_abc", ""],
  user_id: [88, "88"],
  excerpt: ["Hej alle sammen", ""],
  attachments: [
    { image: 1 },
    { image: 3, video: 1 },
    { image: 1, video: 2, audio: 1, file: 4 },
    { audio: 2 },
    { file: 1 },
    { video: 1, audio: 1, file: 1 },
    { image: 0 },
    {},
    [],
    "billede",
  ],
};
const FULL: Data = Object.fromEntries(Object.entries(FIELDS).map(([k, v]) => [k, v[0] as Json]));
const without = (data: Data, key: string): Data => {
  const { [key]: _, ...rest } = data;
  return rest;
};

/** The payloads tried for each type, most telling first. */
function payloads(): Data[] {
  const out: Data[] = [FULL, {}];
  const names = Object.keys(FIELDS);
  for (const k of names) out.push(without(FULL, k));
  for (const k of names) for (const v of FIELDS[k]!.slice(1)) out.push({ ...FULL, [k]: v });
  const single: Data[] = [];
  for (const k of names) for (const v of FIELDS[k]!) single.push({ [k]: v });
  out.push(...single);
  for (let i = 0; i < single.length; i++) {
    for (let j = i + 1; j < single.length; j++) {
      const [a, b] = [single[i]!, single[j]!];
      if (Object.keys(a)[0] !== Object.keys(b)[0]) out.push({ ...a, ...b });
    }
  }
  return out;
}

const LIVE_GROUP = { id: 7, name: "Horne Land" };
/** How the renderer is called: the bell (a post, a comment, a row with nothing resolved) and the push job. */
const SHAPES: { name: string; input: (type: number, data: Data) => Input }[] = [
  {
    name: "bell, on a comment",
    input: (type, data) => ({
      notificationId: 900, notificationType: type, rootPostId: 100, postId: 105, data,
      group: LIVE_GROUP, actorName: "Ada Nielsen", otherActorCount: 0, otherActorNames: [],
    }),
  },
  {
    name: "bell, on a post",
    input: (type, data) => ({
      notificationId: 900, notificationType: type, rootPostId: 100, postId: 100, data,
      group: LIVE_GROUP, actorName: "Ada Nielsen", otherActorCount: 0, otherActorNames: [],
    }),
  },
  {
    name: "bell, nothing resolved",
    input: (type, data) => ({
      notificationId: 900, notificationType: type, rootPostId: null, postId: null, data,
      group: null, actorName: null, otherActorCount: 0, otherActorNames: [],
    }),
  },
  {
    name: "push, the stored group",
    input: (type, data) => ({
      notificationId: 900, notificationType: type, rootPostId: 100, postId: null, data,
      group: render.storedGroup(data, null), actorName: null, otherActorCount: 0, otherActorNames: [],
    }),
  },
];

/** One actor, two, three, many; and a count the names do not add up to. */
const ACTORS: Pick<Input, "actorName" | "otherActorCount" | "otherActorNames">[] = [
  { actorName: "Ada Nielsen", otherActorCount: 1, otherActorNames: ["Bo Berg"] },
  { actorName: "Ada Nielsen", otherActorCount: 2, otherActorNames: ["Bo Berg", "Cy Dahl"] },
  { actorName: "Ada Nielsen", otherActorCount: 3, otherActorNames: ["Bo Berg", "Cy Dahl"] },
  { actorName: "Ada Nielsen", otherActorCount: 4, otherActorNames: ["Bo Berg", "Cy Dahl", "Di Ek"] },
  { actorName: "Ada Nielsen", otherActorCount: 29, otherActorNames: ["Bo Berg", "Cy Dahl"] },
  { actorName: "Ada Nielsen", otherActorCount: 1, otherActorNames: [] },
  { actorName: "Ada Nielsen", otherActorCount: 2, otherActorNames: ["Bo Berg"] },
  { actorName: "Ada Nielsen", otherActorCount: 0, otherActorNames: ["Bo Berg"] },
  { actorName: null, otherActorCount: 1, otherActorNames: ["Bo Berg"] },
  { actorName: null, otherActorCount: 3, otherActorNames: ["Anonym", "Bruger 9"] },
  { actorName: "", otherActorCount: 1, otherActorNames: [""] },
];

const typeIds = Object.values(types.NOTIFICATION_TYPES) as number[];
const all = payloads();
let grid = 0;
for (const type of typeIds) {
  for (const shape of SHAPES) {
    // An input is kept when the original's answer to it is new for this type
    // and shape: a type that names nobody says the same with thirty actors.
    const seen = new Set<string>();
    const keep = (input: Input): void => {
      const key = JSON.stringify(answer("render", [input], DEFAULT_NOW));
      if (seen.has(key)) return;
      seen.add(key);
      emit("render", [input]);
      grid++;
    };
    for (const data of all) keep(shape.input(type, data));
    for (const actors of ACTORS) {
      keep({ ...shape.input(type, FULL), ...actors });
      keep({ ...shape.input(type, {}), ...actors });
    }
  }
  // Every type with several actors, whether or not that changes its answer.
  emit("render", [{ ...SHAPES[0]!.input(type, FULL), ...ACTORS[0]! }]);
  emit("render", [{ ...SHAPES[0]!.input(type, FULL), ...ACTORS[1]! }]);
  emit("render", [{ ...SHAPES[2]!.input(type, {}), ...ACTORS[4]! }]);
  grid += 3;
  const seen = new Set<string>();
  for (const data of all) {
    const key = JSON.stringify(answer("excerpt", [type, data], DEFAULT_NOW));
    if (seen.has(key)) continue;
    seen.add(key);
    emit("excerpt", [type, data]);
    grid++;
  }
}

// --- 3. the adversarial set -------------------------------------------------
const T = types.NOTIFICATION_TYPES as Record<string, number>;
const bell = SHAPES[0]!.input;
const bare = SHAPES[2]!.input;
let adversarial = 0;
const adv = (fn: string, args: unknown[], opts: { now?: string; declined?: string } = {}): void => {
  emit(fn, args, opts);
  adversarial++;
};

// A code this deploy does not know: the bland sentence, the `unknown` key.
for (const id of [0, -1, 1, 999, 1000, 1038, 2001, 65536]) {
  adv("render", [bell(id, FULL)]);
  adv("render", [bare(id, {})]);
  adv("render", [{ ...bell(id, FULL), otherActorCount: 2, otherActorNames: ["Bo Berg"] }]);
  adv("excerpt", [id, FULL]);
  adv("href", [{ ...bare(id, {}), group: { id: 0, name: "Uden id" } }]);
}

// Names: the labels the server wrote itself, blanks, and what `firstName` and
// the Greenlandic endings make of them.
const NAMES = [
  "Anonym", "Bruger 42", "Bruger 007", "Bruger 42 ", "bruger 42", "Bruger", "Bruger 4 2", "Bruger 0", "Bruger 9007199254740993",
  "Bruger 9007199254740992", "Bruger 1e+21", "anonym",
  "", " ", "  Ada  Nielsen ", "Ada Nielsen", "﻿Ada Bo", "Ada\u0085Bo", "Ada\tBo", "Ada Bo",
  "Ada", "Bo", "Kim", "Zoé", "Åse", "Mø", "MØ", "Ny", "Li aamma Bo", "Anna Holm", "Søren Å", "X Æ", "Ali B.", "Anne-Marie",
  "<b>Ada</b>", "Ada<br>", "a<b<c>", "Ada>", "<>", "Ada <3",
  "Hold 13", "Klub 48", "Gruppe 0", "Gruppe 1", "Gruppe 2", "Gruppe 5", "Gruppe 12", "Gruppe 20", "Gruppe 30", "Gruppe 40",
  "Gruppe 50", "Gruppe 60", "Gruppe 70", "Gruppe 80", "Gruppe 90", "Gruppe 99", "Gruppe 100", "Gruppe 101", "Gruppe 200",
  "Gruppe 1000", "Gruppe 1100", "Gruppe 2000", "Gruppe 1234", "Årgang 2026", "Vej 007", "A1", "٣",
  "Gruppe 99999999999999999999999", `Gruppe ${"9".repeat(400)}`, "😀", "Fest 🎉", "İ", "ı",
];
/** One type per way a name is used: a list of first names, each Greenlandic ending, a stored label. */
const NAME_TYPES = [
  "reaction", "membershipApproved", "groupMention", "reply", "inviteReceived", "pendingApproval", "directMessage",
  "eventMention", "eventRsvp", "groupContentRemovedByTheta", "appNotification",
].filter((name) => name in T);
for (const name of NAMES) {
  const data: Data = {
    display_name: name, topic_title: name, event_title: name, author_name: name, group: name, app_name: name,
  };
  for (const typeName of NAME_TYPES) {
    const type = T[typeName]!;
    adv("render", [{ ...bell(type, data), actorName: name, group: { id: 7, name } }]);
    adv("render", [{ ...bell(type, data), actorName: name, group: { id: 7, name }, otherActorCount: 2, otherActorNames: [name, "Bo Berg"] }]);
  }
  adv("render", [{ ...bare(T["postCreated"]!, data), group: render.storedGroup(data, null) }]);
  adv("render", [{ ...bell(T["reaction"]!, {}), actorName: "Ada Nielsen", otherActorCount: 1, otherActorNames: [name] }]);
  adv("excerpt", [T["dmReport"], { display_name: name, reported_display_name: "Bo Berg" }]);
  adv("excerpt", [T["dmReport"], { display_name: "Bo Berg", reported_display_name: name }]);
  adv("excerpt", [T["eventAttendanceDeclined"], { message: name, excerpt: "gemt" }]);
}

// A collapsed reply row, split by what each member answered.
for (const [onPost, onComment] of [[0, 0], [1, 0], [0, 1], [1, 1], [2, 0], [0, 2], [3, 1], [1, 3], [2, 2]] as const) {
  for (const is_reply_to_comment of [true, false]) {
    for (const actors of [ACTORS[0]!, ACTORS[3]!, { actorName: "Ada Nielsen", otherActorCount: 0, otherActorNames: [] }]) {
      adv("render", [{ ...bell(T["reply"]!, { is_reply_to_comment }), ...actors, replyCounts: { onPost, onComment } }]);
    }
  }
}
// `replyCounts` on a type that has no use for it.
adv("render", [{ ...bell(T["coComment"]!, {}), replyCounts: { onPost: 2, onComment: 2 } }]);

// The link: the group's id, the comment anchor and the members it names.
for (const typeName of ["reply", "coComment", "groupComment", "groupMention", "reaction", "postCreated", "pendingApproval", "mediaFailed"]) {
  const type = T[typeName]!;
  for (const group of [LIVE_GROUP, null, { id: 0, name: "Uden id" }, { id: -3, name: "Negativ" }]) {
    for (const [rootPostId, postId] of [[100, 105], [100, 100], [100, null], [null, 105], [null, null], [0, 0], [0, 5]] as const) {
      for (const data of [{}, { event_id: 31 }, { event_id: 0 }] as Data[]) {
        adv("href", [{ ...bell(type, data), group, rootPostId, postId }]);
        adv("href", [{ ...bell(type, data), group, rootPostId, postId, memberPostIds: [105, 104, 100, 104, 9] }]);
      }
    }
  }
}
adv("href", [{ ...bell(T["reply"]!, {}), memberPostIds: [] }]);
adv("href", [{ ...bell(T["reply"]!, {}), postId: 100, memberPostIds: [100] }]);
adv("href", [{ ...bell(T["reply"]!, {}), postId: 101, memberPostIds: [100, 100] }]);
// `inviteeJoined`: the list once there is more than one newcomer; the push's call has no count at all.
for (const otherActorCount of [undefined, 0, 1, 5]) {
  const { otherActorCount: _, ...input } = bell(T["inviteeJoined"]!, { user_id: 88 });
  adv("href", [otherActorCount === undefined ? input : { ...input, otherActorCount }]);
}
// The arm order: a direct message is matched before the root-post arms.
for (const data of [{}, { conversation_id: 55 }, { conversation_id: 0 }, { conversation_id: "55" }, { event_id: 31 }] as Data[]) {
  for (const typeName of ["directMessage", "mediaFailed", "appNotification", "eventRsvp", "eventAttendanceRequested", "eventPost"]) {
    adv("render", [bell(T[typeName]!, data)]);
    adv("render", [bare(T[typeName]!, data)]);
  }
}
// The decision page is addressed by the row's own id.
for (const notificationId of [1, 900, 0, 4294967296]) {
  for (const typeName of ["postRejected", "contentRemovedByTheta", "groupContentRemovedByTheta"]) {
    adv("href", [{ ...bell(T[typeName]!, {}), notificationId }]);
  }
}

// The stored group, as the push and mail jobs read it.
for (const data of [{}, { group: "Horne Land" }, { group_id: 7 }, { group: "Horne Land", group_id: 7 }, { group: "", group_id: 7 },
  { group: "Horne Land", group_id: 0 }, { group: 5, group_id: "7" }, { group: "Horne Land", group_id: null }] as Data[]) {
  for (const groupId of [null, 7, 0, 12]) adv("storedGroup", [data, groupId]);
}

// The clock: the year is printed only when it is not this one. The suspension
// compares UTC years, a cancelled series Copenhagen's; and both DST changes.
const INSTANTS = [
  "2026-12-31T22:59:59.999Z", "2026-12-31T23:00:00.000Z", "2026-12-31T23:30:00.000Z", "2027-01-01T00:00:00.000Z",
  "2026-03-29T00:59:59.000Z", "2026-03-29T01:00:00.000Z", "2026-10-25T00:59:59.000Z", "2026-10-25T01:00:00.000Z",
  "2026-07-01T22:00:00.000Z", "2026-01-05T08:05:00.000Z", "2026-02-28T23:00:00.000Z", "2028-02-29T11:00:00.000Z",
  "2026-05-01T10:00:00Z", "2026-05-08T10:00:00.5Z", "2026-05-15T12:00:00+02:00", "2026-05-22T08:00:00.123456-01:30",
  "2026-05-29T10:00:00.000Z", "2026-06-07T10:00:00.000Z", "2026-06-13T10:00:00.000Z", "2026-08-31T21:59:00.000Z",
  "2026-09-15T10:00:00.000Z", "2026-12-09T18:00:00.000Z", "2026-09-30T22:00:00.000Z", "2026-11-03T05:07:00.000Z", "2026-04-09T10:11:00.000Z", "1996-10-27T00:30:00.000Z",
  "2099-12-31T23:59:59.000Z",
];
const NOWS = [DEFAULT_NOW, "2026-12-31T23:30:00.000Z", "2027-01-01T00:30:00.000Z", "2026-01-01T00:00:00.000Z"];
for (const at of INSTANTS) {
  for (const now of NOWS) {
    adv("render", [bell(T["membershipSuspended"]!, { until: at, reason: "Spam" })], { now });
    adv("render", [bell(T["eventCancelled"]!, { event_title: "Yoga", cancelled_from: at })], { now });
  }
  for (const series_repeat of ["weekly", "biweekly", "triweekly", "monthly"]) {
    adv("render", [bell(T["eventCreated"]!, { event_title: "Yoga", series_repeat, starts_at: at })]);
  }
}

// A row an older build wrote, or one written by hand: the loose ends of JS.
adv("render", [bell(T["directMessage"]!, { call_started: "" })]);
adv("render", [bell(T["directMessage"]!, { missed_call: "", added: true })]);
adv("render", [bell(T["directMessage"]!, { membership: "left", is_group: "true" })]);
adv("render", [bell(T["mediaFailed"]!, { conversation_id: "x" })]);
adv("render", [bell(T["mediaFailed"]!, { conversation_id: false })]);
adv("render", [bell(T["postRejected"]!, { rule_position: 0, rule_title: "Nul" })]);
adv("render", [bell(T["postRejected"]!, { rule_position: -1, rule_title: "Minus", review_note: "Note" })]);
adv("render", [bell(T["postRejected"]!, { rule_position: 2.5, rule_title: "Halv" })]);
adv("render", [bell(T["eventRsvp"]!, { event_id: 31.5 })]);
adv("render", [bell(T["eventRsvp"]!, { event_id: -31 })]);
adv("render", [bell(T["eventRsvp"]!, { event_id: 9007199254740993 })]);
adv("render", [bell(T["inviteeJoined"]!, { user_id: 0.5 })]);
adv("render", [bell(T["postRejected"]!, { rule_position: 1234567.125, rule_title: "Brøk" })]);
for (const attachments of [
  { image: 2.5 }, { image: -1 }, { image: -1, video: 1 }, { image: true }, { image: null, file: 2 }, { image: false, video: true },
  { image: 1, video: 1 }, { image: 2, video: 2, audio: 2, file: 2 }, { audio: 1 }, { other: 3 }, null, 3, true,
] as Json[]) {
  adv("excerpt", [T["postCreated"], { attachments }]);
  adv("excerpt", [T["postCreated"], { attachments, excerpt: "" }]);
}
adv("excerpt", [T["postCreated"], { excerpt: 5 }]);
adv("excerpt", [T["eventAttendanceDeclined"], { message: "", excerpt: "gemt" }]);
adv("excerpt", [T["dmReport"], { display_name: "Ada", excerpt: "gemt" }]);

// --- what the Rust side declines (each is named in the module's header) ------
const D_DATE = "a date that is not an RFC 3339 instant from 1996 on";
for (const at of ["i morgen", "2026-12-24", "2026-12-24T10:26", "2026-12-24 10:26:00Z", "Dec 24, 2026", "1995-06-01T10:00:00.000Z", "2026-13-01T00:00:00Z",
  "2026-02-30T10:00:00Z", "2026-05-01T24:00:00Z", "2026-05-01T10:00:60Z", "2026-05-01t10:00:00z", "2026-05-01T10:00:00+0200", "2026-05-01T10:00:00.Z",
  "2026-05-01T10:00:00+24:00", " 2026-05-01T10:00:00Z", "+002026-05-01T10:00:00Z"]) {
  adv("render", [bell(T["membershipSuspended"]!, { until: at })], { declined: D_DATE });
  adv("render", [bell(T["eventCancelled"]!, { cancelled_from: at })], { declined: D_DATE });
  adv("render", [bell(T["eventCreated"]!, { series_repeat: "weekly", starts_at: at })], { declined: D_DATE });
}
const D_NUMBER = "a number that is neither a whole number JavaScript holds exactly nor a plain decimal";
adv("render", [bell(T["postRejected"]!, { rule_position: 1e21, rule_title: "Enorm" })], { declined: D_NUMBER });
adv("render", [bell(T["postRejected"]!, { rule_position: 1e20, rule_title: "Stor" })], { declined: D_NUMBER });
adv("render", [bell(T["eventRsvp"]!, { event_id: 1e-7 })], { declined: D_NUMBER });
adv("render", [bell(T["inviteeJoined"]!, { user_id: 0.000001 })], { declined: D_NUMBER });
// Declined even where the original never prints the number: the link is built in one pass.
adv("render", [bell(T["membershipApproved"]!, { event_id: 1e-7 })], { declined: D_NUMBER });
adv("excerpt", [T["postCreated"], { attachments: { image: 1e21 } }], { declined: D_NUMBER });
// The server's own label for a person with no name, with an id no account has.
for (const name of ["Bruger 100000000000000000000", "Bruger 9007199254740994"]) {
  adv("render", [{ ...bell(T["reply"]!, {}), actorName: name }], { declined: D_NUMBER });
  adv("render", [bare(T["reply"]!, { display_name: name })], { declined: D_NUMBER });
  adv("render", [{ ...bell(T["reaction"]!, {}), otherActorCount: 1, otherActorNames: [name] }], { declined: D_NUMBER });
  adv("render", [bell(T["groupContentRemovedByTheta"]!, { author_name: name })], { declined: D_NUMBER });
  adv("render", [bell(T["dmReport"]!, { reported_display_name: name })], { declined: D_NUMBER });
  adv("excerpt", [T["dmReport"], { display_name: name, reported_display_name: "Bo Berg" }], { declined: D_NUMBER });
  adv("excerpt", [T["dmReport"], { display_name: "Bo Berg", reported_display_name: name }], { declined: D_NUMBER });
  // Left alone where the original never reads it as a label.
  adv("render", [{ ...bell(T["membershipApproved"]!, {}), group: { id: 7, name } }]);
  adv("render", [{ ...bell(T["reaction"]!, {}), otherActorNames: [name] }]);
}
const D_GROUP_ID = "a stored group id that is not a whole number JavaScript holds exactly";
adv("storedGroup", [{ group_id: 7.5 }, null], { declined: D_GROUP_ID });
adv("storedGroup", [{ group: "Horne Land", group_id: 1e20 }, null], { declined: D_GROUP_ID });
adv("storedGroup", [{ group: "Horne Land", group_id: 7.5 }, 7]);
const D_CATEGORY = "a category that names a property every JavaScript object inherits";
for (const category of ["toString", "constructor", "__proto__", "hasOwnProperty", "valueOf", "isPrototypeOf",
  "propertyIsEnumerable", "toLocaleString", "__defineGetter__", "__defineSetter__", "__lookupGetter__", "__lookupSetter__"]) {
  adv("render", [bell(T["contentRemovedByTheta"]!, { category })], { declined: D_CATEGORY });
  adv("render", [bell(T["groupContentRemovedByTheta"]!, { category })], { declined: D_CATEGORY });
}
const D_COUNT = "an attachment count that is not a number, a boolean or null";
for (const attachments of [{ image: "3" }, { image: [2] }, { file: {} }, { video: "" }] as Json[]) {
  adv("excerpt", [T["postCreated"], { attachments }], { declined: D_COUNT });
}

// --- the catalogue ----------------------------------------------------------
const typeNames = Object.keys(types.NOTIFICATION_TYPES);
/** Every exported list of type names (`BELL_TYPES`, `GROUPABLE_TYPES`, …), found, not listed. */
const sets = Object.entries(types as Record<string, unknown>)
  .filter(([name, value]) => name.endsWith("_TYPES") && Array.isArray(value))
  .map(([name, value]) => [name, value as string[]] as const)
  .sort(([a], [b]) => (a < b ? -1 : 1));
const sha256 = (path: string) => createHash("sha256").update(readFileSync(join(repo, path))).digest("hex");
const catalogue = {
  comment: "Computed by rust/scripts/notifications/make-vectors.sh from the original. Do not edit.",
  icu: process.versions.icu,
  sources: Object.fromEntries(SOURCES.map((path) => [path, sha256(path)])),
  unknownWireName: types.wireNameFor(0),
  sets: sets.map(([name]) => name),
  types: typeNames.map((name) => {
    const id = types.NOTIFICATION_TYPES[name] as number;
    return {
      name,
      id,
      wireName: types.wireNameFor(id),
      legacyName: types.LEGACY_NAMES[name] ?? null,
      preferenceGroup: types.preferenceGroupFor(id),
      groupOverrideField: types.groupOverrideFieldFor(id),
      muteCategory: types.muteCategoryFor(id),
      moderation: types.MODERATION_TYPE_IDS.includes(id),
      sets: sets.filter(([, members]) => members.includes(name)).map(([set]) => set),
    };
  }),
};

writeFileSync(join(outDir, "catalogue.json"), `${JSON.stringify(catalogue, null, 2)}\n`);
writeFileSync(join(outDir, "vectors.jsonl"), `${lines.join("\n")}\n`);
console.log(
  `catalogue.json: ${catalogue.types.length} types, ${catalogue.sets.length} lists\n` +
    `vectors.jsonl: ${lines.length} calls (${captured} from the original's tests, ${grid} from the grid, ${adversarial} adversarial)`,
);
