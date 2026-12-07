//! Holds `theta_server::notification_catalogue` to what the ORIGINAL answers
//! (issue #21). Two files beside this one, computed by
//! `rust/scripts/notifications/make-vectors.sh`, are the proof:
//!
//! - `notification_catalogue/catalogue.json`: the original's registry;
//! - `notification_catalogue/vectors.jsonl`: one call per line, answered by
//!   the original in Danish, English and Greenlandic.
//!
//! Nothing regenerates them in CI. So that they cannot go stale unnoticed,
//! two tests read the original's SOURCE: one compares the hash of every file
//! the answers came from, one reads the type codes straight out of
//! `types.ts`.

// Test code: a broken fixture should stop the test where it is read.
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use theta_server::locale::Locale;
use theta_server::notification_catalogue::{
    Group, Notification, NotificationType, ReplyCounts, TypeList, UNKNOWN_WIRE_NAME, Unrenderable,
    excerpt, href, render, stored_group, wire_name_for,
};

const LOCALES: [(&str, Locale); 3] = [("da", Locale::Da), ("en", Locale::En), ("kl", Locale::Kl)];

/// The original's export name for each list.
const LISTS: [(&str, TypeList); 14] = [
    ("ABOUT_ME_TYPES", TypeList::AboutMe),
    ("BELL_TYPES", TypeList::Bell),
    ("EVENT_TYPES", TypeList::Event),
    ("GROUPABLE_BY_EVENT_TYPES", TypeList::GroupableByEvent),
    ("GROUPABLE_BY_GROUP_TYPES", TypeList::GroupableByGroup),
    ("GROUPABLE_BY_POST_TYPES", TypeList::GroupableByPost),
    ("GROUPABLE_BY_TYPE_TYPES", TypeList::GroupableByType),
    ("GROUPABLE_TYPES", TypeList::Groupable),
    ("GROUP_OVERRIDE_EXEMPT_TYPES", TypeList::GroupOverrideExempt),
    ("INSTANT_OPT_IN_TYPES", TypeList::InstantOptIn),
    ("NON_BELL_TYPES", TypeList::NonBell),
    ("POST_AUTHOR_IDENTITY_TYPES", TypeList::PostAuthorIdentity),
    ("PUSH_GROUPED_TYPES", TypeList::PushGrouped),
    ("RSVP_FOLLOWING_EVENT_TYPES", TypeList::RsvpFollowingEvent),
];

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/notification_catalogue")
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn catalogue() -> Value {
    let text = std::fs::read_to_string(fixtures().join("catalogue.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

const RERUN: &str = "rerun rust/scripts/notifications/make-vectors.sh and port what changed";

// --- the registry ------------------------------------------------------------

#[test]
fn every_type_is_classified_as_the_original_classifies_it() {
    let catalogue = catalogue();

    let lists: Vec<&str> = catalogue["sets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    let known: Vec<&str> = LISTS.iter().map(|(name, _)| *name).collect();
    assert_eq!(lists, known, "the original's lists of types; {RERUN}");

    let types = catalogue["types"].as_array().unwrap();
    let ids: Vec<i64> = types.iter().map(|t| t["id"].as_i64().unwrap()).collect();
    let ours: Vec<i64> = NotificationType::ALL
        .iter()
        .map(|t| i64::from(t.id()))
        .collect();
    assert_eq!(ours, ids, "the type codes, in the original's order");

    for original in types {
        let id = original["id"].as_i64().unwrap();
        let ours = NotificationType::from_id(id).unwrap();
        let name = original["name"].as_str().unwrap();
        assert_eq!(ours.name(), name, "{id}");
        assert_eq!(
            Some(ours.wire_name()),
            original["wireName"].as_str(),
            "{name}: wire name"
        );
        assert_eq!(
            wire_name_for(id),
            ours.wire_name(),
            "{name}: wire name by code"
        );
        assert_eq!(
            ours.legacy_name(),
            original["legacyName"].as_str(),
            "{name}: legacy name"
        );
        assert_eq!(
            ours.preference_group().map(|g| g.as_str()),
            original["preferenceGroup"].as_str(),
            "{name}: preference group"
        );
        assert_eq!(
            ours.group_override_field().map(|f| f.as_str()),
            original["groupOverrideField"].as_str(),
            "{name}: per-group override"
        );
        assert_eq!(
            ours.mute_category().map(|g| g.as_str()),
            original["muteCategory"].as_str(),
            "{name}: mute category"
        );
        assert_eq!(
            Some(ours.is_moderation()),
            original["moderation"].as_bool(),
            "{name}: moderation notice"
        );
        let on: BTreeSet<&str> = original["sets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|list| list.as_str().unwrap())
            .collect();
        for (list_name, list) in LISTS {
            assert_eq!(
                ours.is_in(list),
                on.contains(list_name),
                "{name} on {list_name}"
            );
        }
        // The renderer's `grouped`: on any of the four lists that collapse.
        assert_eq!(
            ours.collapses(),
            [
                "GROUPABLE_TYPES",
                "GROUPABLE_BY_EVENT_TYPES",
                "GROUPABLE_BY_TYPE_TYPES",
                "GROUPABLE_BY_GROUP_TYPES"
            ]
            .iter()
            .any(|list| on.contains(list)),
            "{name}: collapses"
        );
    }
}

#[test]
fn a_code_nobody_registered_has_no_type_and_the_unknown_wire_name() {
    assert_eq!(
        catalogue()["unknownWireName"].as_str(),
        Some(UNKNOWN_WIRE_NAME)
    );
    for id in [0, -1, 1000, 1038, 999_999] {
        assert_eq!(NotificationType::from_id(id), None, "{id}");
        assert_eq!(wire_name_for(id), UNKNOWN_WIRE_NAME, "{id}");
    }
}

/// The codes as `NOTIFICATION_TYPES` in the original's source declares them:
/// `  name: 1001,` between its opening line and its closing one.
fn declared_types() -> Vec<(String, i64)> {
    let path = repository().join("backend/src/modules/notifications/types.ts");
    let source = std::fs::read_to_string(path).unwrap();
    let body = source
        .split_once("export const NOTIFICATION_TYPES = {")
        .and_then(|(_, rest)| rest.split_once("} as const"))
        .map(|(body, _)| body)
        .expect("types.ts no longer declares NOTIFICATION_TYPES the way this test reads it");
    body.lines()
        .filter_map(|line| {
            let (name, id) = line.trim().strip_suffix(',')?.split_once(": ")?;
            let simple = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric());
            simple.then_some((name.to_owned(), id.parse().ok()?))
        })
        .collect()
}

/// Fails the day upstream adds, removes or renumbers a type, before anybody
/// reruns the script: this reads the original's source, not the fixture.
#[test]
fn the_registry_has_exactly_the_types_the_original_source_declares() {
    let declared = declared_types();
    let ours: Vec<(String, i64)> = NotificationType::ALL
        .iter()
        .map(|t| (t.name().to_owned(), i64::from(t.id())))
        .collect();
    assert_eq!(
        ours, declared,
        "backend/src/modules/notifications/types.ts declares other types than Rust has; {RERUN}"
    );
}

/// The fixtures answer for the original as it was when they were computed.
/// When any file they came from changes, they must be computed again.
#[test]
fn the_fixtures_were_computed_from_the_original_as_it_is_now() {
    let catalogue = catalogue();
    let sources = catalogue["sources"].as_object().unwrap();
    assert!(sources.len() >= 10, "the list of source files");
    let mut changed = Vec::new();
    for (path, recorded) in sources {
        let bytes = std::fs::read(repository().join(path)).unwrap();
        let now: String = Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if Some(now.as_str()) != recorded.as_str() {
            changed.push(path.as_str());
        }
    }
    assert!(
        changed.is_empty(),
        "changed since the fixtures were computed: {changed:?}; {RERUN}"
    );
}

// --- the renderer ------------------------------------------------------------

fn object(value: &Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

/// A `RenderInput` as the vectors spell it.
struct Input {
    id: i64,
    type_id: i64,
    root_post_id: Option<i64>,
    post_id: Option<i64>,
    data: Map<String, Value>,
    group: Option<Group>,
    actor_name: Option<String>,
    other_actor_count: i64,
    other_actor_names: Vec<String>,
    member_post_ids: Vec<i64>,
    reply_counts: Option<ReplyCounts>,
}

impl Input {
    fn parse(value: &Value) -> Self {
        let whole = |key: &str| match &value[key] {
            Value::Null => None,
            number => Some(
                number
                    .as_i64()
                    .unwrap_or_else(|| panic!("{key} is not a whole number: {number}")),
            ),
        };
        Self {
            id: whole("notificationId").unwrap_or(0),
            type_id: whole("notificationType").unwrap(),
            root_post_id: whole("rootPostId"),
            post_id: whole("postId"),
            data: object(&value["data"]),
            group: value["group"].as_object().map(|group| Group {
                id: group["id"].as_i64().unwrap(),
                name: group["name"].as_str().unwrap().to_owned(),
            }),
            actor_name: value["actorName"].as_str().map(str::to_owned),
            other_actor_count: whole("otherActorCount").unwrap_or(0),
            other_actor_names: value["otherActorNames"]
                .as_array()
                .map(|names| {
                    names
                        .iter()
                        .map(|name| name.as_str().unwrap().to_owned())
                        .collect()
                })
                .unwrap_or_default(),
            member_post_ids: value["memberPostIds"]
                .as_array()
                .map(|ids| ids.iter().map(|id| id.as_i64().unwrap()).collect())
                .unwrap_or_default(),
            reply_counts: value["replyCounts"].as_object().map(|counts| ReplyCounts {
                on_post: counts["onPost"].as_i64().unwrap(),
                on_comment: counts["onComment"].as_i64().unwrap(),
            }),
        }
    }

    fn notification(&self) -> Notification<'_> {
        Notification {
            id: self.id,
            type_id: self.type_id,
            root_post_id: self.root_post_id,
            post_id: self.post_id,
            data: &self.data,
            group: self.group.as_ref(),
            actor_name: self.actor_name.as_deref(),
            other_actor_count: self.other_actor_count,
            other_actor_names: &self.other_actor_names,
            member_post_ids: &self.member_post_ids,
            reply_counts: self.reply_counts,
        }
    }
}

/// One call, answered by Rust the way the vectors spell an answer.
fn answer(
    call: &str,
    args: &[Value],
    locale: Locale,
    now: DateTime<Utc>,
) -> Result<Value, Unrenderable> {
    Ok(match call {
        "render" => {
            let rendered = render(&Input::parse(&args[0]).notification(), locale, now)?;
            // `params` as pairs, so that the ORDER is compared; and as the
            // JSON object it serializes to, so that the bytes are.
            let pairs: Vec<Value> = rendered
                .params
                .iter()
                .map(|(name, value)| serde_json::json!([name, value]))
                .collect();
            let on_the_wire = serde_json::to_string(&rendered.params).unwrap();
            let expected: Vec<String> = rendered
                .params
                .iter()
                .map(|(name, value)| format!("{}:{value}", Value::from(name)))
                .collect();
            assert_eq!(on_the_wire, format!("{{{}}}", expected.join(",")));
            serde_json::json!({
                "key": rendered.key,
                "params": pairs,
                "text": rendered.text,
                "href": rendered.href,
            })
        }
        "excerpt" => Value::from(excerpt(
            args[0].as_i64().unwrap(),
            &object(&args[1]),
            locale,
        )?),
        "href" => Value::from(href(&Input::parse(&args[0]).notification())?),
        "storedGroup" => match stored_group(&object(&args[0]), args[1].as_i64())? {
            Some(group) => serde_json::json!({ "id": group.id, "name": group.name }),
            None => Value::Null,
        },
        other => panic!("vectors.jsonl has a call this test does not know: {other}"),
    })
}

/// Title, body, link and template of every vector, in every locale; and a
/// decline exactly where the corpus says Rust declines.
#[test]
fn every_vector_renders_as_the_original_rendered_it() {
    let text = std::fs::read_to_string(fixtures().join("vectors.jsonl")).unwrap();
    let mut compared: BTreeMap<String, usize> = BTreeMap::new();
    let mut types_rendered = BTreeSet::new();
    let mut declined = BTreeMap::new();
    let mut failures = Vec::new();

    for (number, line) in text.lines().enumerate() {
        let vector: Value = serde_json::from_str(line).unwrap();
        let call = vector["fn"].as_str().unwrap();
        let args = vector["args"].as_array().unwrap();
        let now: DateTime<Utc> = vector["now"].as_str().unwrap().parse().unwrap();
        let reason = vector["declined"].as_str();

        for (tag, locale) in LOCALES {
            let original = &vector["out"][tag];
            let ours = answer(call, args, locale, now);
            let agrees = match (&ours, reason) {
                (Err(_), Some(_)) => true,
                (Ok(ours), None) => ours == original,
                _ => false,
            };
            if !agrees {
                failures.push(format!(
                    "line {} ({call}, {tag}, declined: {reason:?})\n  args:     {}\n  original: {original}\n  rust:     {ours:?}",
                    number + 1,
                    vector["args"],
                ));
            }
        }

        *compared.entry(call.to_owned()).or_default() += 1;
        if let Some(reason) = reason {
            *declined.entry(reason.to_owned()).or_insert(0usize) += 1;
        } else if call == "render" {
            types_rendered.insert(args[0]["notificationType"].as_i64().unwrap());
        }
    }

    assert!(
        failures.is_empty(),
        "{} of the original's answers are not Rust's; the first:\n{}",
        failures.len(),
        failures
            .iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );

    // The corpus is what it claims to be: every call, every type, and the
    // four kinds of payload the module's header says it declines.
    for call in ["render", "excerpt", "href", "storedGroup"] {
        assert!(
            compared.get(call).copied().unwrap_or(0) > 0,
            "no {call} vectors"
        );
    }
    for kind in NotificationType::ALL {
        assert!(
            types_rendered.contains(&i64::from(kind.id())),
            "no rendered vector for {}",
            kind.name()
        );
    }
    assert_eq!(declined.len(), 5, "the reasons Rust declines: {declined:?}");
    println!(
        "vectors.jsonl: {compared:?}, in {} locales; declined: {declined:?}",
        LOCALES.len()
    );
}

/// PostgreSQL's `jsonb` keeps `2.0` as written and JavaScript reads it as
/// the number 2. The vectors cannot hold that spelling (the script writes
/// them with `JSON.stringify`), so it is pinned here: "regel 2", and `2` in
/// the template's parameters.
#[test]
fn a_whole_number_stored_with_a_decimal_point_reads_as_the_whole_number() {
    let data: Value = serde_json::from_str(
        r#"{"rule_position": 2.0, "rule_title": "Vær venlig", "event_id": 31.0}"#,
    )
    .unwrap();
    let data = object(&data);
    let notification = Notification {
        id: 900,
        type_id: i64::from(NotificationType::PostRejected.id()),
        root_post_id: Some(100),
        post_id: Some(100),
        data: &data,
        group: None,
        actor_name: None,
        other_actor_count: 0,
        other_actor_names: &[],
        member_post_ids: &[],
        reply_counts: None,
    };
    let rendered = render(&notification, Locale::Da, Utc::now()).unwrap();
    assert_eq!(
        rendered.text,
        "Dit opslag blev afvist med henvisning til regel 2 (Vær venlig)"
    );
    assert_eq!(
        serde_json::to_string(&rendered.params).unwrap(),
        r#"{"isComment":false,"rulePosition":2,"ruleTitle":"Vær venlig"}"#
    );
    assert_eq!(rendered.href, "/afgoerelser/900");
    let reply = Notification {
        type_id: i64::from(NotificationType::Reply.id()),
        post_id: Some(105),
        ..notification
    };
    assert_eq!(
        href(&reply).unwrap(),
        "/begivenheder/31/opslag/100#kommentar-105"
    );
}
