//! `/login`: the sign-in form (next-app's `app/login/page.tsx` and the
//! `start` step of `components/LoginCard.tsx`): an email and a password,
//! `POST /api/v1/sessions` from the browser, and on success a full load of
//! where the reader was going. The session is the HttpOnly `_t` cookie the
//! answer sets; the browser sends `Origin`, so the token is not in the body
//! (ADR 0004).
//!
//! NOT HERE YET (#101): the pitch and the group names behind it, the phone's
//! two-step layout, the one-time code by mail (`askCode`, `sent`), signing in
//! for a connecting app, and the saved-login auto-submit.

use dioxus::prelude::*;
use theta_client::ApiError;

use crate::locale::{Locale, use_locale};
use crate::text::t;

#[component]
pub fn Login(redirect: String) -> Element {
    let locale = use_locale()?;
    let mut loading = use_signal(|| false);
    let mut error: Signal<Option<&'static str>> = use_signal(|| None);
    let mut shown = use_signal(|| false);
    // The form submits only once the page is live: before that, a submit
    // would be the browser's own, with the password in the request.
    let mut live = use_signal(|| false);
    use_effect(move || live.set(true));

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if loading() {
            return;
        }
        let field = |name: &str| match event.get_first(name) {
            Some(dioxus::html::FormValue::Text(text)) => text,
            _ => String::new(),
        };
        let (email, password) = (field("email"), field("password"));
        let to = safe_redirect(&redirect);
        // The eye closes on submit (`PasswordInput`).
        shown.set(false);
        error.set(None);
        loading.set(true);
        spawn(async move {
            match crate::api::client().login(email.trim(), &password).await {
                Ok(_) => {
                    // A full load: the next page is rendered with the cookie.
                    // Replace: Back must not return to the form, signed in.
                    let target = serde_json::to_string(&to).unwrap_or_else(|_| "\"/feed\"".into());
                    let _ = document::eval(&format!("window.location.replace({target})"));
                }
                Err(err) => {
                    error.set(Some(refusal(locale, &err)));
                    loading.set(false);
                }
            }
        });
    };

    rsx! {
        document::Title { "{crate::title(t(locale, \"auth.signInTitle\"))}" }
        main { class: "auth",
            section { class: "auth-step",
                h1 { class: "auth-heading", {t(locale, "auth.signInHeading")} }
                form {
                    class: "auth-form",
                    "data-login-form": true,
                    method: "post",
                    onsubmit: submit,
                    div { class: "field",
                        label { r#for: "login-email", {t(locale, "auth.email")} }
                        input {
                            id: "login-email",
                            class: "input",
                            name: "email",
                            r#type: "email",
                            autocomplete: "username",
                            required: true,
                        }
                    }
                    div { class: "field",
                        label { r#for: "login-password", {t(locale, "auth.password")} }
                        div { class: "password",
                            input {
                                id: "login-password",
                                class: "input",
                                name: "password",
                                r#type: if shown() { "text" } else { "password" },
                                autocomplete: "current-password",
                                required: true,
                            }
                            button {
                                class: "reveal",
                                r#type: "button",
                                aria_label: t(locale, "auth.showPassword"),
                                aria_pressed: if shown() { "true" } else { "false" },
                                // The field keeps the focus (and the caret).
                                onmousedown: move |event: MouseEvent| event.prevent_default(),
                                onclick: move |_| shown.toggle(),
                                svg {
                                    width: "20",
                                    height: "20",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "1.75",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    path { d: "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z" }
                                    circle { cx: "12", cy: "12", r: "3" }
                                    if shown() {
                                        path { d: "M3 3l18 18" }
                                    }
                                }
                            }
                        }
                        a { class: "forgot", href: "/login/forgot-password", {t(locale, "auth.forgotPassword")} }
                    }
                    if let Some(message) = error() {
                        p { class: "error", role: "alert", {message} }
                    }
                    button {
                        class: "button button-primary",
                        r#type: "submit",
                        disabled: loading() || !live(),
                        if loading() { {t(locale, "auth.signingIn")} } else { {t(locale, "auth.signIn")} }
                    }
                }
                a { class: "button button-secondary", href: "/login/opret-konto", {t(locale, "auth.newHere")} }
            }
        }
    }
}

/// What the form says when the server refuses (`submitPassword`).
fn refusal(locale: Locale, err: &ApiError) -> &'static str {
    match err {
        ApiError::Api { code, .. } if code == "invalidCredentials" => {
            t(locale, "auth.invalidCredentials")
        }
        ApiError::Api { code, .. } if code == "rateLimited" => t(locale, "auth.rateLimited"),
        _ => t(locale, "auth.somethingWentWrong"),
    }
}

/// `safeRedirect` (`next-app/app/login/redirect.ts`): a path on this site, or
/// `/feed`. Never another origin, including the `//host` and `/\host` forms a
/// browser would take as one.
pub fn safe_redirect(redirect: &str) -> String {
    const FEED: &str = "/feed";
    if !redirect.starts_with('/') {
        return FEED.to_owned();
    }
    // `new URL(redirect, BASE)` treats a backslash as a slash in a special
    // scheme's URL, and a protocol-relative form leaves the origin.
    let normalised = redirect.replace('\\', "/");
    if normalised.starts_with("//") || redirect.chars().any(|c| c.is_control()) {
        return FEED.to_owned();
    }
    // `/.//host` resolves to `//host`.
    let path = normalised.split(['?', '#']).next().unwrap_or_default();
    let resolved = resolve_dots(path);
    if resolved.starts_with("//") {
        return FEED.to_owned();
    }
    format!("{resolved}{}", &normalised[path.len()..])
}

/// The dot segments of a path, removed as a URL parser removes them.
fn resolve_dots(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let segments: Vec<&str> = path.split('/').skip(1).collect();
    let last = segments.len().saturating_sub(1);
    for (i, segment) in segments.iter().enumerate() {
        match *segment {
            "." | "%2e" | "%2E" => {
                if i == last {
                    out.push("");
                }
            }
            ".." | ".%2e" | "%2e." | "%2e%2e" | ".%2E" | "%2E." | "%2E%2E" => {
                out.pop();
                if i == last {
                    out.push("");
                }
            }
            other => out.push(other),
        }
    }
    format!("/{}", out.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_redirect_stays_on_this_site() {
        assert_eq!(safe_redirect(""), "/feed");
        assert_eq!(safe_redirect("https://evil.test/"), "/feed");
        assert_eq!(safe_redirect("//evil.test/x"), "/feed");
        assert_eq!(safe_redirect("/\\evil.test"), "/feed");
        assert_eq!(safe_redirect("/.//evil.test"), "/feed");
        assert_eq!(
            safe_redirect("/grupper/1/dokumenter"),
            "/grupper/1/dokumenter"
        );
        assert_eq!(safe_redirect("/a/../b?x=1#y"), "/b?x=1#y");
        assert_eq!(safe_redirect("/feed?tab=2"), "/feed?tab=2");
    }
}
