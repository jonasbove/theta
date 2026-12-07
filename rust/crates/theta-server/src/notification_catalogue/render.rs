//! One notification to one sentence, one excerpt, one link and one template.
//! Ported from `backend/src/modules/notifications/render.ts`; the label rules
//! are `localStoredName` (`backend/src/modules/users/display-name.ts`).
//!
//! The payload (`notifications.data`) is an unbounded JSON object the
//! producers write in snake_case, and rows written by older builds lack
//! fields newer ones have. Nothing here trusts it: a field is used only when
//! it has the type the original checks for, and every sentence has a
//! phrasing without it.

use chrono::{DateTime, Utc};
use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::{Map, Value};

use super::{NotificationType as T, TypeList, messages as m, when, wire_name_for};
use crate::locale::{Locale, Localized};
use crate::messages::shared::SharedMessage;

/// A group, as the renderer needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub id: i64,
    pub name: String,
}

/// A collapsed `reply` row, split by what each member answered: the reader's
/// post, or one of their comments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplyCounts {
    pub on_post: i64,
    pub on_comment: i64,
}

/// A stored notification, with what its reader resolved around it
/// (`RenderInput`).
#[derive(Clone, Copy, Debug)]
pub struct Notification<'a> {
    /// The row's own id: a moderation decision's page is addressed by it.
    pub id: i64,
    /// The stored code. One this build does not know still renders.
    pub type_id: i64,
    pub root_post_id: Option<i64>,
    pub post_id: Option<i64>,
    /// `notifications.data`.
    pub data: &'a Map<String, Value>,
    /// The group, live (the bell) or stored (push and mail, [`stored_group`]).
    /// `None` is "no group, or none this reader may be told about".
    pub group: Option<&'a Group>,
    /// The actor's current label. `None` on the push path and for an
    /// anonymised row, which fall back to the stored `data.display_name`.
    pub actor_name: Option<&'a str>,
    /// Distinct other actors in a collapsed row. 0 for an uncollapsed one.
    pub other_actor_count: i64,
    /// Up to two of their labels, for "Ada, Bo og 3 andre".
    pub other_actor_names: &'a [String],
    /// A collapsed row's members, newest first: the comments it stands for.
    /// Empty for a single row, and on the push path.
    pub member_post_ids: &'a [i64],
    pub reply_counts: Option<ReplyCounts>,
}

/// What a template takes, in the order the original sets them: that order is
/// the order of the keys on the wire. Serializes as a JSON object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Params(Vec<(&'static str, Value)>);

impl Params {
    /// The parameters, in wire order.
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, &Value)> {
        self.0.iter().map(|(name, value)| (*name, value))
    }

    /// `set`: a parameter the template does not take is absent, never `null`.
    fn set(&mut self, name: &'static str, value: impl Into<Value>) {
        self.0.push((name, value.into()));
    }

    fn set_some(&mut self, name: &'static str, value: Option<impl Into<Value>>) {
        if let Some(value) = value {
            self.set(name, value);
        }
    }
}

impl Serialize for Params {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, value) in &self.0 {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

/// A row's copy (`RenderedNotification`).
#[derive(Clone, Debug, PartialEq)]
pub struct Rendered {
    /// The template a client may render itself: the type's wire name, with
    /// `_grouped` for the collapsed phrasing.
    pub key: String,
    pub params: Params,
    /// The sentence, in the reader's language: the bell row, the push title
    /// and the mail's subject.
    pub text: String,
    /// Where tapping it goes. Relative.
    pub href: String,
}

/// A payload whose rendering follows from JavaScript, not from Theta. The
/// module's header lists the cases; the caller lets the original answer.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Declined {
    #[error("`{0}` is not an RFC 3339 instant from 1996 on")]
    Date(String),
    #[error("{0} is neither a whole number JavaScript holds exactly nor a plain decimal")]
    Number(String),
    #[error("the category `{0}` is the name of a property every JavaScript object inherits")]
    Category(String),
    #[error("an attachment count is not a number, a boolean or null")]
    AttachmentCount,
}

// --- reading the payload -----------------------------------------------------

/// `str`: a string, and not the empty one.
fn text<'a>(data: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    data.get(key)?.as_str().filter(|s| !s.is_empty())
}

/// `num`: a number.
fn number(data: &Map<String, Value>, key: &str) -> Option<f64> {
    data.get(key)?.as_f64()
}

/// `=== true`.
fn is_true(data: &Map<String, Value>, key: &str) -> bool {
    data.get(key) == Some(&Value::Bool(true))
}

/// `typeof … === "string"`: the empty string counts.
fn is_string(data: &Map<String, Value>, key: &str) -> bool {
    data.get(key).is_some_and(Value::is_string)
}

/// `!= null`: present, and not JSON `null`.
fn is_present(data: &Map<String, Value>, key: &str) -> bool {
    data.get(key).is_some_and(|v| !v.is_null())
}

// --- JavaScript's numbers and spaces -----------------------------------------

/// 2^53: up to here every whole number is a double of its own, so JavaScript
/// and Rust print the same digits. (`Number.MAX_SAFE_INTEGER` is one less;
/// 2^53 itself still prints exactly, and it is what JavaScript makes of
/// 2^53 + 1.)
const LARGEST_EXACT_WHOLE: f64 = 9_007_199_254_740_992.0;

/// A whole number JavaScript holds exactly.
fn whole(n: f64) -> Option<i64> {
    (n.fract() == 0.0 && n.abs() <= LARGEST_EXACT_WHOLE).then_some(n as i64)
}

/// A payload number, as a template literal prints it and as JSON carries it.
struct Printed {
    text: String,
    json: Value,
}

/// `${n}` and `JSON.stringify(n)`, for the numbers both sides print alike:
/// whole ones, and decimals in the range where neither side switches to an
/// exponent.
fn printed(n: f64) -> Result<Printed, Declined> {
    if let Some(i) = whole(n) {
        return Ok(Printed {
            text: i.to_string(),
            json: Value::from(i),
        });
    }
    let plain = (1e-5..1e16).contains(&n.abs());
    match serde_json::Number::from_f64(n) {
        Some(json) if plain => Ok(Printed {
            text: n.to_string(),
            json: Value::Number(json),
        }),
        _ => Err(Declined::Number(n.to_string())),
    }
}

/// A whole number of any size below 1e21 as JavaScript prints it: the
/// shortest digits that read back as the same double, then zeros.
fn printed_whole(n: f64) -> Option<String> {
    if !(n.fract() == 0.0 && (0.0..1e21).contains(&n)) {
        return None;
    }
    // `{:e}` gives those digits as `d.ddd…e<exponent>`.
    let scientific = format!("{n:e}");
    let (mantissa, exponent) = scientific.split_once('e')?;
    let exponent: usize = exponent.parse().ok()?;
    let mut digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    while digits.len() <= exponent {
        digits.push('0');
    }
    Some(digits)
}

/// JavaScript's `\s`, which is also what `trim` strips: unlike Rust's
/// `char::is_whitespace` it has U+FEFF and lacks U+0085.
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

// --- names -------------------------------------------------------------------

/// `localStoredName`: the two labels the server wrote itself ("Anonym",
/// `Bruger {id}`) are put in the reader's language; a person's own name is
/// left alone.
fn local_stored_name(label: &str, locale: Locale) -> Result<String, Declined> {
    if label == SharedMessage::Anonymous.render(Locale::Da) {
        return Ok(SharedMessage::Anonymous.render(locale));
    }
    // Recognised as the original does it: by writing the Danish label again
    // from the first number in it. "Bruger 007" is somebody's name.
    let digits: String = label
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    let Ok(number) = digits.parse::<f64>() else {
        return Ok(label.to_owned());
    };
    match whole(number) {
        Some(id) if label == SharedMessage::UnnamedUser { id }.render(Locale::Da) => {
            Ok(SharedMessage::UnnamedUser { id }.render(locale))
        }
        // An id past 2^53 that JavaScript prints back as the label's digits.
        None if printed_whole(number).is_some_and(|id| {
            // The Danish label around an id, taken from the shared sentence.
            let zero = SharedMessage::UnnamedUser { id: 0 }.render(Locale::Da);
            zero.strip_suffix('0')
                .is_some_and(|lead| label == format!("{lead}{id}"))
        }) =>
        {
            Err(Declined::Number(digits))
        }
        _ => Ok(label.to_owned()),
    }
}

/// The first word of a display name: "Ada Nielsen" is "Ada".
fn first_name(name: &str) -> &str {
    let first = name
        .trim_matches(is_js_space)
        .split(is_js_space)
        .next()
        .unwrap_or_default();
    if first.is_empty() { name } else { first }
}

/// `formatActorNames`: "Ada Nielsen", "Ada og Bo", "Ada, Bo og 3 andre". One
/// actor keeps their whole name; a list is first names only.
fn actor_names(primary: &str, others: &[String], total_actors: i64, locale: Locale) -> String {
    let or_somebody = |name: &str| {
        if name.is_empty() {
            m::somebody(locale).to_owned()
        } else {
            name.to_owned()
        }
    };
    let shown: Vec<&str> = std::iter::once(primary)
        .chain(others.iter().take(2).map(String::as_str))
        .collect();
    if shown.len() == 1 && total_actors <= 1 {
        return or_somebody(primary.trim_matches(is_js_space));
    }
    let named: Vec<&str> = shown.into_iter().map(first_name).collect();
    let remaining = total_actors - named.len() as i64;
    if remaining > 0 {
        return m::and_others(locale, &named.join(", "), remaining);
    }
    match named.split_last() {
        Some((last, rest)) if !rest.is_empty() => m::and(locale, &rest.join(", "), last),
        _ => or_somebody(named.first().copied().unwrap_or_default()),
    }
}

// --- the sentence ------------------------------------------------------------

/// The names `{}["…"]` finds on any JavaScript object. The original looks a
/// category up in an object literal, so these come back as functions.
const OBJECT_PROTOTYPE_KEYS: [&str; 12] = [
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
    "__proto__",
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
];

/// `renderNotification`: the whole row's copy, in one pass, in `locale`.
///
/// Pure. `now` is the clock the original asks for itself: a suspension's end
/// and the day a cancelled series stops are printed with their year only when
/// it is not this one.
pub fn render(
    n: &Notification<'_>,
    locale: Locale,
    now: DateTime<Utc>,
) -> Result<Rendered, Declined> {
    let data = n.data;
    let kind = T::from_id(n.type_id);

    let actor_name = local_stored_name(
        n.actor_name
            .or_else(|| text(data, "display_name"))
            .unwrap_or(m::somebody(locale)),
        locale,
    )?;
    let actor_name = actor_name.as_str();
    // A group name may be the empty string (a stored snapshot without one).
    let group_name = n.group.map(|g| g.name.as_str());
    let topic_title = text(data, "topic_title");
    let event_title = text(data, "event_title");
    let title = event_title.unwrap_or_default();
    let reaction = text(data, "reaction");
    let review_note = text(data, "review_note");
    let is_reply_to_comment = is_true(data, "is_reply_to_comment");

    // A row collapses only for the types on a collapsing list, so a
    // `_grouped` template key can only appear for those.
    let grouped = n.other_actor_count > 0 && kind.is_some_and(T::collapses);
    let actors = if grouped {
        let others: Vec<String> = n
            .other_actor_names
            .iter()
            .map(|name| local_stored_name(name, locale))
            .collect::<Result<_, _>>()?;
        actor_names(actor_name, &others, n.other_actor_count + 1, locale)
    } else {
        actor_name.to_owned()
    };
    let actors = actors.as_str();

    // Is the thing this is about a comment? The same test the link uses.
    let is_comment =
        matches!((n.post_id, n.root_post_id), (Some(post), Some(root)) if post != root);

    let mut params = Params::default();

    let text = match kind {
        Some(T::Reaction) => {
            params.set("actorName", actors);
            params.set_some("reaction", reaction);
            params.set("isComment", is_comment);
            params.set("otherActorCount", n.other_actor_count);
            // The emoji is dropped from a collapsed row: ten people reacting
            // are ten different emoji.
            m::reaction(locale, actors, is_comment, reaction.filter(|_| !grouped))
        }

        Some(T::MembershipApproved) => {
            params.set_some("groupName", group_name);
            m::membership_approved(locale, group_name)
        }

        // The end is stored as an instant and formatted here, in the reader's
        // language.
        Some(T::MembershipSuspended) => {
            let until_iso = text(data, "until");
            let until = until_iso
                .map(|iso| when::parse_instant(iso).map(|at| when::suspension_end(at, now, locale)))
                .transpose()?;
            let reason = text(data, "reason");
            params.set_some("groupName", group_name);
            params.set_some("until", until_iso);
            params.set_some("reason", reason);
            m::membership_suspended(locale, group_name, until.as_deref(), reason)
        }

        Some(T::MembershipSuspensionEnded) => {
            let rejoin = is_true(data, "rejoin");
            params.set_some("groupName", group_name);
            params.set("rejoin", rejoin);
            if rejoin {
                m::membership_suspension_ended_rejoin(locale, group_name)
            } else {
                m::membership_suspension_ended(locale, group_name)
            }
        }

        Some(T::GroupReportResolved) => {
            params.set_some("groupName", group_name);
            m::group_report_resolved(locale, group_name)
        }

        // Theta's staff on content reported as illegal. The group's name is
        // the one the report stored when the reader cannot be told the live
        // one. `is_comment` is stored, not derived: the author's row of a
        // removed root has no root post to compare with.
        Some(kind @ (T::ContentRemovedByTheta | T::GroupContentRemovedByTheta)) => {
            let removal = text(data, "removal").unwrap_or("hidden");
            let stored_category = text(data, "category");
            let category = stored_category.unwrap_or("other");
            if OBJECT_PROTOTYPE_KEYS.contains(&category) {
                return Err(Declined::Category(category.to_owned()));
            }
            let category = m::illegal_category(locale, category);
            let named = group_name.or_else(|| text(data, "group"));
            let stored_is_comment = is_true(data, "is_comment");
            params.set_some("groupName", named);
            params.set("removal", removal);
            params.set_some("category", stored_category);
            params.set("isComment", stored_is_comment);
            params.set_some("reviewNote", review_note);
            params.set("byTheta", true);
            if kind == T::ContentRemovedByTheta {
                m::content_removed_by_theta(
                    locale,
                    stored_is_comment,
                    removal,
                    named,
                    category,
                    review_note,
                )
            } else {
                let author = local_stored_name(
                    text(data, "author_name").unwrap_or(m::somebody(locale)),
                    locale,
                )?;
                params.set("authorName", author.as_str());
                m::group_content_removed_by_theta(
                    locale,
                    &author,
                    stored_is_comment,
                    removal,
                    named,
                    category,
                    review_note,
                )
            }
        }

        Some(T::ContentReportResolved) => {
            let named = group_name.or_else(|| text(data, "group"));
            let stored_is_comment = is_true(data, "is_comment");
            let removed = data.get("outcome").and_then(Value::as_str) == Some("removed");
            params.set_some("groupName", named);
            params.set("isComment", stored_is_comment);
            params.set("outcome", if removed { "removed" } else { "dismissed" });
            if removed {
                m::content_report_removed(locale, stored_is_comment, named)
            } else {
                m::content_report_dismissed(locale, stored_is_comment, named)
            }
        }

        Some(T::MembershipRequest) => {
            params.set("actorName", actor_name);
            params.set_some("groupName", group_name);
            m::membership_request(locale, actor_name, group_name)
        }

        Some(T::GroupMention) => {
            params.set("actorName", actors);
            params.set_some("topicTitle", topic_title);
            params.set("otherActorCount", n.other_actor_count);
            m::group_mention(locale, actors, topic_title)
        }

        Some(T::Reply) => {
            params.set("actorName", actors);
            params.set("isReplyToComment", is_reply_to_comment);
            params.set("otherActorCount", n.other_actor_count);
            match n.reply_counts {
                Some(counts) if counts.on_post + counts.on_comment > 1 => {
                    params.set("commentsOnPost", counts.on_post);
                    params.set("repliesToComments", counts.on_comment);
                    m::reply_summary(locale, actors, counts.on_post, counts.on_comment)
                }
                _ if is_reply_to_comment => m::reply_to_comment(locale, actors),
                _ => m::comment_on_post(locale, actors),
            }
        }

        Some(T::CoComment) => {
            params.set("actorName", actors);
            params.set("otherActorCount", n.other_actor_count);
            m::co_comment(locale, actors)
        }

        // The two group-wide types name the group, not the reader's relation
        // to the post. `shared`: a card a member put in the group chat by
        // hand; the actor is then the sharer.
        Some(T::PostCreated) => {
            params.set("actorName", actor_name);
            params.set_some("groupName", group_name);
            if is_true(data, "shared") {
                m::post_shared(locale, actor_name, group_name)
            } else {
                m::post_created(locale, actor_name, group_name)
            }
        }

        Some(T::GroupComment) => {
            params.set("actorName", actors);
            params.set_some("groupName", group_name);
            params.set("otherActorCount", n.other_actor_count);
            m::group_comment(locale, actors, group_name)
        }

        Some(T::InviteAccepted) => {
            params.set("actorName", actor_name);
            params.set_some("groupName", group_name);
            m::invite_accepted(locale, actor_name)
        }

        // Named by the parent (the row's group) and, alone, the sub-group.
        Some(T::JoinedViaSubGroup) => {
            let sub_group_name = text(data, "sub_group_name");
            params.set("actorName", actors);
            params.set_some("groupName", group_name);
            params.set_some("subGroupName", sub_group_name);
            params.set("otherActorCount", n.other_actor_count);
            if grouped {
                m::joined_via_sub_group_grouped(locale, actors, group_name)
            } else {
                m::joined_via_sub_group(locale, actor_name, group_name, sub_group_name)
            }
        }

        Some(T::InviteeJoined) => {
            params.set("actorName", actors);
            params.set("otherActorCount", n.other_actor_count);
            if grouped {
                m::invitee_joined_grouped(locale, actors)
            } else {
                m::invitee_joined(locale, actor_name)
            }
        }

        Some(T::InviteReceived) => {
            params.set("actorName", actor_name);
            params.set_some("groupName", group_name);
            m::invite_received(locale, actor_name, group_name)
        }

        // Reported, not held. "Anmeldt" is reserved for a person: the
        // wordlist gets a sentence of its own.
        Some(T::ContentFlagged) => {
            let automatic = is_true(data, "automatic");
            params.set_some("groupName", group_name);
            params.set("automatic", automatic);
            if automatic {
                m::content_flagged_automatic(locale, group_name)
            } else {
                m::content_flagged(locale, group_name)
            }
        }

        // Held, not reported; and a held comment is not an "opslag".
        Some(T::PendingApproval) => {
            params.set_some("groupName", group_name);
            params.set("isComment", is_comment);
            if is_comment {
                m::pending_comment(locale, group_name)
            } else {
                m::pending_post(locale, group_name)
            }
        }

        Some(T::DmReport) => {
            let reported = text(data, "reported_display_name")
                .map(|name| local_stored_name(name, locale))
                .transpose()?;
            params.set_some("groupName", group_name);
            params.set_some("reportedName", reported);
            m::dm_report(locale, group_name)
        }

        Some(T::PostRejected) => {
            // The cited group rule, as snapshotted at verdict time.
            let rule_position = number(data, "rule_position").map(printed).transpose()?;
            let rule_title = text(data, "rule_title");
            // Which removal it was. Absent means old: such a row keeps the
            // sentence it was written with.
            let removal = text(data, "removal");
            params.set_some("reviewNote", review_note);
            params.set("isComment", is_comment);
            params.set_some(
                "rulePosition",
                rule_position.as_ref().map(|position| position.json.clone()),
            );
            params.set_some("ruleTitle", rule_title);
            params.set_some("removal", removal);
            let rule = match (&rule_position, rule_title) {
                (Some(position), Some(title)) => Some((position.text.as_str(), title)),
                _ => None,
            };
            m::post_rejected(locale, is_comment, removal, rule, review_note)
        }

        // Which of the member's own things is stuck: the same discriminator
        // the link uses, read more loosely (see `href`).
        Some(T::MediaFailed) => {
            let sentence = if is_present(data, "conversation_id") {
                m::media_failed_message(locale)
            } else {
                m::media_failed_post(locale)
            };
            sentence.to_owned()
        }

        // The sentence is the app's, verbatim, under the app's name.
        Some(T::AppNotification) => {
            let app_name = text(data, "app_name").unwrap_or(actor_name);
            let app_text = text(data, "text").unwrap_or_default();
            params.set("appName", app_name);
            params.set("text", app_text);
            m::app_notification(app_name, app_text)
        }

        Some(T::DirectMessage) => {
            let is_group = is_true(data, "is_group");
            let added = is_true(data, "added");
            let membership = data
                .get("membership")
                .and_then(Value::as_str)
                .filter(|m| matches!(*m, "left" | "rejoined"));
            params.set("actorName", actor_name);
            params.set("isGroupConversation", is_group);
            params.set("wasAdded", added);
            params.set_some("reaction", reaction);
            params.set_some("membership", membership);
            if let Some(reaction) = reaction {
                m::dm_reaction(locale, actor_name, reaction)
            } else if membership == Some("left") {
                m::dm_left(locale, actor_name, is_group)
            } else if membership == Some("rejoined") {
                m::dm_rejoined(locale, actor_name, is_group)
            } else if is_string(data, "call_started") {
                m::call_started(locale, actor_name)
            } else if is_string(data, "missed_call") {
                let video = data.get("missed_call").and_then(Value::as_str) == Some("video");
                m::call_missed_from(locale, actor_name, video)
            } else if added {
                m::dm_added(locale, actor_name)
            } else if is_group {
                m::dm_group(locale, actor_name)
            } else {
                m::dm_direct(locale, actor_name)
            }
        }

        Some(T::EventCreated) => {
            params.set("actorName", actor_name);
            params.set_some("eventTitle", event_title);
            // A series is announced once, by its first date.
            match (text(data, "series_repeat"), text(data, "starts_at")) {
                (Some(repeat), Some(starts_at)) => {
                    let start = when::series_start(when::parse_instant(starts_at)?, locale);
                    let when =
                        m::series_when(locale, repeat, start.weekday, start.nth, &start.time);
                    m::event_series_created(locale, actor_name, title, &when)
                }
                _ => m::event_created(locale, actor_name, title),
            }
        }
        Some(T::EventMention) => {
            params.set("actorName", actor_name);
            params.set_some("eventTitle", event_title);
            m::event_mention(locale, actor_name, title)
        }
        Some(T::EventPost) => {
            params.set("actorName", actor_name);
            params.set_some("eventTitle", event_title);
            m::event_post(locale, actor_name, title)
        }
        Some(T::EventReminder) => {
            params.set_some("eventTitle", event_title);
            m::event_reminder(locale, title)
        }
        Some(T::EventUpdated) => {
            params.set_some("eventTitle", event_title);
            m::event_updated(locale, title)
        }
        Some(T::EventCancelled) => {
            // "Alle kommende" on a series: from which date.
            let from = text(data, "cancelled_from");
            params.set_some("eventTitle", event_title);
            params.set_some("cancelledFrom", from);
            match from {
                Some(from) => {
                    let day = when::series_day(when::parse_instant(from)?, now, locale);
                    m::event_cancelled_from(locale, title, &day)
                }
                None => m::event_cancelled(locale, title),
            }
        }
        Some(T::EventRsvp) => {
            params.set("actorName", actors);
            params.set_some("eventTitle", event_title);
            params.set("otherActorCount", n.other_actor_count);
            m::event_rsvp(locale, actors, title)
        }
        Some(T::EventFull) => {
            params.set_some("eventTitle", event_title);
            m::event_full(locale, title)
        }
        Some(T::EventEditorAdded) => {
            params.set("actorName", actor_name);
            params.set_some("eventTitle", event_title);
            m::event_editor_added(locale, actor_name, title)
        }
        // Invite-only events. A request names the requester; the answer names
        // nobody, and a decline carries the organisers' optional message.
        Some(T::EventAttendanceRequested) => {
            params.set("actorName", actors);
            params.set_some("eventTitle", event_title);
            params.set("otherActorCount", n.other_actor_count);
            m::event_attendance_requested(locale, actors, title)
        }
        Some(T::EventAttendanceApproved) => {
            params.set_some("eventTitle", event_title);
            m::event_attendance_approved(locale, title)
        }
        Some(T::EventAttendanceDeclined) => {
            params.set_some("eventTitle", event_title);
            params.set_some("message", text(data, "message"));
            m::event_attendance_declined(locale, title)
        }

        // A code this build does not know: a row written by a newer deploy.
        // It renders as a real, if bland, sentence, never as an empty row.
        None => m::fallback(locale).to_owned(),
    };

    let wire = wire_name_for(n.type_id);
    Ok(Rendered {
        key: if grouped {
            format!("{wire}_grouped")
        } else {
            wire.to_owned()
        },
        params,
        text,
        href: href(n)?,
    })
}

// --- the excerpt -------------------------------------------------------------

/// `Number(value) || 0` for an attachment count.
fn attachment_count(value: Option<&Value>) -> Result<f64, Declined> {
    match value {
        None | Some(Value::Null) | Some(Value::Bool(false)) => Ok(0.0),
        Some(Value::Bool(true)) => Ok(1.0),
        Some(Value::Number(n)) => Ok(n.as_f64().unwrap_or(0.0)),
        Some(_) => Err(Declined::AttachmentCount),
    }
}

/// `notificationExcerpt`: the bell's excerpt, and the push and mail body.
///
/// A spam report's is a sentence ("X har anmeldt Y") and a declined
/// attendance request's is the organisers' note, labelled as theirs; both are
/// rendered in the reader's language. Every other type's is what a member
/// wrote, as stored; a post with only attachments says what it shared.
pub fn excerpt(
    type_id: i64,
    data: &Map<String, Value>,
    locale: Locale,
) -> Result<Option<String>, Declined> {
    let kind = T::from_id(type_id);
    if kind == Some(T::EventAttendanceDeclined)
        && let Some(message) = text(data, "message")
    {
        return Ok(Some(m::event_attendance_declined_excerpt(locale, message)));
    }
    if kind == Some(T::DmReport)
        && let (Some(reporter), Some(reported)) = (
            text(data, "display_name"),
            text(data, "reported_display_name"),
        )
    {
        return Ok(Some(m::dm_report_excerpt(
            locale,
            &local_stored_name(reporter, locale)?,
            &local_stored_name(reported, locale)?,
        )));
    }
    if let Some(stored) = text(data, "excerpt") {
        return Ok(Some(stored.to_owned()));
    }
    // A JSON list is an object to JavaScript too, with none of the kinds.
    let attachments = match data.get("attachments") {
        Some(Value::Object(attachments)) => attachments,
        _ => return Ok(None),
    };
    let mut counts = [0.0; 4];
    for (count, kind) in counts.iter_mut().zip(["image", "video", "audio", "file"]) {
        *count = attachment_count(attachments.get(kind))?;
    }
    if !counts.iter().any(|count| *count > 0.0) {
        return Ok(None);
    }
    let mut shared = [None, None, None, None];
    for (slot, count) in shared.iter_mut().zip(counts) {
        if count != 0.0 {
            *slot = Some(m::Count {
                is_one: count == 1.0,
                printed: printed(count)?.text,
            });
        }
    }
    Ok(Some(m::shared_attachments(locale, &shared)))
}

// --- the link ----------------------------------------------------------------

/// `postPage`: a root post's own page. A post in an event's discussion lives
/// under the event, not under a group.
fn post_page(root_post_id: i64, event_id: Option<&str>, group: Option<&str>) -> String {
    match (event_id, group) {
        (Some(event), _) => format!("/begivenheder/{event}/opslag/{root_post_id}"),
        (None, Some(group)) => format!("{group}/opslag/{root_post_id}"),
        (None, None) => format!("/opslag/{root_post_id}"),
    }
}

/// `notificationHref`: where tapping it goes. Relative.
///
/// The order of the arms is the contract: a direct message is matched before
/// the root-post fallbacks, or it would link to `/opslag/<conversation id>`.
pub fn href(n: &Notification<'_>) -> Result<String, Declined> {
    let data = n.data;
    let kind = T::from_id(n.type_id);
    // A stored snapshot from before `/grupper/{id}` can lack the id.
    let group = n
        .group
        .filter(|g| g.id > 0)
        .map(|g| format!("/grupper/{}", g.id));
    let group = group.as_deref();
    let id_in = |key: &str| number(data, key).map(|id| printed(id).map(|id| id.text));

    // The app's own link: the one arm whose address is not Theta's to build.
    if kind == Some(T::AppNotification)
        && let Some(app_href) = text(data, "href")
    {
        return Ok(app_href.to_owned());
    }
    if kind == Some(T::DirectMessage) {
        let conversation = match id_in("conversation_id") {
            Some(id) => Some(id?),
            None => n.root_post_id.map(|id| id.to_string()),
        };
        if let Some(conversation) = conversation {
            return Ok(format!("/beskeder/{conversation}"));
        }
    }
    // The event a post lives in, when it lives in one.
    let event_id = id_in("event_id").transpose()?;
    let event_id = event_id.as_deref();
    if kind.is_some_and(|k| k.is_in(TypeList::Event))
        && let Some(event) = event_id
    {
        // A request is for the editor to decide: open its own tab.
        return Ok(if kind == Some(T::EventAttendanceRequested) {
            format!("/begivenheder/{event}?fane=anmodninger")
        } else {
            format!("/begivenheder/{event}")
        });
    }
    // The token address, not the group page: it is the one address that
    // works for a secret group, which is the flow an invitation exists for.
    if kind == Some(T::InviteReceived) {
        if let Some(token) = text(data, "invite_token") {
            return Ok(format!("/invitationer/{token}"));
        }
        if let Some(group) = group {
            return Ok(group.to_owned());
        }
    }
    // The newcomer, by id; the list once there is more than one.
    if kind == Some(T::InviteeJoined) {
        if n.other_actor_count > 0 {
            return Ok("/inviter".to_owned());
        }
        if let Some(user) = id_in("user_id") {
            return Ok(format!("/profil/{}", user?));
        }
    }
    // A failed video in a message opens the thread; in a post, the post.
    if kind == Some(T::MediaFailed)
        && let Some(conversation) = id_in("conversation_id")
    {
        return Ok(format!("/beskeder/{}", conversation?));
    }
    // The queue the notice is about, not the admin overview.
    match (kind, group) {
        (Some(T::ContentFlagged | T::PendingApproval), Some(group)) => {
            return Ok(format!("{group}/admin/moderering"));
        }
        (Some(T::DmReport), Some(group)) => return Ok(format!("{group}/admin/spam")),
        // Its own decision page, addressed by the row's id: the post may be gone.
        (Some(T::PostRejected | T::ContentRemovedByTheta), _) => {
            return Ok(format!("/afgoerelser/{}", n.id));
        }
        (Some(T::JoinedViaSubGroup), Some(group)) => {
            return Ok(format!("{group}/admin/medlemmer"));
        }
        (Some(T::MembershipRequest), Some(group)) => {
            return Ok(format!("{group}/admin/anmodninger"));
        }
        _ => {}
    }

    // A comment: its thread, opened at the comment. A collapsed row names
    // every comment it stands for (`#kommentar-9,7,4`), the newest first.
    let anchors = matches!(
        kind,
        Some(T::Reply | T::CoComment | T::GroupComment | T::GroupMention | T::Reaction)
    );
    if let (true, Some(root), Some(post)) = (anchors, n.root_post_id, n.post_id)
        && post != root
    {
        let mut ids: Vec<i64> = Vec::new();
        for id in std::iter::once(post).chain(n.member_post_ids.iter().copied()) {
            if id != root && !ids.contains(&id) {
                ids.push(id);
            }
        }
        let ids: Vec<String> = ids.iter().map(i64::to_string).collect();
        return Ok(format!(
            "{}#kommentar-{}",
            post_page(root, event_id, group),
            ids.join(",")
        ));
    }

    Ok(match (n.root_post_id, group) {
        (Some(root), _) => post_page(root, event_id, group),
        (None, Some(group)) => group.to_owned(),
        (None, None) => "/notifikationer".to_owned(),
    })
}

/// `storedGroup`: the group the push and mail paths have, which is whatever
/// was stored in `data` when the notification was written. It can be stale;
/// the bell resolves the group live and does not call this.
pub fn stored_group(
    data: &Map<String, Value>,
    group_id: Option<i64>,
) -> Result<Option<Group>, Declined> {
    let id = match group_id {
        Some(id) => Some(id),
        None => number(data, "group_id")
            .map(|id| whole(id).ok_or_else(|| Declined::Number(id.to_string())))
            .transpose()?,
    };
    let name = text(data, "group");
    if id.is_none() && name.is_none() {
        return Ok(None);
    }
    Ok(Some(Group {
        id: id.unwrap_or(0),
        name: name.unwrap_or_default().to_owned(),
    }))
}
