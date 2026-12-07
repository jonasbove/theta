//! Which language a response is written in, and what a sentence in three
//! languages is. Ported from `backend/src/http/locale.ts` and
//! `backend/src/lib/i18n.ts`.
//!
//! The account's stored choice, then the `theta_locale` cookie, then Danish.
//! `Accept-Language` is not consulted by the original, so not here either.
//!
//! The original keeps the current locale in an `AsyncLocalStorage` and a
//! sentence picks its side when it is built. Here nothing is ambient: what a
//! handler raises is [`Localized`], and the locale is given once, where the
//! response is written. A slice's own sentences implement [`Localized`] in the
//! slice's module (`crate::messages` holds the ones every area shares).

use crate::http::cookie;
use axum::http::HeaderMap;
use std::fmt::Debug;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Locale {
    #[default]
    Da,
    En,
    Kl,
}

pub const LOCALE_COOKIE: &str = "theta_locale";

impl Locale {
    /// `LOCALES`, in the original's order.
    pub const ALL: [Self; 3] = [Self::Da, Self::En, Self::Kl];

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "da" => Some(Self::Da),
            "en" => Some(Self::En),
            "kl" => Some(Self::Kl),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Da => "da",
            Self::En => "en",
            Self::Kl => "kl",
        }
    }

    /// `INTL_TAG`: the BCP 47 tag dates and numbers are formatted with.
    /// Greenlandic is `da-DK`: a date on its own is written as in Danish.
    pub fn intl_tag(self) -> &'static str {
        match self {
            Self::Da | Self::Kl => "da-DK",
            Self::En => "en-GB",
        }
    }

    /// This locale's side of a sentence written as `[da, en, kl]`.
    pub fn pick<T: Copy>(self, sides: [T; 3]) -> T {
        match self {
            Self::Da => sides[0],
            Self::En => sides[1],
            Self::Kl => sides[2],
        }
    }
}

/// `requestLocale`.
pub fn request_locale(account: Option<Locale>, cookie: Option<&str>) -> Locale {
    account
        .or_else(|| cookie.and_then(Locale::parse))
        .unwrap_or_default()
}

/// `requestLocale` over the request itself: `account` is the signed-in
/// user's stored locale, the cookie is read from `headers`.
pub fn locale_of(account: Option<Locale>, headers: &HeaderMap) -> Locale {
    request_locale(account, cookie(headers, LOCALE_COOKIE).as_deref())
}

/// A sentence that exists in every locale: `defineMessages`' result, one key
/// of it, with its arguments. Rendered when the response is written.
///
/// A `String` or `&str` is itself in every locale: the text a call site
/// already holds (a name, an app's own sentence).
pub trait Localized: Debug + Send + Sync {
    fn render(&self, locale: Locale) -> String;
}

impl Localized for String {
    fn render(&self, _: Locale) -> String {
        self.clone()
    }
}

impl Localized for &'static str {
    fn render(&self, _: Locale) -> String {
        (*self).to_owned()
    }
}

impl Localized for Box<dyn Localized> {
    fn render(&self, locale: Locale) -> String {
        (**self).render(locale)
    }
}

/// `klCase`: a Greenlandic case ending on a name, with the vowel class
/// decided once (y, æ, ø, å count as vowels). A closing tag is looked past to
/// find the last letter; a name ending in a number goes by how the number is
/// read in Danish.
pub fn kl_case(name: &str, after_vowel: &str, after_consonant: &str) -> String {
    let text = without_trailing_tags(name);
    let digits_from = text.rfind(|c: char| !c.is_ascii_digit()).map_or(0, |i| {
        i + text[i..].chars().next().map_or(1, char::len_utf8)
    });
    let digits = &text[digits_from..];
    let vowel = if digits.is_empty() {
        text.chars()
            .next_back()
            .is_some_and(|c| "aeiouyæøåAEIOUYÆØÅ".contains(c))
    } else {
        // `Number(digits)`: a double, as the original computes with.
        reads_with_vowel(digits.parse::<f64>().unwrap_or(f64::INFINITY))
    };
    format!(
        "{name}{}",
        if vowel { after_vowel } else { after_consonant }
    )
}

/// `name.replace(/(?:<[^>]*>)+$/, "")`: the run of tags the text ends with.
fn without_trailing_tags(name: &str) -> &str {
    let mut text = name;
    while let Some(body) = text.strip_suffix('>') {
        // A tag opens at the first `<` after the previous `>`: `[^>]*` may
        // hold a `<`, never a `>`.
        let after_previous = body.rfind('>').map_or(0, |i| i + 1);
        match body[after_previous..].find('<') {
            Some(open) => text = &body[..after_previous + open],
            None => break,
        }
    }
    text
}

/// `klNum`: a Greenlandic case ending on a count. The number is read aloud in
/// Danish, so the ending follows the Danish word's last sound: "48-t"
/// (otteogfyrre), "13-it" (tretten), "1.234-t".
pub fn kl_num(n: u64, after_vowel: &str, after_consonant: &str) -> String {
    // Exact for every count below 2^53, as the original's doubles are.
    #[allow(clippy::cast_precision_loss)]
    let vowel = reads_with_vowel(n as f64);
    format!(
        "{}{}",
        da_number(n),
        if vowel { after_vowel } else { after_consonant }
    )
}

/// `n.toLocaleString("da-DK")` for a whole number: groups of three, with a dot.
pub fn da_number(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

/// `readsWithVowel`: whether the Danish word for `n` ends in a vowel.
fn reads_with_vowel(n: f64) -> bool {
    // 0-19: nul, en, to, tre, fire, fem, seks, syv, otte, ni, ti, elleve, tolv, tretten …
    const UNITS: &[u8; 20] = b"ccvvvcccvvvvcccccccc";
    // 20-90: tyve, tredive, fyrre, halvtreds, tres, halvfjerds, firs, halvfems.
    const TENS: &[u8; 10] = b"  vvvccccc";
    let r = n % 100.0;
    if n >= 100.0 && r == 0.0 {
        return n % 1000.0 != 0.0; // hundrede, but tusind
    }
    // `r` is a whole number in 0..100, or NaN for a number too long to be
    // one; a string index that is not there is `undefined`, never "v".
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let index = |x: f64| {
        if x.is_finite() {
            x as usize
        } else {
            usize::MAX
        }
    };
    let letter = if r < 20.0 {
        UNITS.get(index(r))
    } else {
        TENS.get(index((r / 10.0).floor()))
    };
    letter == Some(&b'v')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_then_cookie_then_danish() {
        assert_eq!(request_locale(Some(Locale::Kl), Some("en")), Locale::Kl);
        assert_eq!(request_locale(None, Some("en")), Locale::En);
        assert_eq!(request_locale(None, Some("fr")), Locale::Da);
        assert_eq!(request_locale(None, Some("EN")), Locale::Da);
        assert_eq!(request_locale(None, None), Locale::Da);
    }

    #[test]
    fn every_locale_parses_back() {
        for locale in Locale::ALL {
            assert_eq!(Locale::parse(locale.as_str()), Some(locale));
        }
    }
}
