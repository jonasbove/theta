//! Which language a page is in: next-app's rule (`lib/i18n/server.ts`). With
//! `THETA_I18N=1` the `theta_locale` cookie, when it names one of the three;
//! otherwise, and always while the flag is off, Danish.

use dioxus::prelude::*;
pub use theta_client::Locale;

/// `LOCALE_COOKIE`.
pub const COOKIE: &str = "theta_locale";

/// The locale a `Cookie` header asks for, under the flag.
pub fn from_cookie_header(header: Option<&str>, i18n_enabled: bool) -> Locale {
    if !i18n_enabled {
        return Locale::Da;
    }
    header
        .into_iter()
        .flat_map(|h| h.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE)
        .and_then(|(_, value)| match value {
            "da" => Some(Locale::Da),
            "en" => Some(Locale::En),
            "kl" => Some(Locale::Kl),
            _ => None,
        })
        .unwrap_or(Locale::Da)
}

/// The page's locale: decided on the server from the request, and handed to
/// the browser with the page, so the hydrated page says what was rendered.
pub fn use_locale() -> Result<Locale, RenderError> {
    let code = use_server_future(|| async { server_locale().code().to_owned() })?;
    let code = code.read();
    Ok(match code.as_deref() {
        Some("en") => Locale::En,
        Some("kl") => Locale::Kl,
        _ => Locale::Da,
    })
}

fn server_locale() -> Locale {
    #[cfg(feature = "server")]
    {
        let enabled = std::env::var("THETA_I18N").is_ok_and(|v| v == "1");
        from_cookie_header(crate::api::cookie_header().as_deref(), enabled)
    }
    #[cfg(not(feature = "server"))]
    {
        Locale::Da
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cookie_decides_only_under_the_flag() {
        let header = Some("_t=k1.x; theta_locale=kl");
        assert_eq!(from_cookie_header(header, false), Locale::Da);
        assert_eq!(from_cookie_header(header, true), Locale::Kl);
        assert_eq!(
            from_cookie_header(Some("theta_locale=fr"), true),
            Locale::Da
        );
        assert_eq!(from_cookie_header(None, true), Locale::Da);
    }
}
