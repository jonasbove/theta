//! Which language a response is written in. Ported from
//! `backend/src/http/locale.ts` and `backend/src/lib/i18n.ts`.
//!
//! The account's stored choice, then the `theta_locale` cookie, then Danish.
//! `Accept-Language` is not consulted by the original, so not here either.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    Da,
    En,
    Kl,
}

pub const LOCALE_COOKIE: &str = "theta_locale";

impl Locale {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "da" => Some(Self::Da),
            "en" => Some(Self::En),
            "kl" => Some(Self::Kl),
            _ => None,
        }
    }
}

/// `requestLocale`.
pub fn request_locale(account: Option<Locale>, cookie: Option<&str>) -> Locale {
    account
        .or_else(|| cookie.and_then(Locale::parse))
        .unwrap_or_default()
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
}
