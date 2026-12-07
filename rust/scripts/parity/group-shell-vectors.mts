/**
 * The ORIGINAL's group shell, as vectors: what
 * `rust/crates/theta-server/tests/group_shell.rs` holds the Rust port
 * (`theta-server/src/groups.rs`, `groups/shell.rs`, `media_url.rs`) to.
 *
 * Nothing here restates the original. It calls the original's OWN functions
 * and records what they answer:
 *
 *   mediaUrls     `mediaUrlV1Variant` (modules/media/sign-url.ts) under several
 *                 key rings, active keys, windows and instants. The replay
 *                 normalizes `exp=…&sig=…`, so these are what prove the
 *                 signature and the rounding of the expiry.
 *   documents     `serializeGroup` (modules/groups/serialize.ts) answered
 *                 through a route registered with `defineRoute` and the
 *                 `Group` response schema, as `GET /groups/{ref}` is, for rows
 *                 the recording has none of: sidebar cards, mentions, a pin,
 *                 a signed cover, an invitation that is gone. `body` is the
 *                 response as the string it was sent as.
 *   capabilities  (only with `--capabilities`, one JSON object per line, not
 *                 committed) `groupCapabilities`, `currentUserMembership` and
 *                 the rules they are made of (modules/groups/access.ts) for
 *                 EVERY access row a viewer can have: each membership status
 *                 and role, a suspension, an inherited admin, platform staff,
 *                 the anonymous viewer, over every privacy level, audience,
 *                 depth and setting.
 *
 * Run it from `backend/` so the imports resolve `node_modules`:
 *
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/group-shell-vectors.mts           # prints
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/group-shell-vectors.mts --write   # rewrites the committed file
 *   cd backend && node --experimental-strip-types ../rust/scripts/parity/group-shell-vectors.mts --capabilities
 *
 * The committed file is `rust/crates/theta-server/tests/vectors/group-shell.json`.
 * The Rust test runs this script too and fails when its output is not the
 * committed file. It needs no database and no network.
 */
import { writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// The original's modules open nothing at import, but `db/client.ts` refuses
// to load without a URL. Nothing below ever connects to it.
process.env.DATABASE_URL ??= "postgres://vectors@127.0.0.1:1/vectors";
// The published dev ring is only allowed on a local development process.
process.env.NODE_ENV = "development";
process.env.HOST = "127.0.0.1";
delete process.env.THETA_MASTER_KEYS;
delete process.env.THETA_ACTIVE_KEY_ID;
delete process.env.MEDIA_SIGNED_WINDOW_SECONDS;

const here = dirname(fileURLToPath(import.meta.url));
const backend = resolve(here, "../../../backend");
const require = createRequire(resolve(backend, "package.json"));
const pkg = async (name: string) => import(pathToFileURL(require.resolve(name)).href);
const src = async (path: string) => import(pathToFileURL(resolve(backend, "src", path)).href);

const { resetConfig } = await src("config.ts");
const access = await src("modules/groups/access.ts");

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

// ---------------------------------------------------------- capabilities

function* accessRows(): Generator<{ access: Record<string, unknown>; viewerId: number | null }> {
  const structures = [
    { parentId: null, audience: "open", viewerInParent: false, depth: 1, parentAdmins: [false] },
    ...[2, 3].flatMap((depth) =>
      [
        { audience: "open", viewerInParent: false },
        { audience: "open", viewerInParent: true },
        { audience: "members_only", viewerInParent: true },
        { audience: "members_only", viewerInParent: false },
      ].map((s) => ({ parentId: 7, ...s, depth, parentAdmins: [false, true] })),
    ),
  ];
  const standings: { status: string | null; role: string | null; suspendedUntil: string | null }[] = [
    { status: null, role: null, suspendedUntil: null },
  ];
  for (const role of ["member", "moderator", "admin"]) {
    standings.push({ status: "active", role, suspendedUntil: null });
    standings.push({ status: "active", role, suspendedUntil: "2099-01-01T00:00:00.000Z" });
    for (const status of ["pending", "banned", "invited", "expelled"]) {
      standings.push({ status, role, suspendedUntil: null });
    }
  }
  for (const s of structures) {
    for (const privacyLevel of ["public_group", "private_group", "secret_group"]) {
      for (const whoCanInvite of ["members", "moderators", "admins"]) {
        for (const documentsWhoCanUpload of ["members", "moderators_only"]) {
          const group = {
            groupId: 1,
            parentId: s.parentId,
            privacyLevel,
            name: "x",
            requiresApproval: false,
            applicationQuestions: [],
            moderationMode: "flag_mode",
            documentsWhoCanUpload,
            whoCanInvite,
            audience: s.audience,
            depth: s.depth,
          };
          // The anonymous viewer: no row, no parent, no staff.
          yield {
            access: { ...group, viewerInParent: false, viewerIsStaff: false, status: null, role: null, parentAdmin: false, suspendedUntil: null, suspensionReason: null },
            viewerId: null,
          };
          for (const standing of standings) {
            for (const parentAdmin of s.parentAdmins) {
              for (const viewerIsStaff of [false, true]) {
                yield {
                  access: {
                    ...group,
                    viewerInParent: s.viewerInParent,
                    viewerIsStaff,
                    status: standing.status,
                    role: standing.role,
                    parentAdmin,
                    suspendedUntil: standing.suspendedUntil,
                    suspensionReason: standing.suspendedUntil ? "Tonen" : null,
                  },
                  viewerId: 42,
                };
              }
            }
          }
        }
      }
    }
  }
}

if (process.argv.includes("--capabilities")) {
  const lines: string[] = [];
  for (const { access: row, viewerId } of accessRows()) {
    const live = { ...row, suspendedUntil: row.suspendedUntil ? new Date(row.suspendedUntil as string) : null };
    lines.push(
      JSON.stringify({
        access: row,
        viewerId,
        can: access.groupCapabilities(live, viewerId),
        membership: access.currentUserMembership(live),
        rules: {
          effectiveRole: access.effectiveRole(live),
          canAdminister: access.canAdminister(live),
          canModerate: access.canModerate(live),
          canParticipate: access.canParticipate(live),
          canUploadDocument: access.canUploadDocument(live),
          canInvite: access.canInvite(live),
          isSuspended: access.isSuspended(live),
          contentRuleAllows: access.contentRuleAllows(live),
          audienceAdmits: access.audienceAdmits(live),
        },
      }),
    );
  }
  process.stdout.write(lines.join("\n") + "\n", () => process.exit(0));
  await new Promise(() => {});
}

// ------------------------------------------------------------- media URLs

const signUrl = await src("modules/media/sign-url.ts");
const realNow = Date.now;
const b64 = (byte: number) => Buffer.alloc(32, byte).toString("base64");
const DEV_RING = null; // the published dev ring: k1
const TWO_KEYS = `k1:${b64(1)},k2:${b64(2)}`;

function configure(masterKeys: string | null, activeKeyId: string | null, window: number | null): void {
  const set = (name: string, value: string | null) => {
    if (value === null) delete process.env[name];
    else process.env[name] = value;
  };
  set("THETA_MASTER_KEYS", masterKeys);
  set("THETA_ACTIVE_KEY_ID", activeKeyId);
  set("MEDIA_SIGNED_WINDOW_SECONDS", window === null ? null : String(window));
  resetConfig();
}

const mediaUrls: Json[] = [];
for (const [masterKeys, activeKeyId] of [
  [DEV_RING, null],
  [TWO_KEYS, "k1"],
  [TWO_KEYS, "k2"],
] as const) {
  for (const window of [null, 2, 900]) {
    const w = window ?? 3600;
    configure(masterKeys, activeKeyId, window);
    // The first second of a window, its last millisecond, and one in between.
    for (const nowMs of [1_800_000_000_000 - (1_800_000_000 % w) * 1000, 1_800_000_000_000 - (1_800_000_000 % w) * 1000 + w * 1000 - 1, 1_796_112_345_678]) {
      Date.now = () => nowMs;
      for (const [uploadId, variant] of [
        [479375954535551, "cover"],
        [1, "s96"],
        [9007199254740991, "sq192"],
      ] as const) {
        for (const isPublic of [false, true]) {
          mediaUrls.push({
            masterKeys,
            activeKeyId,
            window,
            nowMs,
            uploadId,
            variant,
            isPublic,
            expiry: signUrl.signatureExpiry(),
            url: signUrl.mediaUrlV1VariantOrNull(uploadId, variant, isPublic),
          });
        }
      }
    }
  }
}
mediaUrls.push({ masterKeys: DEV_RING, activeKeyId: null, window: null, nowMs: 0, uploadId: null, variant: "cover", isPublic: false, expiry: null, url: signUrl.mediaUrlV1VariantOrNull(null, "cover", false) });
Date.now = realNow;
configure(DEV_RING, null, null);

// -------------------------------------------------------------- documents

const Fastify = (await pkg("fastify")).default;
const { z } = await pkg("zod");
const { validatorCompiler, serializerCompiler } = await pkg("fastify-type-provider-zod");
const { defineRoute } = await src("http/define-route.ts");
const { ok } = await src("http/envelope.ts");
const { installLocale } = await src("http/locale.ts");
const { GroupSchema } = await src("schemas/groups.ts");
const { serializeGroup } = await src("modules/groups/serialize.ts");

const app = Fastify({ genReqId: () => "req_vector" });
installLocale(app);
app.decorateRequest("authUser", null);
await app.register(
  async (scope: any) => {
    scope.setValidatorCompiler(validatorCompiler);
    scope.setSerializerCompiler(serializerCompiler);
    defineRoute(scope, {
      method: "POST",
      url: "/group",
      summary: "vectors",
      visibility: { kind: "public" },
      unverified: "allowed",
      schema: { body: z.any() },
      response: { data: GroupSchema },
      handler: async (request: any) => {
        const v = request.body;
        const row = { ...v.row, createdAt: new Date(v.row.createdAt) };
        const accessRow = { ...v.access, suspendedUntil: v.access.suspendedUntil ? new Date(v.access.suspendedUntil) : null };
        Date.now = () => v.nowMs;
        try {
          return ok(serializeGroup(row, accessRow, v.viewerId, v.coverIsPublic, null, v.render));
        } finally {
          Date.now = realNow;
        }
      },
    });
  },
  { prefix: "/api/v1" },
);
await app.ready();

const PARENT = 586247096632357;
const GROUP = 163311912076323;
const baseRow = {
  id: GROUP,
  name: "Bestyrelsen",
  description: "Bestyrelsens arbejdsrum: referater, budget og beslutninger.",
  privacyLevel: "public_group",
  requiresApproval: false,
  welcomeGreeting: "Bestyrelsens arbejdsrum: referater, budget og beslutninger.",
  applicationQuestions: [] as string[],
  sidebarCards: [] as Json[],
  coverImageId: null as number | null,
  parentId: null as number | null,
  parentName: null as string | null,
  ancestors: [] as Json[],
  depth: 1,
  audience: "open",
  moderationMode: "flag_mode",
  hiddenTabs: [] as string[],
  allowAnonymousPosts: false,
  allowPublicPosts: true,
  sharePostsInChat: false,
  shareEventsInChat: false,
  customEmojisEnabled: true,
  customEmojisWhoCanAdd: "admins_only",
  documentsWhoCanUpload: "moderators_only",
  whoCanInvite: "admins",
  baseLocation: null as string | null,
  locationLat: null as number | null,
  locationLng: null as number | null,
  memberCount: 14,
  documentCount: 2,
  customEmojiCount: 1,
  subGroupCount: 0,
  pendingFlagsCount: 3,
  pendingRequestsCount: 2,
  pendingSpamReportsCount: 1,
  isFavourite: false,
  isFollowing: false,
  unreadCount: 0,
  showWelcome: false,
  viewerStatus: null as string | null,
  viewerInvited: false,
  viewerRole: null as string | null,
  viewerParentAdmin: false,
  viewerInParent: false,
  viewerIsStaff: false,
  viewerSuspendedUntil: null as string | null,
  viewerSuspensionReason: null as string | null,
  createdAt: "2026-12-07T16:24:17.140Z",
};
type Row = typeof baseRow;
const baseAccess = {
  groupId: GROUP,
  parentId: null as number | null,
  privacyLevel: "public_group",
  name: "Bestyrelsen",
  requiresApproval: false,
  applicationQuestions: [] as string[],
  moderationMode: "flag_mode",
  documentsWhoCanUpload: "moderators_only",
  whoCanInvite: "admins",
  audience: "open",
  depth: 1,
  viewerInParent: false,
  viewerIsStaff: false,
  status: null as string | null,
  role: null as string | null,
  parentAdmin: false,
  suspendedUntil: null as string | null,
  suspensionReason: null as string | null,
};
type Access = typeof baseAccess;

interface Doc {
  name: string;
  row?: Partial<Row>;
  access?: Partial<Access>;
  viewerId?: number | null;
  coverIsPublic?: boolean;
  render?: { mentions: Json[]; cardGroups: Json[] };
}
const member = { status: "active", role: "member" };
const admin = { status: "active", role: "admin" };
const sub = { parentId: PARENT, audience: "members_only", depth: 2 };
const docs: Doc[] = [
  { name: "a public group, anonymously, with a public cover", row: { coverImageId: 479375954535551 }, coverIsPublic: true, viewerId: null },
  {
    name: "a members-only sub-group, as a member: the cover is signed and the parent is named",
    row: { ...sub, parentName: "Haveklubben Østerbro", ancestors: [{ id: PARENT, name: "Haveklubben Østerbro", depth: 1 }], coverImageId: 479375954535551, privacyLevel: "private_group", showWelcome: true, isFavourite: true, unreadCount: 4 },
    access: { ...sub, privacyLevel: "private_group", viewerInParent: true, ...member },
    coverIsPublic: false,
  },
  { name: "a sub-group whose parent the viewer may not list: the parent is not named", row: { ...sub, audience: "open" }, access: { ...sub, audience: "open" } },
  { name: "a private group, as a stranger: no greeting, may apply", row: { privacyLevel: "private_group", requiresApproval: true, applicationQuestions: ["Hvorfor?", "Hvem kender du?"] }, access: { privacyLevel: "private_group", requiresApproval: true } },
  { name: "a secret group, anonymously", row: { privacyLevel: "secret_group" }, access: { privacyLevel: "secret_group" }, viewerId: null },
  { name: "a moderator sees the queues", access: { status: "active", role: "moderator" } },
  { name: "an admin of a group at the deepest level", row: { depth: 3, parentId: PARENT }, access: { depth: 3, parentId: PARENT, ...admin } },
  { name: "an inherited admin with no row", row: { ...sub }, access: { ...sub, parentAdmin: true } },
  { name: "an inherited admin who is also a plain member", row: { ...sub }, access: { ...sub, parentAdmin: true, viewerInParent: true, ...member } },
  { name: "a suspended member", row: { showWelcome: true }, access: { ...member, suspendedUntil: "2099-01-01T00:00:00.000Z", suspensionReason: "Tonen i kommentarerne" } },
  { name: "invited, with the invitation still open", row: { viewerInvited: true, privacyLevel: "private_group" }, access: { status: "invited", role: "member", privacyLevel: "private_group" } },
  { name: "invited, and the invitation is gone", row: { viewerInvited: false, privacyLevel: "private_group" }, access: { status: "invited", role: "member", privacyLevel: "private_group" } },
  { name: "pending", row: { privacyLevel: "private_group" }, access: { status: "pending", role: "member", privacyLevel: "private_group" } },
  { name: "banned", access: { status: "banned", role: "member" } },
  { name: "expelled", access: { status: "expelled", role: "member" } },
  { name: "platform staff in no group", row: { privacyLevel: "private_group" }, access: { privacyLevel: "private_group", viewerIsStaff: true } },
  { name: "a follower with unread posts", row: { isFollowing: true, unreadCount: 7 } },
  { name: "no description", row: { description: null, welcomeGreeting: null } },
  { name: "a blank description", row: { description: " \n\t ", welcomeGreeting: null } },
  {
    name: "a description with markdown and mentions",
    row: { description: "# Velkommen\n\nSpørg @[42] eller @[43], ikke @[alle].\n\n- **et**\n- [to](https://example.org)", welcomeGreeting: "x" },
    access: { ...member },
    render: { mentions: [{ id: 42, name: "Anna Nielsen" }, { id: 44, name: null }], cardGroups: [] },
  },
  { name: "a pin on whole and fractional degrees", row: { baseLocation: "kommune:101", locationLat: 55, locationLng: 12.568337 } },
  { name: "hidden tabs and settings off their defaults", row: { hiddenTabs: ["begivenheder", "medier"], moderationMode: "approval_mode", allowAnonymousPosts: true, allowPublicPosts: false, sharePostsInChat: true, shareEventsInChat: true, customEmojisEnabled: false, customEmojisWhoCanAdd: "members", documentsWhoCanUpload: "members", whoCanInvite: "moderators" }, access: { moderationMode: "approval_mode", documentsWhoCanUpload: "members", whoCanInvite: "moderators", ...member } },
  {
    name: "sidebar cards, as a member: a list with nothing in it is left out",
    row: {
      subGroupCount: 2,
      sidebarCards: [
        { title: "Om os", body: "Skriv til @[42].\n\n*Tak*" },
        { kind: "text", title: "Tom" },
        { kind: "subgroups", title: "Undergrupper" },
        { kind: "groups", title: "Venner", groupIds: [900194175677628, 5, 137785707447300] },
        { kind: "groups", title: "Ingen", groupIds: [5] },
      ],
    },
    access: { ...member },
    render: {
      mentions: [{ id: 42, name: "Anna Nielsen" }],
      cardGroups: [
        { id: 137785707447300, name: "Kompost_holdet [*nyt*] <b> #1 ~x~ | \\ `y`", parentId: GROUP },
        { id: 472045609247864, name: "Nøgleholdet", parentId: GROUP },
        { id: 900194175677628, name: "Digitale frivillige", parentId: null },
      ],
    },
  },
  {
    name: "sidebar cards, as an admin: the picked ids and the empty lists are there to edit",
    row: {
      sidebarCards: [
        { kind: "subgroups", title: "Undergrupper" },
        { kind: "groups", title: "Venner", groupIds: [900194175677628, 5] },
        { kind: "groups", title: "Ingen" },
      ],
    },
    access: { ...admin },
    render: { mentions: [], cardGroups: [{ id: 900194175677628, name: "Digitale frivillige", parentId: null }] },
  },
];

const documents: Json[] = [];
for (const d of docs) {
  const input = {
    row: { ...baseRow, ...d.row },
    access: { ...baseAccess, ...d.access },
    viewerId: d.viewerId === undefined ? 42 : d.viewerId,
    coverIsPublic: d.coverIsPublic ?? false,
    render: d.render ?? { mentions: [], cardGroups: [] },
    nowMs: 1_796_112_345_678,
  };
  const res = await app.inject({ method: "POST", url: "/api/v1/group", payload: input });
  if (res.statusCode !== 200) throw new Error(`${d.name}: ${res.statusCode} ${res.body}`);
  documents.push({ name: d.name, ...(input as unknown as { [key: string]: Json }), body: res.body });
}

const json = `${JSON.stringify({ mediaUrls, documents }, null, 1)}\n`;
if (process.argv.includes("--write")) {
  writeFileSync(resolve(here, "../../crates/theta-server/tests/vectors/group-shell.json"), json);
}
await app.close();
// The original's modules keep handles open (pools, timers), so the process
// is ended by hand, once the pipe has taken everything.
if (process.argv.includes("--write")) process.exit(0);
process.stdout.write(json, () => process.exit(0));
