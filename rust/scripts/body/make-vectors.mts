/**
 * Computes the vector files the Rust body renderer is held to (issue #19),
 * by calling the ORIGINAL over a fixed corpus. FORK-ONLY. Run by
 * make-vectors.sh from backend/, never by hand.
 *
 *   node --experimental-strip-types make-vectors.mts <snapshot.json> <out dir>
 *
 * The corpus, in this order:
 *   1. every call the original's own renderer tests make
 *      (corpus/original-tests.jsonl, recorded by capture-test-inputs.sh);
 *   2. every raw body in the replay snapshot (posts, event descriptions,
 *      broadcasts, group descriptions, sidebar text cards, and messages,
 *      opened with the original's own code),
 *      rendered with the mentions the original's lookups would resolve: live
 *      accounts only;
 *   3. the adversarial set (corpus/adversarial.mjs).
 *
 * A rendered body is one `fn: "body"` line holding the render and everything a
 * write path derives from it: the mention scan, the excerpts (cut, cut as
 * before OSO-1140, and with mention labels applied), the plain texts, the
 * blocks rendered back to HTML, and whether the route would call it empty.
 *
 * Output (one JSON object per line, `{fn, args, out}`; a `Map` argument is
 * spelled `{"$map": [[key, value], …]}`, and an options object many bodies
 * share is a `{fn: "preset"}` line referred to as `{"$preset": name}`):
 *   vectors.jsonl    everything above
 *   sanitizer.jsonl  the original's sanitizer on raw HTML: one case per tag,
 *                    attribute and URL scheme, generated FROM the allowlist
 *                    the original passes to sanitize-html (captured on its
 *                    first call, since markdown.ts does not export it)
 */
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const [snapshotPath, outDir] = process.argv.slice(2);
if (!snapshotPath || !outDir) throw new Error("usage: make-vectors.mts <snapshot.json> <out dir>");
if (process.env["THETA_AUDIT_NO_DK"]) throw new Error("THETA_AUDIT_NO_DK must be unset: it changes the TLD list");

const here = import.meta.dirname;
const backend = join(here, "../../../backend");

// --- the original, with its sanitizer options captured ----------------------
// `SANITIZE` is a module-private constant of markdown.ts, and an ES module's
// import of sanitize-html cannot be swapped from outside. But sanitize-html's
// first act is `Object.assign({}, sanitizeHtml.defaults, options)`, so for the
// length of ONE render `Object.assign` is watched for exactly that call and
// the options object it was handed is kept.
const require = createRequire(join(backend, "src/lib/markdown.ts"));
const realSanitize = require("sanitize-html") as ((html: string, options?: object) => string) & {
  defaults: Record<string, unknown>;
};
let sanitizeOptions: Record<string, unknown> | undefined;

const markdown = await import(join(backend, "src/lib/markdown.ts"));
const excerptMod = await import(join(backend, "src/modules/content/excerpt.ts"));
const mentionText = await import(join(backend, "src/modules/content/mention-text.ts"));
const { displayName } = await import(join(backend, "src/modules/users/display-name.ts"));
const { cases: adversarial, FULL } = await import(join(here, "corpus/adversarial.mjs"));
/** Options many bodies share, written once (`{"$preset": name}` in `args`). */
const PRESETS: Record<string, unknown> = { full: FULL };

const realAssign = Object.assign;
Object.assign = ((target: object, ...sources: unknown[]) => {
  if (sources[0] === realSanitize.defaults && sources[1]) sanitizeOptions ??= sources[1] as Record<string, unknown>;
  return realAssign(target, ...sources);
}) as typeof Object.assign;
try {
  markdown.renderBody("x");
} finally {
  Object.assign = realAssign;
}
if (!sanitizeOptions) throw new Error("could not capture the options markdown.ts passes to sanitize-html");
const SANITIZE = sanitizeOptions;

const fns: Record<string, (...args: never[]) => unknown> = {
  renderBody: markdown.renderBody,
  renderMarkdown: markdown.renderMarkdown,
  blocksToHtml: markdown.blocksToHtml,
  extractMentionRefs: markdown.extractMentionRefs,
  extractMentions: markdown.extractMentions,
  extractMentionUserIds: markdown.extractMentionUserIds,
  mentionShown: markdown.mentionShown,
  excerpt: excerptMod.excerpt,
  excerptCutAnywhere: excerptMod.excerptCutAnywhere,
  htmlMentionsEveryone: markdown.htmlMentionsEveryone,
  excerptFromHtml: excerptMod.excerptFromHtml,
  plainTextFromHtml: excerptMod.plainTextFromHtml,
  plainTextWithBreaks: excerptMod.plainTextWithBreaks,
  mentionIdsInText: mentionText.mentionIdsInText,
  applyMentionLabels: mentionText.applyMentionLabels,
  // What every write route asks before it refuses with `bodyEmpty`
  // (`composed.bodyRaw.trim() === ""`, e.g. modules/content/comment.ts).
  // The original has no function for it: this IS the expression, so the
  // vector pins JavaScript's `trim`, which is where a port can differ.
  bodyIsEmpty: ((raw: string) => raw.trim() === "") as never,
};

type Json = unknown;
const decode = (value: Json): unknown => {
  if (Array.isArray(value)) return value.map(decode);
  if (value && typeof value === "object") {
    const map = (value as { $map?: [unknown, Json][] }).$map;
    if (map) return new Map(map.map(([k, v]) => [k, decode(v)]));
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, decode(v)]));
  }
  return value;
};
const encode = (value: unknown): Json => {
  if (value instanceof Map) return { $map: [...value.entries()].map(([k, v]) => [k, encode(v)]) };
  if (Array.isArray(value)) return value.map(encode);
  if (value && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, encode(v)]));
  }
  return value === undefined ? null : value;
};

const notWellFormed: string[] = [];
const lines: string[] = [JSON.stringify({ fn: "preset", name: "full", options: FULL })];
const seen = new Set<string>();
/** Call the original and record it; `args` are in the wire (`$map`) form. */
function record(fn: string, args: Json[]): unknown {
  const call = fns[fn];
  if (!call) throw new Error(`no such function: ${fn}`);
  const out = (call as (...a: unknown[]) => unknown)(...(decode(args) as unknown[]));
  const key = JSON.stringify({ fn, args });
  if (!seen.has(key)) {
    seen.add(key);
    lines.push(JSON.stringify({ fn, args, out: encode(out) }));
  }
  return out;
}

interface Options {
  mentions?: { id: number; name?: string | null }[];
  customEmoji?: { $map: [string, string][] };
  botAddressLength?: number;
  mentionsEveryone?: boolean;
}

/**
 * One body, and everything a write path derives from it, as ONE line
 * (`fn: "body"`), so a long raw text is stored once and not once per call.
 */
function body(raw: string, options?: Options): void {
  const args = options ? [raw, options] : [raw];
  const key = JSON.stringify({ fn: "body", args });
  if (seen.has(key)) return;
  seen.add(key);
  const call = <T,>(fn: string, ...a: unknown[]): T => (fns[fn] as (...x: unknown[]) => T)(...a);
  const rendered = call<{ bodyHtml: string; bodyBlocks: unknown }>("renderBody", ...(decode(args) as unknown[]));
  const labels = new Map((options?.mentions ?? []).map((m) => [m.id, displayName({ id: m.id, name: m.name ?? null })]));
  // To keep the file small, a value that repeats another is left out:
  //   excerpts[n].cutAnywhere / .labelled   absent = same as excerpts[n].cut
  //   excerpts["20"], excerpts["300"]       absent = same as excerpts["100"]
  //   blocksToHtml                          absent = same as bodyHtml
  //   plainTextFromHtml                     absent = same as excerptFromHtml
  type Excerpt = { cut: string; cutAnywhere?: string; labelled?: string };
  const excerpts: Record<string, Excerpt> = {};
  const same = (x: Excerpt, y: Excerpt | undefined): boolean => JSON.stringify(x) === JSON.stringify(y);
  for (const length of [excerptMod.NOTIFICATION_EXCERPT_LENGTH, 20, 300]) {
    const cut = call<string>("excerpt", raw, length);
    // The pre-OSO-1140 cut can fall inside a surrogate pair. A Rust string
    // cannot hold the half that is left, so the vector holds what the port
    // answers there: U+FFFD (`toWellFormed`). See `excerpt_cut_anywhere`.
    const cutAnywhere = call<string>("excerptCutAnywhere", raw, length).toWellFormed();
    const labelled = call<string>("applyMentionLabels", cut, labels);
    const entry: Excerpt = { cut };
    if (cutAnywhere !== cut) entry.cutAnywhere = cutAnywhere;
    if (labelled !== cut) entry.labelled = labelled;
    if (length === excerptMod.NOTIFICATION_EXCERPT_LENGTH || !same(entry, excerpts[excerptMod.NOTIFICATION_EXCERPT_LENGTH])) {
      excerpts[length] = entry;
    }
  }
  const blocksToHtml = call<string>("blocksToHtml", rendered.bodyBlocks);
  const excerptFromHtml = call<string | null>("excerptFromHtml", rendered.bodyHtml);
  const plainTextFromHtml = call<string>("plainTextFromHtml", rendered.bodyHtml);
  const out = {
    bodyHtml: rendered.bodyHtml,
    // A STRING: the blocks' key order is part of "byte for byte".
    bodyBlocks: JSON.stringify(rendered.bodyBlocks),
    mentionRefs: call("extractMentionRefs", raw),
    ...(blocksToHtml !== rendered.bodyHtml ? { blocksToHtml } : {}),
    excerptFromHtml,
    ...(plainTextFromHtml !== excerptFromHtml ? { plainTextFromHtml } : {}),
    plainTextWithBreaks: call("plainTextWithBreaks", rendered.bodyHtml),
    bodyIsEmpty: call("bodyIsEmpty", raw),
    mentionIdsInText: call("mentionIdsInText", [raw]),
    excerpts,
  };
  // An output with half a surrogate pair in it cannot be a Rust string at
  // all (nor a Postgres text). Such a body is LEFT OUT of the vectors and
  // printed at the end of the run. In this corpus that is one body,
  // `"😀😀 hej med dig"` with `botAddressLength: 3`: a greeting length that
  // falls inside an emoji, which `matchAddressedBot` cannot produce. The
  // port rounds such a length up to the whole character (`bot_address`).
  if (!JSON.stringify(out).isWellFormed() || /\\ud[89a-f][0-9a-f]{2}/i.test(JSON.stringify(out))) {
    notWellFormed.push(raw);
    return;
  }
  lines.push(
    JSON.stringify({
      fn: "body",
      args: options === PRESETS["full"] ? [raw, { $preset: "full" }] : args,
      out,
    }),
  );
}

// --- 1. the original's own tests --------------------------------------------
for (const line of readFileSync(join(here, "corpus/original-tests.jsonl"), "utf8").split("\n")) {
  if (!line) continue;
  const { fn, args } = JSON.parse(line) as { fn: string; args: Json[] };
  if (fn === "renderBody" || fn === "renderMarkdown") body(args[0] as string, (args[1] ?? undefined) as Options | undefined);
  else record(fn, args);
}

// --- 2. the snapshot ----------------------------------------------------------
const snapshot = JSON.parse(readFileSync(snapshotPath, "utf8")) as {
  bodies: { source: string; raw: string; html: string | null }[];
  messages: { id: number; conversationId: number; raw: string; html: string | null; dekWrapped: string | null }[];
  users: { id: number; name: string | null; deleted: boolean }[];
};
// Messages are stored sealed. Open them the way the app does (and the way
// backend/test/dm-crypto-helpers.ts does): unwrap the conversation's key with
// the configured provider, which with no environment is the published dev key.
const { keyProvider } = await import(join(backend, "src/crypto/dm/kek.ts"));
const { openMessageText } = await import(join(backend, "src/modules/dms/sealed.ts"));
for (const m of snapshot.messages) {
  const key = m.dekWrapped ? (await keyProvider().unwrap([m.dekWrapped]))[0] ?? undefined : undefined;
  const opened = openMessageText(key, Number(m.id), Number(m.conversationId), {
    bodyRaw: m.raw,
    bodyHtml: m.html,
    bodyBlocks: null,
    actionText: null,
  }) as { bodyRaw: string | null; bodyHtml: string | null };
  if (opened.bodyRaw == null || opened.bodyRaw.startsWith("dm1.")) {
    throw new Error(`message ${m.id} did not open: is the snapshot sealed under another key?`);
  }
  snapshot.bodies.push({ source: "messages", raw: opened.bodyRaw, html: opened.bodyHtml });
}
const usersById = new Map(snapshot.users.map((u) => [u.id, u]));
let storedDiffers = 0;
for (const row of snapshot.bodies) {
  // `lookupUserIds` / `findUsersByIds`: live accounts only, so a mention of a
  // deleted account does not resolve and stays the literal `@[id]`.
  const mentions = (markdown.extractMentionUserIds(row.raw) as number[])
    .map((id) => usersById.get(id))
    .filter((u) => u && !u.deleted)
    .map((u) => ({ id: u!.id, name: u!.name }));
  body(row.raw, { mentions });
  const html = markdown.renderBody(row.raw, { mentions }).bodyHtml as string;
  if (row.html !== null && row.html !== html) storedDiffers++;
}

// --- 3. the adversarial set ---------------------------------------------------
for (const c of adversarial as { raw: string; options?: Options }[]) body(c.raw, c.options);

writeFileSync(join(outDir, "vectors.jsonl"), `${lines.join("\n")}\n`);

// --- the sanitizer, on raw HTML -------------------------------------------------
const allowedTags = SANITIZE["allowedTags"] as string[];
const allowedAttributes = SANITIZE["allowedAttributes"] as Record<string, string[]>;
const allowedClasses = SANITIZE["allowedClasses"] as Record<string, string[]>;
const allowedSchemes = SANITIZE["allowedSchemes"] as string[];
const allowedSchemesByTag = SANITIZE["allowedSchemesByTag"] as Record<string, string[]>;
const defaults = realSanitize.defaults as {
  allowedTags: string[];
  nonBooleanAttributes: string[];
  selfClosing: string[];
  allowedSchemes: string[];
  allowedSchemesAppliedToAttributes: string[];
};

const sanitizerLines: string[] = [];
const sanitized = new Set<string>();
function sanitize(kind: string, html: string, about: Record<string, string> = {}): void {
  if (sanitized.has(html)) return;
  sanitized.add(html);
  sanitizerLines.push(
    JSON.stringify({ kind, ...about, html, out: realSanitize(html, SANITIZE).trim() }),
  );
}

// The allowlist itself, so the Rust side can prove its own copy is this one.
sanitizerLines.push(
  JSON.stringify({
    kind: "allowlist",
    allowedTags,
    allowedAttributes,
    allowedClasses,
    allowedSchemes,
    allowedSchemesByTag,
    allowProtocolRelative: SANITIZE["allowProtocolRelative"],
    // The defaults this configuration leaves in force.
    selfClosing: defaults.selfClosing,
    allowedSchemesAppliedToAttributes: defaults.allowedSchemesAppliedToAttributes,
    nonBooleanAttributes: defaults.nonBooleanAttributes,
    allowedEmptyAttributes: (realSanitize.defaults as { allowedEmptyAttributes: string[] }).allowedEmptyAttributes,
  }),
);

// Every tag sanitize-html knows by name, plus the ones an attacker reaches for.
const tagUniverse = [
  ...new Set([
    ...defaults.allowedTags,
    ...defaults.selfClosing,
    "script", "style", "textarea", "option", "xmp", "noscript",
    "img", "audio", "video", "picture", "svg", "object", "map", "iframe", "embed",
    "animate", "set", "math", "form", "input", "button", "select", "optgroup", "label", "fieldset",
    "details", "summary", "dialog", "template", "slot", "frame", "frameset", "applet", "marquee",
    "html", "head", "body", "title", "font", "center", "big", "u", "ins", "del", "source", "track",
    "canvas", "portal", "plaintext", "listing", "noembed", "noframes", "param", "bgsound", "image",
    "foreignobject", "x-custom",
  ]),
];
for (const tag of tagUniverse) {
  const about = { tag, allowed: String(allowedTags.includes(tag)) };
  sanitize("tag", `<p>før <${tag}>inde</${tag}> efter</p>`, about);
  sanitize("tag", `<${tag} class="mention" href="https://example.com/">inde <strong>fed</strong></${tag}> efter`, about);
  sanitize("tag", `<P>A<${tag.toUpperCase()}>b`, about);
  sanitize("tag", `<ul><li>et<${tag}/>to</li></ul>`, about);
}

// Every attribute sanitize-html knows by name, on every allowed tag.
const attributeUniverse = [
  ...new Set([
    ...defaults.nonBooleanAttributes,
    ...defaults.allowedSchemesAppliedToAttributes,
    ...Object.values(allowedAttributes).flat(),
    "data-user-id", "data-mention-all", "data-x", "aria-label", "role", "checked", "disabled",
    "download", "autofocus", "onmouseenter", "xmlns", "is", "part", "itemscope",
  ]),
];
const urlAttributes = new Set(defaults.allowedSchemesAppliedToAttributes);
for (const tag of allowedTags) {
  const allowedHere = allowedAttributes[tag] ?? [];
  for (const attribute of attributeUniverse) {
    const about = {
      tag,
      attribute,
      allowed: String(allowedHere.includes(attribute) || (attribute === "class" && tag in allowedClasses)),
    };
    const value = urlAttributes.has(attribute)
      ? "https://example.com/a?b=1&c=2"
      : attribute === "class"
        ? "mention language-js theta-bot-address mention-all andet"
        : "15";
    sanitize("attribute", `<${tag} ${attribute}="${value}">x</${tag}>`, about);
    sanitize("attribute", `<${tag} ${attribute}="">x</${tag}>`, about);
  }
  sanitize("attribute", `<${tag} hidden>x</${tag}>`, { tag, attribute: "hidden", allowed: "false" });
}

// Every scheme, on every attribute a scheme is checked on that the allowlist keeps.
const schemeUniverse = [
  ...new Set([
    ...allowedSchemes,
    ...Object.values(allowedSchemesByTag).flat(),
    ...defaults.allowedSchemes,
    "javascript", "vbscript", "data", "file", "blob", "about", "ws", "wss", "sms", "geo", "irc",
    "upload", "cid", "chrome", "view-source", "x-custom",
  ]),
];
for (const [tag, attribute] of [["a", "href"], ["img", "src"]] as const) {
  const schemes = allowedSchemesByTag[tag] ?? allowedSchemes;
  for (const scheme of schemeUniverse) {
    const about = { tag, attribute, scheme, allowed: String(schemes.includes(scheme)) };
    const url = scheme === "mailto" ? "mailto:a@example.com" : `${scheme}://example.com/x`;
    for (const spelled of [
      url,
      url.toUpperCase(),
      ` ${url}`,
      url.replace(":", "\t:"),
      `${url.slice(0, 2)}\n${url.slice(2)}`,
      `${url.slice(0, 2)}<!-- x -->${url.slice(2)}`,
      `&#${url.charCodeAt(0)};${url.slice(1)}`,
      url.replace(":", "&colon;"),
    ]) {
      sanitize("scheme", `<${tag} ${attribute}="${spelled}">x</${tag}>`, about);
    }
  }
  for (const relative of ["/profil/42", "//example.com/x", "\\\\example.com\\x", "/\\example.com", "x.html", "#frag", "?q=1", "", "www.example.com", ":x", "1:2"]) {
    sanitize("scheme", `<${tag} ${attribute}="${relative}">x</${tag}>`, { tag, attribute, scheme: "", allowed: "relative" });
  }
}

// Shapes the parser has to read the way htmlparser2 does.
for (const html of [
  "", "ren tekst", "a &amp; b &lt; c &gt; d &quot; e &#39; f &copy; g &#x41; h &#65; i &nbsp;j &ukendt; k &amp l & m &lt",
  "<p>a</p>\n<p>b</p>\n", "<p>a<br>b<br/>c<br />d</p>", "<hr><hr/>", "<p>uafsluttet", "<p>a<p>b", "</p>", "</div>x", "<li>a<li>b",
  "<!-- kommentar --><p>a</p>", "<!DOCTYPE html><p>a</p>", "<![CDATA[x]]><p>a</p>", "<?php x ?><p>a</p>",
  "<a href='https://example.com/' title='a \"b\" c'>x</a>", "<a href=https://example.com/ title=t>x</a>",
  '<a href="https://example.com/" href="javascript:alert(1)">x</a>', '<a HREF="HTTPS://EXAMPLE.COM/">x</a>',
  '<a href="https://example.com/" rel="x" target="_self">x</a>', '<a href="/intern" rel="x" target="_top">x</a>',
  '<a href="mailto:a@example.com">x</a>', "<a>uden href</a>", '<a href="https://example.com/?a=1&amp;b=2&quot;">x</a>',
  '<img src="https://example.com/a.png" alt="">', '<img src="https://example.com/a.png" alt="a &amp; b" title="">',
  '<img src="/theta/media/9" class="theta-emoji" alt=":sol:" title=":sol:">', '<img src="mailto:a@example.com" alt="x">',
  '<span class="theta-bot-address">Kære</span>', '<span class="andet">x</span>', '<span class="mention mention-all" data-mention-all="true">@alle</span>',
  '<span class="mention andet mention-all">x</span>', '<span class="">x</span>', "<span>x</span>",
  '<ol start="15"><li value="3">a</li></ol>', '<ol type="a" start=""><li>a</li></ol>',
  '<pre><code class="language-js">let a = 1 &lt; 2;\n</code></pre>', "<pre>  a\n  b</pre>",
  "<script>alert(1)</script>efter", "<style>p{}</style>efter", "<textarea><b>x</b></textarea>efter", "<xmp><b>x</b></xmp>efter",
  "<noscript><p>x</p></noscript>efter", "<iframe src='https://example.com/'>fald<b>tilbage</b></iframe>efter",
  "<script>a<p>b</p></script><p>c</p>", "<div><script>x</script><b>y</b></div>", "<svg><a href='javascript:x'><text>t</text></a></svg>",
  "<math><mi>x</mi></math>", "<table><tr><td>a</td></tr></table>", "<b><i>forkert</b> rede</i>", "<strong>a<em>b</strong>c</em>d",
  "<p>a &lt;script&gt;alert(1)&lt;/script&gt; b</p>", "<p title=x onclick=alert(1)>a</p>", "<p/>selvlukket", "<x-y z>ukendt</x-y>",
  "< p>ikke et tag", "<>tom", "<1>tal", "a < b > c", "<p>a</p", "<p", "<p a", '<p a="', "<a href=\"x\"", "tekst<",
  "<h1>a</h1><h2>b</h2><h3>c</h3><h4>d</h4><h5>e</h5><h6>f</h6><h7>g</h7>", "<s>a</s><del>b</del><b>c</b><i>d</i><ins>e</ins><u>f</u>",
  "<blockquote>\n<p>citat</p>\n</blockquote>", "<ul>\n<li>a</li>\n<li>b\n<ul>\n<li>c</li>\n</ul>\n</li>\n</ul>",
  "😀 <p>𝒜 emoji 👩‍👩‍👧</p> &#x1F600; &#128512; &#xD800; &#0; &#x110000;", "<p> nbsp og tab\tog\r\nlinjeskift</p>",
]) {
  sanitize("shape", html);
}

writeFileSync(join(outDir, "sanitizer.jsonl"), `${sanitizerLines.join("\n")}\n`);

console.error(
  `vectors.jsonl: ${lines.length} calls (${snapshot.bodies.length} snapshot bodies, ` +
    `${(adversarial as unknown[]).length} adversarial); sanitizer.jsonl: ${sanitizerLines.length} cases`,
);
if (notWellFormed.length > 0) {
  console.error(`note: ${notWellFormed.length} bodies left out, their output holds half a surrogate pair:`);
  for (const raw of notWellFormed) console.error(`  ${JSON.stringify(raw).slice(0, 120)}`);
}
if (storedDiffers > 0) {
  // Not an error: a stored body rendered with a group's custom emoji or an
  // authorised `@[alle]` needs options the snapshot's rows do not carry.
  console.error(`note: ${storedDiffers} snapshot bodies render differently from their stored body_html`);
}
