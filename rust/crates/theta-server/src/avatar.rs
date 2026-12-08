//! A person's avatar on the wire: three URLs, 48, 96 and 256 pixels. Ported
//! from `avatarObject` in `backend/src/http/serialize.ts`, `glyphFor` and
//! `colourIndexFor` in `backend/src/modules/uploads/letter-avatar.ts` and
//! `letterAvatarUrl` in `backend/src/modules/media/sign-url.ts`.
//!
//! With a picture, the URLs address the upload at each size (an avatar is
//! public tier, so they carry no signature). Without one they address a
//! LETTER AVATAR: the first letter of the display name on one of twelve
//! colours, both derived from the name here and drawn by the media routes
//! (which stay the original's).
//!
//! This module only writes the URLs. NOT PORTED: the two faces of a group
//! conversation (`groupAvatarObject`, a signed URL) and a deleted account's
//! (`deletedPersonAvatarObject`); they come with the person stanza. Held to the original by
//! `tests/account_vectors.rs`: the alphabet, and the object for names with no
//! Latin letter in them.

use crate::http::URI_COMPONENT;
use percent_encoding::utf8_percent_encode;
use serde::Serialize;
use unicode_normalization::UnicodeNormalization;

/// `MEDIA_V1_PREFIX`.
const MEDIA_PREFIX: &str = "/api/v1/media";

/// `AVATAR_SIZES` in serialize.ts: small, medium, large (§1.11).
const SIZES: [u32; 3] = [48, 96, 256];

/// `LETTER_AVATAR_COLOURS.length`: the web's twelve.
const COLOURS: i64 = 12;

/// The closed alphabet a letter avatar is drawn from: the keys of
/// `GLYPH_PATHS` (`letter-avatar-glyphs.ts`, generated). Anything else is
/// drawn as its base letter, or as `?`.
pub const ALPHABET: &str = "0123456789?ABCDEFGHIJKLMNOPQRSTUVWXYZÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞĀĂĄĆĈĊČĎĐĒĔĖĘĚĜĞĠĢĤĦĨĪĬĮİĲĴĶĹĻĽĿŁŃŅŇŊŌŎŐŒŔŖŘŚŜŞŠŢŤŦŨŪŬŮŰŲŴŶŸŹŻŽǍǏǑǓȘȚΔΩẀẂẄỲ";

/// `avatar: {small, medium, large}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Avatar {
    pub small: String,
    pub medium: String,
    pub large: String,
}

/// `avatarObject`. `name` is the DISPLAY name (`users::display_name`), never
/// the stored one: the glyph is the first letter of what the person is called.
pub fn avatar(name: &str, avatar_upload_id: Option<i64>) -> Avatar {
    let url = |size: u32| match avatar_upload_id {
        // `variantForSize`: the variant is named after its size.
        Some(id) => format!("{MEDIA_PREFIX}/{id}/s{size}"),
        None => format!(
            "{MEDIA_PREFIX}/letter-avatars/{}/{}/{size}.png",
            utf8_percent_encode(glyph(name).encode_utf8(&mut [0; 4]), URI_COMPONENT),
            colour_index(name)
        ),
    };
    Avatar {
        small: url(SIZES[0]),
        medium: url(SIZES[1]),
        large: url(SIZES[2]),
    }
}

/// `glyphFor`: one character from the closed alphabet. The first code point
/// of the trimmed name, upper-cased; if the alphabet has no such capital, the
/// first unit of its canonical decomposition (`ǖ` is a `U`); `?` otherwise.
fn glyph(name: &str) -> char {
    let Some(first) = crate::groups::js_trim(name).chars().next() else {
        return '?';
    };
    let mut upper = first.to_uppercase();
    // `toUpperCase` can answer more than one character (`ß` is `SS`), which
    // is no member of the set; its first letter is then the base.
    if let (Some(only), None) = (upper.next(), upper.next())
        && ALPHABET.contains(only)
    {
        return only;
    }
    // `normalize("NFD")[0]` is a UTF-16 unit: half of a character outside
    // the basic plane is in no alphabet.
    match first.to_uppercase().nfd().next() {
        Some(base) if base.len_utf16() == 1 && ALPHABET.contains(base) => base,
        _ => '?',
    }
}

/// `colourIndexFor`: the web client's hash, kept as written there. It runs
/// over UTF-16 units; `hash << 5` wraps to 32 bits each round and the sum
/// around it does not.
fn colour_index(name: &str) -> i64 {
    let mut hash: i64 = 0;
    for unit in name.encode_utf16() {
        // `<<` works on ToInt32 of its operand: the low 32 bits, signed.
        #[allow(clippy::cast_possible_truncation)]
        let shifted = i64::from((hash as i32).wrapping_shl(5));
        hash = i64::from(unit) + (shifted - hash);
    }
    hash.abs() % COLOURS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The recording's people: `a01-me-bearer`, `r073-me-karin`.
    #[test]
    fn the_recorded_faces() {
        assert_eq!(
            avatar("Ole Pedersen", None).small,
            "/api/v1/media/letter-avatars/O/0/48.png"
        );
        let karin = avatar("Karin Holm", None);
        assert_eq!(karin.medium, "/api/v1/media/letter-avatars/K/5/96.png");
        assert_eq!(karin.large, "/api/v1/media/letter-avatars/K/5/256.png");
    }

    #[test]
    fn a_picture_is_addressed_by_its_upload() {
        let face = avatar("Karin Holm", Some(284_981_478_507_742));
        assert_eq!(face.small, "/api/v1/media/284981478507742/s48");
        assert_eq!(face.large, "/api/v1/media/284981478507742/s256");
    }

    #[test]
    fn every_glyph_is_in_the_alphabet() {
        for name in [
            "", "ß", "ǖ", "😀", "中", "\u{301}a", "ŉ", "ﬁ", "Ω", "ω", "ł",
        ] {
            assert!(ALPHABET.contains(glyph(name)), "{name:?}");
        }
        assert_eq!(glyph("ßtraße"), 'S');
        assert_eq!(glyph("ﬁona"), 'F');
        assert_eq!(glyph("  ǖber"), 'U');
        assert_eq!(glyph("中文"), '?');
    }
}
