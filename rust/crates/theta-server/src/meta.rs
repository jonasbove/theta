//! `GET /api/v1/meta`: every constant a client would otherwise hard-code.
//! Ported from `backend/src/routes/v1/meta.ts` (`platformMeta`).
//!
//! No database and nothing per viewer. What a deployment sets comes from
//! `platform::Settings`; what the code fixes is written out below, named
//! after the original's constant where it has one. Both are held to
//! the original by `tests/account_vectors.rs`, which has it compute
//! `platformMeta()` under several environments: a constant upstream changes
//! fails there.

use crate::platform::{Settings, VerificationPolicy};
use crate::problem::ok;
use crate::request::Caller;
use crate::{AppState, Error};
use axum::response::Response;
use chrono::{DateTime, Utc};
use serde::Serialize;

/// `PlatformMeta`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformMeta<'a> {
    version: &'static str,
    build: &'a str,
    release: Release<'a>,
    push_public_key: Option<&'a str>,
    uploads: Uploads<'a>,
    reserved_emoji_shortcodes: &'static [&'static str],
    policy: Policy,
    verification: VerificationPolicy<'a>,
    latest_app: LatestApp<'a>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Release<'a> {
    version: &'a str,
    commit: Option<&'a str>,
    built_at: Option<&'a str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Uploads<'a> {
    max_image_size_kb: u64,
    max_video_size_kb: u64,
    max_attachment_size_kb: u64,
    max_image_megapixels: &'a serde_json::Number,
    authorized_extensions: &'a [String],
    video_extensions: &'static [&'static str],
    video_host: &'static str,
    video_tus: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Policy {
    dm_requires_shared_group: bool,
    max_group_depth: u32,
    /// Null on purpose: nothing caps this today.
    max_attachments_per_post: Option<u32>,
    popular_sort_formula: &'static str,
    search_rank_formula: &'static str,
    group_rank: GroupRank,
}

#[derive(Debug, Serialize)]
struct GroupRank {
    formula: &'static str,
    weights: GroupRankWeights,
}

/// `GROUP_RANK` in `backend/src/modules/groups/rank.ts`. A whole number is
/// an integer here because JSON writes it without a fraction.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GroupRankWeights {
    size_weight: u32,
    active_people_weight: f64,
    joins_weight: u32,
    window_days: u32,
    dormant_days: u32,
    dormant_multiplier: f64,
    subgroup_multiplier: f64,
    near_postnummer: u32,
    near_kommune: f64,
    near_region: f64,
    people_you_know_weight: f64,
    known_group_max_members: u32,
}

#[derive(Debug, Serialize)]
struct LatestApp<'a> {
    ios: Option<&'a str>,
    android: Option<&'a str>,
}

/// `VIDEO_EXTENSIONS` in `backend/src/lib/mime.ts`, sorted.
const VIDEO_EXTENSIONS: &[&str] = &["m4v", "mov", "mp4", "webm"];

/// `MAX_GROUP_DEPTH` in `backend/src/modules/groups/tree.ts`.
const MAX_GROUP_DEPTH: u32 = 3;

const POPULAR_SORT_FORMULA: &str = "(replyCount * 3 + reactionCount) / (ageDays + 2)^1.5, pinned first in a group's listing (not on the home feed)";

/// `SEARCH_RANK_FORMULA` in `backend/src/data/discovery.ts`.
const SEARCH_RANK_FORMULA: &str = "prefix match on a name or title 1.0, substring match 0.6, full-text body match 0.3 + 0.2 * ts_rank; a person's name the same, a later word of it 0.7, plus 0.1 * w / (1 + w) where w is the sum of 1 / member count over the groups shared with them; ties break by result type (person, post, group, event), then newest post, then id. A comment asked for with types=comments ranks and sorts as a post. A term of one or two characters matches posts by the start of a word at a flat 0.3, newest first, and lists names that only contain it once fewer than a page start with it";

/// `GROUP_RANK_FORMULA` in `backend/src/modules/groups/rank.ts`.
const GROUP_RANK_FORMULA: &str = "global = sizeWeight × log2(1 + members) + activePeopleWeight × log2(1 + activePeople) + joinsWeight × log2(1 + joins), counted over the last windowDays days (activePeople: distinct people who posted or commented; joins: new active memberships), × dormantMultiplier when nobody has posted in dormantDays days; recomputed hourly. Hidden and deleted posts, comments in a thread whose first post is hidden or deleted, and a parent group's broadcast into its subgroups do not count as activity. score = global × subgroupMultiplier for a subgroup unless you are a member of its parent, + nearPostnummer / nearKommune / nearRegion for the smallest area the group shares with your profile area, + peopleYouKnowWeight × log2(1 + knownMembers) for a public group, where knownMembers are its members who share a group of fewer than knownGroupMaxMembers members with you. Order: your own groups come after all others; within each part, with a search, a name that starts with the term comes first, then a name with a word that starts with it or that contains it, then a match in the description or place only; the score orders within each.";

const GROUP_RANK: GroupRankWeights = GroupRankWeights {
    size_weight: 1,
    active_people_weight: 1.5,
    joins_weight: 1,
    window_days: 30,
    dormant_days: 90,
    dormant_multiplier: 0.5,
    subgroup_multiplier: 0.5,
    near_postnummer: 2,
    near_kommune: 1.5,
    near_region: 0.5,
    people_you_know_weight: 1.5,
    known_group_max_members: 50,
};

/// `RESERVED_SHORTCODES` in `backend/src/modules/reactions/emoji.ts`,
/// sorted: the names a standard emoji already answers to.
#[rustfmt::skip]
const RESERVED_EMOJI_SHORTCODES: &[&str] = &[
    "+1", "-1", "100", "1234", "airplane", "alien", "angry", "apple", "arrow_down",
    "arrow_left", "arrow_right", "arrow_up", "art", "ballot_box_with_check", "banana",
    "baseball", "basketball", "bear", "beer", "bell", "bike", "bird", "blue_circle",
    "blue_square", "blush", "book", "bookmark", "bug", "bulb", "burger", "bus",
    "butterfly", "calendar", "camera", "candle", "car", "cat", "check", "cherry_blossom",
    "chicken", "church", "clap", "clock", "cloud", "coffee", "cold_sweat", "computer",
    "confetti_ball", "confused", "cow", "cross", "crown", "cry", "disappointed", "divide",
    "dog", "dolphin", "ear", "egg", "equals", "exclamation", "eye", "eyes", "fearful",
    "fire", "fish", "flag", "flashlight", "flushed", "football", "fox",
    "frame_with_picture", "fries", "frog", "gear", "gem", "ghost", "gift", "glitter",
    "grapes", "green_circle", "green_square", "grin", "grinning", "hammer", "hamster",
    "hankey", "headphones", "hear_no_evil", "heart", "heart_eyes", "hearts",
    "heavy_check_mark", "hibiscus", "hospital", "hotdog", "house", "hugging", "joy", "key",
    "keyboard", "kissing_closed_eyes", "kissing_heart", "koala", "lamp", "laugh", "lemon",
    "lion", "lock", "love", "mask", "medal", "memo", "microphone", "minus",
    "money_mouth_face", "monkey", "moon", "mouse", "mouse_computer", "mouth", "multiply",
    "muscle", "music_note", "musical_note", "nerd_face", "no_entry", "nose", "notes",
    "nut_and_bolt", "octopus", "office", "ok_hand", "orange_circle", "orange_square",
    "paintbrush", "palette", "panda", "party_popper", "peace_hand", "peach", "pen",
    "pencil", "penguin", "phone", "pig", "pizza", "plus", "point_down", "point_left",
    "point_right", "point_up", "poo", "poop", "popcorn", "pray", "purple_circle",
    "purple_square", "question", "rabbit", "rage", "rain", "raised_hands", "red_circle",
    "red_square", "relieved", "ribbon", "robot", "rocket", "rofl", "rolling_eyes", "rose",
    "school", "scream", "see_no_evil", "ship", "skull", "sleeping",
    "slightly_smiling_face", "smile", "smiley", "smirk", "snail", "sob", "soccer",
    "sparkles", "speak_no_evil", "star", "stars", "stop", "strawberry", "stuck_out_tongue",
    "stuck_out_tongue_winking_eye", "sun", "sunflower", "sunglasses", "sweat", "tada",
    "tea", "tennis", "thinking", "thumbsdown", "thumbsup", "tiger", "tongue", "trophy",
    "truck", "tulip", "unamused", "upside_down_face", "v", "volleyball", "warning",
    "watch", "watermelon", "wave", "whale", "white_check_mark", "wine", "wink", "worried",
    "wrench", "x", "yellow_circle", "yellow_square", "yum",
];

/// `platformMeta()`.
pub fn platform_meta(settings: &Settings, now: DateTime<Utc>) -> PlatformMeta<'_> {
    PlatformMeta {
        version: "v1",
        build: &settings.build,
        release: Release {
            version: &settings.release.version,
            commit: settings.release.commit.as_deref(),
            built_at: settings.release.built_at.as_deref(),
        },
        push_public_key: settings.push_public_key.as_deref(),
        uploads: Uploads {
            max_image_size_kb: settings.uploads.max_image_size_kb,
            max_video_size_kb: settings.uploads.max_video_size_kb,
            max_attachment_size_kb: settings.uploads.max_attachment_size_kb,
            max_image_megapixels: &settings.uploads.max_image_megapixels,
            authorized_extensions: &settings.uploads.authorized_extensions,
            video_extensions: VIDEO_EXTENSIONS,
            video_host: settings.video_host.as_str(),
            video_tus: settings.video_tus(),
        },
        reserved_emoji_shortcodes: RESERVED_EMOJI_SHORTCODES,
        policy: Policy {
            // False since OSO-1341; kept so the wire stays additive.
            dm_requires_shared_group: false,
            max_group_depth: MAX_GROUP_DEPTH,
            max_attachments_per_post: None,
            popular_sort_formula: POPULAR_SORT_FORMULA,
            search_rank_formula: SEARCH_RANK_FORMULA,
            group_rank: GroupRank {
                formula: GROUP_RANK_FORMULA,
                weights: GROUP_RANK,
            },
        },
        verification: settings.verification_policy(now),
        latest_app: LatestApp {
            ios: settings.latest_app_ios.as_deref(),
            android: settings.latest_app_android.as_deref(),
        },
    }
}

/// The handler. Public: the answer does not depend on who asks. The session
/// was still resolved on the way in (`request::answer`), as the original
/// resolves it before every route, so a signed-in caller is stamped as seen.
pub async fn get_meta(state: &AppState, caller: Caller) -> Result<Response, Error> {
    Ok(ok(
        platform_meta(state.platform()?, Utc::now()),
        &caller.request_id,
    ))
}
