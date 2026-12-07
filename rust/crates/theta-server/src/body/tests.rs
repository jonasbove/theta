//! The renderer against the original, over the committed corpus
//! (`tests/body/vectors.jsonl` and `sanitizer.jsonl`, computed by the
//! original through `rust/scripts/body/make-vectors.sh`).
//!
//! Every expected value in these tests was produced by the TypeScript
//! implementation; none is derived here.

use super::*;
use serde_json::Value;
use std::collections::HashMap;

fn lines(file: &str) -> Vec<Value> {
    // BODY_VECTORS_DIR points the tests at a wider, uncommitted corpus (see
    // rust/scripts/body/corpus/adversarial.mjs).
    let dir = std::env::var("BODY_VECTORS_DIR")
        .unwrap_or_else(|_| format!("{}/tests/body", env!("CARGO_MANIFEST_DIR")));
    let path = format!("{dir}/{file}");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{path}: {e}: {l}")))
        .collect()
}

/// A recorded call's options, owned.
#[derive(Default, Clone)]
struct Options {
    mentions: Vec<ResolvedMention>,
    custom_emoji: Option<HashMap<String, String>>,
    bot_address_length: Option<usize>,
    mentions_everyone: bool,
}

impl Options {
    fn from(value: &Value, presets: &HashMap<String, Options>) -> Self {
        if let Some(name) = value.get("$preset").and_then(Value::as_str) {
            return presets[name].clone();
        }
        Self {
            mentions: value["mentions"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|m| ResolvedMention {
                    id: m["id"].as_i64().expect("mention id"),
                    name: m["name"].as_str().map(str::to_string),
                })
                .collect(),
            custom_emoji: value.get("customEmoji").map(|m| {
                m["$map"]
                    .as_array()
                    .expect("customEmoji is a $map")
                    .iter()
                    .map(|kv| (str_of(&kv[0]), str_of(&kv[1])))
                    .collect()
            }),
            bot_address_length: value["botAddressLength"].as_u64().map(|n| n as usize),
            mentions_everyone: value["mentionsEveryone"].as_bool().unwrap_or(false),
        }
    }

    fn render(&self, raw: &str) -> Result<RenderedBody, Declined> {
        render_body(
            raw,
            &RenderOptions {
                mentions: &self.mentions,
                custom_emoji: self.custom_emoji.as_ref(),
                bot_address_length: self.bot_address_length,
                mentions_everyone: self.mentions_everyone,
            },
        )
    }

    /// id -> `displayName`, as the vector script builds the labels.
    fn labels(&self) -> HashMap<i64, String> {
        self.mentions
            .iter()
            .map(|m| (m.id, display_name(m.id, m.name.as_deref())))
            .collect()
    }
}

fn str_of(v: &Value) -> String {
    v.as_str()
        .unwrap_or_else(|| panic!("expected a string, got {v}"))
        .to_string()
}

fn labels_of(v: &Value) -> HashMap<i64, String> {
    v["$map"]
        .as_array()
        .expect("labels are a $map")
        .iter()
        .map(|kv| (kv[0].as_i64().expect("label id"), str_of(&kv[1])))
        .collect()
}

/// Collects disagreements instead of stopping at the first, so one run says
/// how far off the port is and where.
#[derive(Default)]
struct Report {
    checked: usize,
    failures: Vec<String>,
    by_field: HashMap<&'static str, usize>,
}

impl Report {
    fn check(&mut self, field: &'static str, input: &Value, got: &Value, want: &Value) {
        self.checked += 1;
        if got != want {
            *self.by_field.entry(field).or_default() += 1;
            if self.failures.len() < 40 {
                self.failures.push(format!(
                    "{field}\n  input: {input}\n  want:  {want}\n  got:   {got}"
                ));
            }
        }
    }

    fn finish(self, what: &str) {
        assert!(
            self.failures.is_empty(),
            "{what}: {} of {} checks differ from the original {:?}\n\n{}",
            self.by_field.values().sum::<usize>(),
            self.checked,
            self.by_field,
            self.failures.join("\n\n")
        );
        assert!(self.checked > 0, "{what}: nothing was checked");
    }
}

fn scan_json(raw: &str) -> Value {
    let found = core::scan(raw);
    serde_json::json!({
        "usernames": found.usernames,
        "userIds": found.user_ids,
        "mentionsEveryone": found.mentions_everyone,
    })
}

fn blocks_json(blocks: &[Block]) -> Value {
    // As a STRING: the key order is part of what is stored.
    Value::String(serde_json::to_string(blocks).expect("blocks serialise"))
}

/// Every recorded call: the original's own tests, every raw body in the
/// replay snapshot, and the adversarial set. HTML, blocks, the mention scan,
/// the excerpts and the plain texts are byte-identical to the original's.
#[test]
fn the_corpus_renders_byte_for_byte() {
    let mut presets: HashMap<String, Options> = HashMap::new();
    let mut report = Report::default();
    let mut bodies = 0;
    let mut declined: Vec<(Declined, String)> = Vec::new();
    for line in lines("vectors.jsonl") {
        let (args, want) = (&line["args"], &line["out"]);
        match line["fn"].as_str().expect("fn") {
            "preset" => {
                presets.insert(
                    str_of(&line["name"]),
                    Options::from(&line["options"], &presets),
                );
            }
            "body" => {
                bodies += 1;
                let raw = str_of(&args[0]);
                let options = Options::from(&args[1], &presets);
                let body = match options.render(&raw) {
                    Ok(body) => body,
                    Err(why) => {
                        declined.push((why, raw));
                        continue;
                    }
                };
                let html = Value::String(body.body_html.clone());
                report.check("bodyHtml", args, &html, &want["bodyHtml"]);
                report.check(
                    "bodyBlocks",
                    args,
                    &blocks_json(&body.body_blocks),
                    &want["bodyBlocks"],
                );
                report.check("mentionRefs", args, &scan_json(&raw), &want["mentionRefs"]);

                // From here on the inputs are the ORIGINAL's outputs, so one
                // wrong render does not cascade into every derived check.
                let want_html = str_of(&want["bodyHtml"]);
                // (The blocks are taken from our own render when it agrees,
                // which it must: serde_json will not PARSE blocks nested as
                // deep as the corpus goes, though it writes them.)
                let want_blocks: Vec<Block> =
                    if blocks_json(&body.body_blocks) == want["bodyBlocks"] {
                        body.body_blocks.clone()
                    } else {
                        serde_json::from_str(want["bodyBlocks"].as_str().expect("blocks string"))
                            .unwrap_or_default()
                    };
                let or =
                    |field: &str, fallback: &Value| want.get(field).unwrap_or(fallback).clone();
                report.check(
                    "blocksToHtml",
                    args,
                    &blocks_to_html(&want_blocks).into(),
                    &or("blocksToHtml", &want["bodyHtml"]),
                );
                let excerpt_html =
                    serde_json::to_value(excerpt_from_html(&want_html)).expect("json");
                report.check(
                    "excerptFromHtml",
                    args,
                    &excerpt_html,
                    &want["excerptFromHtml"],
                );
                report.check(
                    "plainTextFromHtml",
                    args,
                    &plain_text_from_html(&want_html).into(),
                    &or("plainTextFromHtml", &want["excerptFromHtml"]),
                );
                report.check(
                    "plainTextWithBreaks",
                    args,
                    &plain_text_with_breaks(&want_html).into(),
                    &want["plainTextWithBreaks"],
                );
                report.check(
                    "bodyIsEmpty",
                    args,
                    &is_empty(&raw).into(),
                    &want["bodyIsEmpty"],
                );
                report.check(
                    "mentionIdsInText",
                    args,
                    &serde_json::json!(mention_ids_in_text([raw.as_str()])),
                    &want["mentionIdsInText"],
                );
                let labels = options.labels();
                for length in [NOTIFICATION_EXCERPT_LENGTH, 20, 300] {
                    let entry = want["excerpts"]
                        .get(length.to_string())
                        .unwrap_or(&want["excerpts"][NOTIFICATION_EXCERPT_LENGTH.to_string()]);
                    let cut = &entry["cut"];
                    report.check("excerpt", args, &excerpt(&raw, length).into(), cut);
                    report.check(
                        "excerptCutAnywhere",
                        args,
                        &excerpt_cut_anywhere(&raw, length).into(),
                        entry.get("cutAnywhere").unwrap_or(cut),
                    );
                    report.check(
                        "applyMentionLabels",
                        args,
                        &apply_mention_labels(&str_of(cut), &labels).into(),
                        entry.get("labelled").unwrap_or(cut),
                    );
                }
            }
            "blocksToHtml" => {
                let blocks: Vec<Block> = serde_json::from_value(args[0].clone())
                    .unwrap_or_else(|e| panic!("blocks do not parse: {e}: {}", args[0]));
                report.check("blocksToHtml", args, &blocks_to_html(&blocks).into(), want);
            }
            "extractMentionRefs" => {
                report.check("mentionRefs", args, &scan_json(&str_of(&args[0])), want);
            }
            "extractMentions" => {
                let got = scan_json(&str_of(&args[0]))["usernames"].clone();
                report.check("extractMentions", args, &got, want);
            }
            "extractMentionUserIds" => {
                let got =
                    serde_json::json!(mention_refs(&str_of(&args[0])).expect("scans").user_ids);
                report.check("extractMentionUserIds", args, &got, want);
            }
            "htmlMentionsEveryone" => {
                let got = args[0].as_str().is_some_and(html_mentions_everyone);
                report.check("htmlMentionsEveryone", args, &got.into(), want);
            }
            "mentionShown" => {
                let got = inline::mention_shown(&str_of(&args[0]), args[1].as_str());
                report.check("mentionShown", args, &got.into(), want);
            }
            "excerpt" => {
                let got = excerpt(
                    &str_of(&args[0]),
                    args[1].as_u64().expect("length") as usize,
                );
                report.check("excerpt", args, &got.into(), want);
            }
            "excerptCutAnywhere" => {
                let got = excerpt_cut_anywhere(
                    &str_of(&args[0]),
                    args[1].as_u64().expect("length") as usize,
                );
                report.check("excerptCutAnywhere", args, &got.into(), want);
            }
            "excerptFromHtml" => {
                let got = serde_json::to_value(excerpt_from_html(&str_of(&args[0]))).expect("json");
                report.check("excerptFromHtml", args, &got, want);
            }
            "plainTextFromHtml" => {
                report.check(
                    "plainTextFromHtml",
                    args,
                    &plain_text_from_html(&str_of(&args[0])).into(),
                    want,
                );
            }
            "plainTextWithBreaks" => {
                report.check(
                    "plainTextWithBreaks",
                    args,
                    &plain_text_with_breaks(&str_of(&args[0])).into(),
                    want,
                );
            }
            "mentionIdsInText" => {
                let texts: Vec<&str> = args[0]
                    .as_array()
                    .expect("texts")
                    .iter()
                    .filter_map(Value::as_str)
                    .collect();
                report.check(
                    "mentionIdsInText",
                    args,
                    &serde_json::json!(mention_ids_in_text(texts)),
                    want,
                );
            }
            "applyMentionLabels" => {
                let got = apply_mention_labels(&str_of(&args[0]), &labels_of(&args[1]));
                report.check("applyMentionLabels", args, &got.into(), want);
            }
            other => panic!("vectors.jsonl has a call this test does not know: {other}"),
        }
    }
    assert!(bodies > 1000, "the corpus shrank to {bodies} bodies");
    // The corpus holds bodies past the port's own nesting limit on purpose:
    // the original renders them, the port declines, and a route would let
    // the original answer. Those and no others.
    let stars = "*".repeat(300);
    for (why, raw) in &declined {
        assert!(
            *why == Declined::TooDeep && raw.contains(&stars),
            "declined ({why}) a body that is not one of the deep-emphasis ones: {raw:?}"
        );
    }
    assert_eq!(
        declined.len(),
        2,
        "the 201-deep emphasis body, bare and with options"
    );
    report.finish("vectors.jsonl");
}

fn string_list(v: &Value) -> Vec<String> {
    v.as_array().expect("a list").iter().map(str_of).collect()
}

fn table(v: &Value) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<_> = v
        .as_object()
        .expect("a map")
        .iter()
        .map(|(k, list)| (k.clone(), string_list(list)))
        .collect();
    out.sort();
    out
}

fn own_table(t: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<_> = t
        .iter()
        .map(|(k, list)| {
            (
                (*k).to_string(),
                list.iter().map(|s| (*s).to_string()).collect(),
            )
        })
        .collect();
    out.sort();
    out
}

/// The allowlist in `sanitize.rs` is the one the original hands
/// sanitize-html (captured from its first call), and the defaults it relies
/// on are sanitize-html's.
#[test]
fn the_allowlist_is_the_originals() {
    let all = lines("sanitizer.jsonl");
    let allowlist = all
        .iter()
        .find(|l| l["kind"] == "allowlist")
        .expect("an allowlist line");
    assert_eq!(
        string_list(&allowlist["allowedTags"]),
        sanitize::ALLOWED_TAGS
    );
    assert_eq!(
        table(&allowlist["allowedAttributes"]),
        own_table(sanitize::ALLOWED_ATTRIBUTES)
    );
    assert_eq!(
        table(&allowlist["allowedClasses"]),
        own_table(sanitize::ALLOWED_CLASSES)
    );
    assert_eq!(
        string_list(&allowlist["allowedSchemes"]),
        sanitize::ALLOWED_SCHEMES
    );
    assert_eq!(
        table(&allowlist["allowedSchemesByTag"]),
        own_table(sanitize::ALLOWED_SCHEMES_BY_TAG)
    );
    assert_eq!(allowlist["allowProtocolRelative"], false);
    assert_eq!(
        string_list(&allowlist["selfClosing"]),
        sanitize::SELF_CLOSING
    );
    assert_eq!(
        string_list(&allowlist["allowedSchemesAppliedToAttributes"]),
        sanitize::SCHEME_CHECKED_ATTRIBUTES
    );
    assert_eq!(
        string_list(&allowlist["nonBooleanAttributes"]),
        sanitize::NON_BOOLEAN_ATTRIBUTES
    );
    assert_eq!(
        string_list(&allowlist["allowedEmptyAttributes"]),
        sanitize::ALLOWED_EMPTY_ATTRIBUTES
    );
}

/// Raw HTML through the sanitizer alone: one case per tag, per attribute on
/// every allowed tag, and per URL scheme, generated from the original's
/// allowlist and answered by the original's sanitizer. Byte-identical, and
/// nothing the allowlist does not name comes out.
#[test]
fn the_sanitizer_strips_what_the_original_strips() {
    let mut report = Report::default();
    let (mut tags, mut attributes, mut schemes) = (0, 0, 0);
    for line in lines("sanitizer.jsonl") {
        let kind = line["kind"].as_str().expect("kind");
        if kind == "allowlist" {
            continue;
        }
        let html = str_of(&line["html"]);
        let got = js::trim(&sanitize::sanitize(&html)).to_string();
        let field = match kind {
            "tag" => "tag",
            "attribute" => "attribute",
            "scheme" => "scheme",
            "shape" => "shape",
            other => panic!("sanitizer.jsonl has a kind this test does not know: {other}"),
        };
        report.check(field, &line["html"], &got.clone().into(), &line["out"]);

        // And independently of the original's answer: what is not allowed
        // is not there.
        let allowed = line["allowed"].as_str().unwrap_or("");
        match kind {
            "tag" if allowed == "false" => {
                tags += 1;
                let tag = line["tag"].as_str().expect("tag");
                let lower = got.to_lowercase();
                assert!(
                    ![">", " ", "/"]
                        .iter()
                        .any(|end| lower.contains(&format!("<{tag}{end}"))),
                    "the stripped tag <{tag}> survives in {got:?} (from {html:?})"
                );
            }
            "attribute" if allowed == "false" => {
                attributes += 1;
                let attribute = line["attribute"].as_str().expect("attribute");
                assert!(
                    !got.contains(&format!(" {attribute}")),
                    "the stripped attribute {attribute} survives in {got:?} (from {html:?})"
                );
            }
            "scheme" if allowed == "false" => {
                schemes += 1;
                let attribute = line["attribute"].as_str().expect("attribute");
                assert!(
                    !got.contains(&format!(" {attribute}=")),
                    "a refused scheme keeps its {attribute} in {got:?} (from {html:?})"
                );
            }
            _ => {}
        }
    }
    assert!(
        tags > 50 && attributes > 1000 && schemes > 100,
        "{tags} tags, {attributes} attributes, {schemes} schemes"
    );
    report.finish("sanitizer.jsonl");
}

fn mention(id: i64, name: Option<&str>) -> ResolvedMention {
    ResolvedMention {
        id,
        name: name.map(str::to_string),
    }
}

fn render(raw: &str, options: &RenderOptions<'_>) -> RenderedBody {
    render_body(raw, options).unwrap_or_else(|e| panic!("declined ({e}): {raw:?}"))
}

fn html(raw: &str, mentions: &[ResolvedMention]) -> String {
    render(
        raw,
        &RenderOptions {
            mentions,
            ..RenderOptions::default()
        },
    )
    .body_html
}

// The tests below say in words what the corpus proves in bulk: each
// behaviour named here is also a line in `vectors.jsonl`, where the
// original is the one answering.

#[test]
fn a_mention_of_a_deleted_account_stays_literal() {
    // The lookup returns live accounts only, so the caller has nothing to
    // pass for a deleted one.
    assert_eq!(html("hej @[42]", &[]), "<p>hej @[42]</p>");
    assert_eq!(mention_refs("hej @[42]").expect("scans").user_ids, [42]);
}

#[test]
fn a_mention_glued_to_a_word_is_not_one_but_punctuation_does_not_glue() {
    let anna = [mention(42, Some("Anna Nielsen"))];
    assert_eq!(html("Hej@[42]", &anna), "<p>Hej@[42]</p>");
    assert_eq!(
        html("(@[42])", &anna),
        "<p>(<a href=\"/profil/42\" class=\"mention\" data-user-id=\"42\">@Anna Nielsen</a>)</p>"
    );
    // The guard is ASCII, as the original's `\w` is: a Danish letter does not glue.
    assert_eq!(
        html("på@[42]", &anna),
        "<p>på<a href=\"/profil/42\" class=\"mention\" data-user-id=\"42\">@Anna Nielsen</a></p>"
    );
}

#[test]
fn the_excerpt_never_cuts_inside_a_mention_or_a_surrogate_pair() {
    // 99 characters, then a mention the cut would land inside: dropped whole.
    let raw = format!("{} @[42] hale", "x".repeat(99));
    assert_eq!(excerpt(&raw, 100), format!("{}…", "x".repeat(99)));
    assert_eq!(
        excerpt_cut_anywhere(&raw, 100),
        format!("{}…", "x".repeat(99))
    );
    // A mention that starts the text is kept whole, a few characters over.
    let raw = format!("@[9007199254740991] {}", "x".repeat(200));
    assert!(excerpt(&raw, 20).starts_with("@[9007199254740991]"));
    // An emoji straddling the limit goes whole, not in half.
    let raw = format!("{}😀hale", "x".repeat(99));
    assert_eq!(excerpt(&raw, 101), format!("{}…", "x".repeat(99)));
}

#[test]
fn an_empty_body_is_empty_by_javascripts_whitespace() {
    assert!(is_empty(""));
    assert!(is_empty(" \n\t\u{a0}\u{feff}\u{2028}"));
    // U+0085 is whitespace to Rust and not to JavaScript; U+200B to neither.
    assert!(!is_empty("\u{85}"));
    assert!(!is_empty("\u{200b}"));
    assert_eq!(
        crate::problem::Problem::BodyEmpty.body(crate::locale::Locale::Da, "req_x"),
        r#"{"error":{"code":"bodyEmpty","message":"Indholdet er tomt.","fields":null,"retryAfter":null},"meta":{"requestId":"req_x"}}"#
    );
}

#[test]
fn the_everyone_marker_is_only_the_renderers() {
    let everyone = RenderOptions {
        mentions_everyone: true,
        ..RenderOptions::default()
    };
    assert!(html_mentions_everyone(
        &render("@[alle] møde", &everyone).body_html
    ));
    assert!(!html_mentions_everyone(
        &render("@[alle] møde", &RenderOptions::default()).body_html
    ));
    // Typed into a body, the attribute arrives escaped.
    assert!(!html_mentions_everyone(
        &render("<span data-mention-all=\"true\">x</span>", &everyone).body_html
    ));
}

/// Nesting far past anything the corpus holds, on a thread with a small
/// stack (a tokio worker has 2 MiB). The original bounds block, link and
/// image nesting with `maxNesting`, and so does this; emphasis it does not
/// bound, and at this depth it overflows its own stack (a 500). This
/// declines instead, so the caller lets the original answer.
#[test]
fn deep_nesting_is_rendered_or_declined_never_a_stack_overflow() {
    let n = 20_000;
    let rendered = [
        format!("{}a{}", "![".repeat(n), "](b)".repeat(n)),
        format!("{}a{}", "[".repeat(n), "](b)".repeat(n)),
        format!("{}a{}", "<ins>".repeat(n), "</ins>".repeat(n)),
        format!("{}a", "> ".repeat(n)),
        format!("{}a", "- ".repeat(n)),
        format!("{}a", "[![".repeat(n)),
        "`".repeat(n) + "a",
        "\"".repeat(n),
        // Right at the limit: 200 levels of <strong> render (and the corpus
        // holds this body, so they render as the original's do).
        format!("{}a{}", "*".repeat(400), "*".repeat(400)),
        format!("{}a{}", "_*".repeat(n), "*_".repeat(n)),
        format!("![a](https://a.dk/a.png)\\\n{}b", "\\\n".repeat(n)),
    ];
    let declined = [
        format!("{}a{}", "*".repeat(n), "*".repeat(n)),
        format!("x {}a{}", "~~".repeat(n), "~~".repeat(n)),
    ];
    let worker = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || {
            for raw in &rendered {
                let body = render(raw, &RenderOptions::default());
                mention_refs(raw).expect("scans");
                let _ = blocks_to_html(&body.body_blocks);
                let _ = serde_json::to_string(&body.body_blocks).expect("blocks serialise");
            }
            for raw in &declined {
                assert_eq!(
                    render_body(raw, &RenderOptions::default()),
                    Err(Declined::TooDeep)
                );
                // The scan builds nothing nested, so it has nothing to decline.
                mention_refs(raw).expect("scans");
            }
        })
        .expect("thread");
    worker
        .join()
        .expect("the renderer panicked or overflowed its stack");
}

/// The plain-text helpers read a text once, however it is built.
#[test]
fn the_text_helpers_do_not_go_quadratic() {
    let n = 400_000;
    let started = std::time::Instant::now();
    for raw in [
        "[".repeat(n),
        "![".repeat(n),
        "[a]".repeat(n),
        "<".repeat(n),
        "<img ".repeat(n),
        "@[".repeat(n),
    ] {
        let _ = excerpt(&raw, 100);
        let _ = excerpt_from_html(&raw);
        let _ = plain_text_with_breaks(&raw);
        let _ = mention_ids_in_text([raw.as_str()]);
    }
    assert!(
        // Linear, this is milliseconds; quadratic, it is many minutes.
        started.elapsed().as_secs() < 120,
        "took {:?}",
        started.elapsed()
    );
}

/// No oracle here, only the promise that arbitrary text never panics: byte
/// offsets into multi-byte text are where a port of UTF-16 code slips. A
/// fixed-seed generator, heavy on syntax and on characters of every UTF-8
/// width, through every public function.
#[test]
fn arbitrary_text_never_panics() {
    const ALPHABET: &[&str] = &[
        "a",
        "b",
        " ",
        " ",
        "\n",
        "\n",
        "\t",
        "\\",
        "*",
        "_",
        "~",
        "`",
        "[",
        "]",
        "(",
        ")",
        "<",
        ">",
        "!",
        "#",
        "-",
        "+",
        "=",
        ".",
        ":",
        ";",
        ",",
        "'",
        "\"",
        "&",
        "@",
        "|",
        "/",
        "{",
        "}",
        "%",
        "?",
        "0",
        "1",
        "æ",
        "ø",
        "é",
        "ẞ",
        "—",
        "\u{a0}",
        "\u{2028}",
        "\u{feff}",
        "\u{ff5c}",
        "😀",
        "𝒜",
        "👩‍👧",
        "\u{301}",
        "@[42]",
        "@[42|æ😀]",
        "@[alle]",
        ":sol:",
        "<ins>",
        "</ins>",
        "://",
        "http",
        "https://æ.dk/😀",
        "www.",
        ".dk",
        "xn--",
        "%C3",
        "%F0%9F",
        "&amp;",
        "&#x1F600;",
        "&#55357;",
        "](",
        "![",
        "]: ",
        "```",
        "    ",
        "[æ]: <😀> 'ø'",
        "mailto:",
        "//[",
        "]:80",
    ];
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    };
    let emoji: HashMap<String, String> = [("sol".to_string(), "/theta/media/9".to_string())].into();
    let mentions = [mention(42, Some("Æ 😀 Ø"))];
    for case in 0..20_000 {
        let raw: String = (0..1 + next(40))
            .map(|_| ALPHABET[next(ALPHABET.len())])
            .collect();
        let options = RenderOptions {
            mentions: &mentions,
            custom_emoji: Some(&emoji),
            bot_address_length: (case % 3 == 0).then(|| next(12)),
            mentions_everyone: case % 2 == 0,
        };
        if let Ok(body) = render_body(&raw, &options) {
            let _ = blocks_to_html(&body.body_blocks);
            let _ = excerpt_from_html(&body.body_html);
            let _ = plain_text_with_breaks(&body.body_html);
        }
        let _ = mention_refs(&raw);
        let _ = plain_text_with_breaks(&raw);
        let _ = plain_text_from_html(&raw);
        for length in [0, 1, 7, 100] {
            let cut = excerpt(&raw, length);
            let _ = excerpt_cut_anywhere(&raw, length);
            let _ = apply_mention_labels(&cut, &HashMap::from([(42, "Æ 😀".to_string())]));
        }
        let _ = mention_ids_in_text([raw.as_str()]);
        let _ = is_empty(&raw);
    }
}
