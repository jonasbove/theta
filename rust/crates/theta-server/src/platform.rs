//! The deployment's settings the ported routes read, beyond the database and
//! the key ring (`config.rs`): what `GET /meta` publishes, the verification
//! policy in `Me`, the poll cadence floor, and one a response is computed
//! with (the signed-media window a state token's deadline is measured by).
//! Ported from the parts
//! of `backend/src/config.ts` those read, `platformInfo`
//! (`backend/src/modules/discovery/platform-info.ts`), `verificationPolicy`
//! (`backend/src/modules/verification/policy.ts`) and `pollFloorMs`
//! (`backend/src/http/adaptive-poll-floor.ts`).
//!
//! Same names, same defaults. NARROWER than the original where it coerces: a
//! number must be written in plain decimal (`10240`, not `1e4` or ` 10240`),
//! which is what a deployment writes. A value outside that is not guessed at:
//! [`Settings::from_lookup`] fails, and every route that reads these settings
//! is left to the original ([`crate::AppState::platform`]), which either reads
//! the value its own way or refused to start on it.
//!
//! All of it is held to the original by `tests/account_vectors.rs`, which has
//! the original compute `platformMeta()` and `verificationPolicy()` under
//! several environments.

use crate::groups::js_trim;
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc, Weekday};

/// `FALLBACK_VERSION` in platform-info.ts.
const FALLBACK_VERSION: &str = "0.8.0";

/// The default of `UPLOADS_AUTHORIZED_EXTENSIONS`.
const DEFAULT_EXTENSIONS: &str = "jpg|jpeg|png|gif|heic|heif|webp|avif|svg|pdf|doc|docx|odt|ods|odp|xls|xlsx|ppt|pptx|csv|txt|zip|mp3|wav|ogg|webm|weba|m4a|flac|mp4|mov";

/// Where the original looks for `build_info.json`: beside its `src/`. The
/// port has no directory of its own to look in, so it reads the original's,
/// by the path of this checkout. A deployment that moves the binary away from
/// the checkout has to say the version in the three `THETA_*` variables, or
/// `GET /meta` answers the fallback where the original answers the file.
const BUILD_INFO_FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../backend/build_info.json"
);

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// `THETA_BUILD`.
    pub build: String,
    pub release: Release,
    /// `THETA_VAPID_PUBLIC_KEY`, when push is configured.
    pub push_public_key: Option<String>,
    pub uploads: Uploads,
    pub video_host: VideoHost,
    /// `VIDEO_LOCAL_TUS`.
    pub video_local_tus: bool,
    /// `THETA_VERIFICATION_REQUIRED_FROM`.
    pub verification_required: Option<VerificationRequired>,
    /// `THETA_LATEST_APP_IOS`, `THETA_LATEST_APP_ANDROID`.
    pub latest_app_ios: Option<String>,
    pub latest_app_android: Option<String>,
    /// `MEDIA_SIGNED_WINDOW_SECONDS`: how long a signed media URL lives, which
    /// a state token's deadline is measured against (`crate::state`).
    pub media_signed_window_seconds: u64,
    poll_floor_ms: Result<u64, &'static str>,
}

/// `platformInfo()`: environment, then `build_info.json`, then a constant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub commit: Option<String>,
    /// `isoOrNull(built_at)`: as `Date.prototype.toISOString` writes it.
    pub built_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Uploads {
    pub max_image_size_kb: u64,
    pub max_video_size_kb: u64,
    pub max_attachment_size_kb: u64,
    pub max_image_megapixels: serde_json::Number,
    /// `uploadsAuthorizedExtensions`, sorted.
    pub authorized_extensions: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoHost {
    Local,
    Bunny,
}

impl VideoHost {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Bunny => "bunny",
        }
    }
}

/// `verificationRequired`: the date as written, and the instant it begins in
/// Denmark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationRequired {
    pub date: String,
    pub from: DateTime<Utc>,
}

/// `verificationPolicy()`'s answer, as `Me` and `PlatformMeta` both carry it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerificationPolicy<'a> {
    /// `YYYY-MM-DD`, or `None` when verification is not mandatory.
    pub required_from: Option<&'a str>,
    pub enforced: bool,
}

impl Settings {
    pub fn from_env() -> Result<Self, String> {
        let build_info = std::fs::read_to_string(BUILD_INFO_FILE).ok();
        Self::from_lookup(|name| std::env::var(name).ok(), build_info.as_deref())
    }

    /// `build_info` is the text of the original's `build_info.json`, if it
    /// has one.
    pub fn from_lookup(
        env: impl Fn(&str) -> Option<String>,
        build_info: Option<&str>,
    ) -> Result<Self, String> {
        let truthy = |name: &str| env(name).filter(|v| !v.is_empty());
        let trimmed = |name: &str| {
            env(name)
                .map(|v| js_trim(&v).to_owned())
                .filter(|v| !v.is_empty())
        };

        // A file that does not parse is no file (`buildInfoFile`'s catch).
        let file: serde_json::Value = build_info
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        let from_file = |key: &str| match &file[key] {
            serde_json::Value::Null => Ok(None),
            serde_json::Value::String(s) if s.is_empty() => Ok(None),
            serde_json::Value::String(s) => Ok(Some(s.clone())),
            // JavaScript's `||` would pass a number or an object through.
            _ => Err(format!("build_info.json: `{key}` is not a string")),
        };
        let release = |name: &str, key: &str| match truthy(name) {
            Some(value) => Ok(Some(value)),
            None => from_file(key),
        };
        let built_at = match release("THETA_BUILD_DATE", "built_at")? {
            None => None,
            Some(written) => Some(iso_instant(&written).ok_or_else(|| {
                format!("THETA_BUILD_DATE={written} is not written as an RFC 3339 instant")
            })?),
        };

        let poll_floor_adaptive = booleanish(&env, "THETA_POLL_FLOOR_ADAPTIVE", false)?;
        let poll_floor_fixed = integer(&env, "THETA_POLL_AFTER_FLOOR_MS", 0, 0)?;

        let extensions = env("UPLOADS_AUTHORIZED_EXTENSIONS");
        let extensions = extensions.as_deref().unwrap_or(DEFAULT_EXTENSIONS);
        if !extensions.is_ascii() {
            return Err("UPLOADS_AUTHORIZED_EXTENSIONS has a character outside ASCII".into());
        }
        let mut authorized_extensions: Vec<String> = extensions
            .split('|')
            .map(|s| js_trim(s).to_ascii_lowercase())
            .map(|s| s.strip_prefix('.').map(str::to_owned).unwrap_or(s))
            .filter(|s| !s.is_empty())
            .collect();
        authorized_extensions.sort_unstable();
        authorized_extensions.dedup();

        let video_host = match env("VIDEO_HOST").as_deref() {
            None | Some("local") => VideoHost::Local,
            Some("bunny") => VideoHost::Bunny,
            Some(other) => return Err(format!("VIDEO_HOST={other} is not local or bunny")),
        };
        Ok(Self {
            build: env("THETA_BUILD").unwrap_or_else(|| "dev".into()),
            release: Release {
                version: release("THETA_VERSION", "version")?
                    .unwrap_or_else(|| FALLBACK_VERSION.into()),
                commit: release("THETA_BUILD_COMMIT", "commit")?,
                built_at,
            },
            push_public_key: truthy("THETA_VAPID_PUBLIC_KEY"),
            uploads: Uploads {
                max_image_size_kb: integer(&env, "UPLOADS_MAX_IMAGE_SIZE_KB", 10240, 1)?,
                max_video_size_kb: integer(&env, "UPLOADS_MAX_VIDEO_SIZE_KB", 102_400, 1)?,
                max_attachment_size_kb: integer(
                    &env,
                    "UPLOADS_MAX_ATTACHMENT_SIZE_KB",
                    102_400,
                    1,
                )?,
                max_image_megapixels: megapixels(&env)?,
                authorized_extensions,
            },
            video_host,
            video_local_tus: booleanish(&env, "VIDEO_LOCAL_TUS", true)?,
            verification_required: trimmed("THETA_VERIFICATION_REQUIRED_FROM")
                .map(|date| verification_required_from(&date))
                .transpose()?,
            latest_app_ios: app_version(trimmed("THETA_LATEST_APP_IOS"), "THETA_LATEST_APP_IOS")?,
            latest_app_android: app_version(
                trimmed("THETA_LATEST_APP_ANDROID"),
                "THETA_LATEST_APP_ANDROID",
            )?,
            media_signed_window_seconds: integer(&env, "MEDIA_SIGNED_WINDOW_SECONDS", 3600, 1)?,
            poll_floor_ms: if poll_floor_adaptive {
                Err(
                    "THETA_POLL_FLOOR_ADAPTIVE: the floor follows the original's own event loop, and every cadence is jittered",
                )
            } else {
                Ok(poll_floor_fixed)
            },
        })
    }

    /// `verificationPolicy(now)`: `enforced` is computed per call, because
    /// the date passes while the process is running.
    pub fn verification_policy(&self, now: DateTime<Utc>) -> VerificationPolicy<'_> {
        match &self.verification_required {
            None => VerificationPolicy {
                required_from: None,
                enforced: false,
            },
            Some(required) => VerificationPolicy {
                required_from: Some(&required.date),
                enforced: now >= required.from,
            },
        }
    }

    /// `VIDEO_HOST === "bunny" || VIDEO_LOCAL_TUS`.
    pub fn video_tus(&self) -> bool {
        self.video_host == VideoHost::Bunny || self.video_local_tus
    }

    /// The cadence a pollable read advertises (`meta.pollAfterMs`): the
    /// route's own, raised to the floor (`advertisedPollAfterMs`). `Err` with
    /// the adaptive floor on, which only the original's process can compute.
    pub fn poll_after_ms(&self, route_ms: u64) -> Result<u64, &'static str> {
        Ok(route_ms.max(self.poll_floor_ms?))
    }
}

/// `z.coerce.number().int()` with a lower bound, for a value in plain decimal.
fn integer(
    env: impl Fn(&str) -> Option<String>,
    name: &str,
    default: u64,
    min: u64,
) -> Result<u64, String> {
    let Some(raw) = env(name) else {
        return Ok(default);
    };
    let plain = !raw.is_empty()
        && raw.bytes().all(|b| b.is_ascii_digit())
        && (raw == "0" || !raw.starts_with('0'));
    raw.parse::<u64>()
        .ok()
        // Past 2^53 the original holds a rounded number.
        .filter(|n| plain && *n >= min && *n <= crate::groups::MAX_SAFE_INTEGER.unsigned_abs())
        .ok_or_else(|| format!("{name}={raw} is not a plain integer of at least {min}"))
}

/// `UPLOADS_MAX_IMAGE_MEGAPIXELS`: `z.coerce.number().positive()`, default 40.
/// Kept as the number JSON writes: `40`, `62.5`.
fn megapixels(env: impl Fn(&str) -> Option<String>) -> Result<serde_json::Number, String> {
    let name = "UPLOADS_MAX_IMAGE_MEGAPIXELS";
    let Some(raw) = env(name) else {
        return Ok(40.into());
    };
    let refused = || format!("{name}={raw} is not a plain positive decimal");
    let (whole, fraction) = raw.split_once('.').unwrap_or((&raw, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let plain = !whole.is_empty()
        && whole.len() <= 9
        && digits(whole)
        && (whole == "0" || !whole.starts_with('0'))
        && digits(fraction)
        && fraction.len() <= 6
        && (fraction.is_empty() != raw.contains('.'));
    if !plain {
        return Err(refused());
    }
    if fraction.bytes().all(|b| b == b'0') {
        // JavaScript writes 40.0 as `40`.
        return whole
            .parse::<u64>()
            .ok()
            .filter(|n| *n > 0)
            .map(Into::into)
            .ok_or_else(refused);
    }
    // Between 0.001 and 10^9 JavaScript and serde_json write the same
    // digits: the shortest that read back as this number, without an
    // exponent. Below 0.00001 serde_json writes one and JavaScript does not.
    raw.parse::<f64>()
        .ok()
        .filter(|megapixels| *megapixels >= 0.001)
        .and_then(serde_json::Number::from_f64)
        .ok_or_else(refused)
}

/// `booleanish`: `0`, `1`, `true` or `false`.
fn booleanish(
    env: impl Fn(&str) -> Option<String>,
    name: &str,
    default: bool,
) -> Result<bool, String> {
    match env(name).as_deref() {
        None => Ok(default),
        Some("1" | "true") => Ok(true),
        Some("0" | "false") => Ok(false),
        Some(other) => Err(format!("{name}={other} is not 0, 1, true or false")),
    }
}

/// `/^(\d+(\.\d+)*)?$/` over the trimmed value: a version like `1.0.13`.
fn app_version(value: Option<String>, name: &str) -> Result<Option<String>, String> {
    match value {
        None => Ok(None),
        Some(v)
            if v.split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())) =>
        {
            Ok(Some(v))
        }
        Some(v) => Err(format!("{name}={v} is not a version like 1.0.13")),
    }
}

/// `new Date(value).toISOString()` for a value written as an RFC 3339
/// instant with at most milliseconds (`2026-11-30T08:15:00Z`). `Date` reads
/// many other spellings; `None` for those, and the caller does not guess.
fn iso_instant(written: &str) -> Option<String> {
    let bytes = written.as_bytes();
    let shape = written.is_ascii()
        && bytes.len() >= 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        // `:60` is a leap second to chrono and an invalid date to JavaScript.
        && &written[17..19] != "60";
    if !shape {
        return None;
    }
    let rest = written.get(19..)?;
    let (fraction, zone) = match rest.strip_prefix('.') {
        Some(after) => after.split_at(after.find(['Z', '+', '-'])?),
        None => ("", rest),
    };
    let zone_ok = zone == "Z"
        || (zone.len() == 6 && zone.as_bytes()[3] == b':' && zone.starts_with(['+', '-']));
    if fraction.len() > 3 || !zone_ok || rest.starts_with('.') == fraction.is_empty() {
        return None;
    }
    let at = DateTime::parse_from_rfc3339(written).ok()?;
    Some(js_iso(at.with_timezone(&Utc)))
}

/// `Date.prototype.toISOString`: UTC, milliseconds, `Z`. A timestamp from the
/// database has microseconds, which a JavaScript `Date` drops.
pub fn js_iso(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// `verificationRequiredFrom`: `YYYY-MM-DD` and the instant that date begins
/// in Denmark, which is 23:00 UTC the day before in winter and 22:00 in
/// summer.
///
/// The original asks `Intl` which of the two a Danish clock reads as 00.
/// Here it is the rule the EU has had since 1996: summer time from 01:00 UTC
/// on the last Sunday of March to 01:00 UTC on the last Sunday of October, so
/// midnight on the March Sunday itself is still winter time and midnight on
/// the October one still summer time.
fn verification_required_from(date: &str) -> Result<VerificationRequired, String> {
    let refused =
        || format!("THETA_VERIFICATION_REQUIRED_FROM must be a date like 2027-01-15, got: {date}");
    let bytes = date.as_bytes();
    let shape = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| matches!(i, 4 | 7) || b.is_ascii_digit());
    if !shape {
        return Err(refused());
    }
    let day = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| refused())?;
    // `Date.UTC` reads a year below 100 as 19xx, so the original refuses it;
    // before 1996 the rule above is not the one that applied.
    if day.year() < 1996 {
        return Err(format!(
            "THETA_VERIFICATION_REQUIRED_FROM={date} is before 1996"
        ));
    }
    let last_sunday = |month: u32| {
        (25..=31)
            .rev()
            .filter_map(|d| NaiveDate::from_ymd_opt(day.year(), month, d))
            .find(|d| d.weekday() == Weekday::Sun)
    };
    let (Some(begins), Some(ends)) = (last_sunday(3), last_sunday(10)) else {
        return Err(refused());
    };
    let summer = day > begins && day <= ends;
    let midnight_utc = Utc.from_utc_datetime(&day.and_time(chrono::NaiveTime::MIN));
    Ok(VerificationRequired {
        date: date.to_owned(),
        from: midnight_utc - Duration::hours(if summer { 2 } else { 1 }),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn settings(pairs: &[(&str, &str)]) -> Result<Settings, String> {
        Settings::from_lookup(
            |name| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| (*v).to_owned())
            },
            None,
        )
    }

    #[test]
    fn a_number_the_original_would_coerce_is_not_guessed_at() {
        assert_eq!(settings(&[]).unwrap().uploads.max_image_size_kb, 10240);
        for raw in ["1e4", " 10240", "010240", "0x10", "", "0", "-1", "10240.0"] {
            assert!(
                settings(&[("UPLOADS_MAX_IMAGE_SIZE_KB", raw)]).is_err(),
                "{raw:?}"
            );
        }
        for raw in [
            "0",
            "0.0",
            "1e2",
            ".5",
            "5.",
            "-1",
            "1.0000001",
            "0.000005",
            "",
        ] {
            assert!(
                settings(&[("UPLOADS_MAX_IMAGE_MEGAPIXELS", raw)]).is_err(),
                "{raw:?}"
            );
        }
        let megapixels = |raw| {
            settings(&[("UPLOADS_MAX_IMAGE_MEGAPIXELS", raw)])
                .unwrap()
                .uploads
                .max_image_megapixels
                .to_string()
        };
        assert_eq!(megapixels("40.0"), "40");
        assert_eq!(megapixels("62.5"), "62.5");
        assert_eq!(megapixels("0.25"), "0.25");
        assert!(settings(&[("VIDEO_LOCAL_TUS", "yes")]).is_err());
        assert!(settings(&[("VIDEO_HOST", "vimeo")]).is_err());
        assert!(settings(&[("THETA_LATEST_APP_IOS", "1.0.x")]).is_err());
    }

    #[test]
    fn the_adaptive_floor_is_the_originals_alone() {
        let fixed = settings(&[("THETA_POLL_AFTER_FLOOR_MS", "20000")]).unwrap();
        assert_eq!(fixed.poll_after_ms(15_000), Ok(20_000));
        assert_eq!(fixed.poll_after_ms(30_000), Ok(30_000));
        let adaptive = settings(&[("THETA_POLL_FLOOR_ADAPTIVE", "1")]).unwrap();
        assert!(adaptive.poll_after_ms(15_000).is_err());
        // Everything that does not advertise a cadence is still answered.
        assert_eq!(adaptive.build, "dev");
    }

    #[test]
    fn a_build_date_is_an_rfc_3339_instant_or_the_originals_to_read() {
        let built = |raw| settings(&[("THETA_BUILD_DATE", raw)]).map(|s| s.release.built_at);
        assert_eq!(
            built("2026-11-30T08:15:00Z").unwrap().as_deref(),
            Some("2026-11-30T08:15:00.000Z")
        );
        assert_eq!(
            built("2026-11-30T08:15:00.25+02:00").unwrap().as_deref(),
            Some("2026-11-30T06:15:00.250Z")
        );
        assert_eq!(built("").unwrap(), None);
        for raw in [
            "2026-11-30",
            "30 Nov 2026",
            "2026-11-30T08:15:00",
            "2026-11-30T08:15:60Z",
            "2026-11-30T08:15:00.1234Z",
            "2026-11-30T08:15:00.Z",
            "2026-11-30 08:15:00Z",
            "yesterday",
        ] {
            assert!(built(raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn the_release_falls_back_to_the_file_and_then_a_constant() {
        let file = r#"{"version":"2.0.0","commit":"abc","built_at":"2026-01-02T03:04:05Z"}"#;
        let from_file = Settings::from_lookup(|_| None, Some(file)).unwrap().release;
        assert_eq!(from_file.version, "2.0.0");
        assert_eq!(from_file.commit.as_deref(), Some("abc"));
        assert_eq!(
            from_file.built_at.as_deref(),
            Some("2026-01-02T03:04:05.000Z")
        );
        let env_wins = Settings::from_lookup(
            |name| (name == "THETA_VERSION").then(|| "3.0.0".to_owned()),
            Some(file),
        )
        .unwrap()
        .release;
        assert_eq!(env_wins.version, "3.0.0");
        assert_eq!(env_wins.commit.as_deref(), Some("abc"));
        let broken = Settings::from_lookup(|_| None, Some("{not json"))
            .unwrap()
            .release;
        assert_eq!(broken.version, FALLBACK_VERSION);
        assert!(Settings::from_lookup(|_| None, Some(r#"{"version":2}"#)).is_err());
    }

    #[test]
    fn a_date_that_is_not_one_is_refused() {
        for raw in [
            "2027-02-30",
            "2027-13-01",
            "27-01-15",
            "2027-1-15",
            "2027/01/15",
            "0027-01-15",
        ] {
            assert!(
                settings(&[("THETA_VERIFICATION_REQUIRED_FROM", raw)]).is_err(),
                "{raw}"
            );
        }
    }
}
