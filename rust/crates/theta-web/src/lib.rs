//! Theta on the web (ADR 0009): Dioxus fullstack, rendered on the server and
//! hydrated to wasm, served same-origin by the front door (`rust/app`). The
//! pages are next-app's, screen for screen, over `theta-client`:
//!
//!   /login                       signing in with an email and a password
//!   /grupper/{slug}/dokumenter   a group's document folders (the shelf)
//!
//! What next-app has on those screens that is not here yet is listed in
//! `rust/docs/rust-port.md` ("The frontend gates") and in its tickets.

use dioxus::prelude::*;

pub mod api;
mod documents;
pub mod locale;
mod login;
#[cfg(feature = "server")]
pub mod serve;
pub mod text;

pub use route::Route;

mod route {
    // `Routable`'s expansion has a call it cannot reach (dioxus 0.7.10).
    #![allow(unreachable_code)]
    use crate::documents::Documents;
    use crate::login::Login;
    use dioxus::prelude::*;

    /// The pages this crate answers, by the paths next-app answers them at.
    #[derive(Clone, Debug, PartialEq, Routable)]
    pub enum Route {
        /// `?redirect=` is where a successful sign-in goes (next-app's
        /// `safeRedirect`); empty is `/feed`.
        #[route("/login?:redirect")]
        Login { redirect: String },
        #[route("/grupper/:slug/dokumenter")]
        Documents { slug: String },
    }
}

/// The stylesheets, from the crate's `public/` (copied into the bundle as
/// they are; `asset!` would need the server binary built by `dx`, and the
/// front door is built by cargo).
const TOKENS: &str = "/css/tokens.css";
const STYLE: &str = "/css/theta-web.css";

#[component]
pub fn App() -> Element {
    rsx! {
        document::Stylesheet { href: TOKENS }
        document::Stylesheet { href: STYLE }
        Router::<Route> {}
    }
}

/// `<title>` as next-app's `useTitle` writes it.
pub fn title(suffix: &str) -> String {
    format!("{suffix} | Theta")
}
