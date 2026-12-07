//! UI strings. Danish first, English second. Greenlandic (`kl`) is selectable
//! so the server localizes its own messages, but the UI strings FALL BACK TO
//! DANISH until a `kl` table is written.
//!
//! `Key` is an enum and each table an exhaustive `match`, so a string missing
//! from a language is a compile error rather than a blank label.

use theta_client::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Da,
    En,
    Kl,
}

impl Lang {
    pub const ALL: [Self; 3] = [Self::Da, Self::En, Self::Kl];

    /// The language's own name, which is how a language picker lists it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Da => "Dansk",
            Self::En => "English",
            Self::Kl => "Kalaallisut",
        }
    }

    pub fn locale(self) -> Locale {
        match self {
            Self::Da => Locale::Da,
            Self::En => Locale::En,
            Self::Kl => Locale::Kl,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Language,
    LoginHeading,
    ServerUrl,
    Email,
    Password,
    LogIn,
    LoggingIn,
    CheckingSession,
    ErrorPrefix,
    MissingCredentials,
    NetworkError,
    UnexpectedResponse,
    SessionNotEstablished,
    SignedInAs,
    LogOut,
    LoggingOut,
    FoldersHeading,
    GroupRef,
    GroupRefHint,
    ShowFolders,
    Loading,
    NoFolders,
    DocumentCount,
}

pub fn t(lang: Lang, key: Key) -> &'static str {
    match lang {
        Lang::Da | Lang::Kl => da(key),
        Lang::En => en(key),
    }
}

fn da(key: Key) -> &'static str {
    match key {
        Key::Language => "Sprog",
        Key::LoginHeading => "Log ind på Theta",
        Key::ServerUrl => "Serveradresse",
        Key::Email => "E-mail",
        Key::Password => "Adgangskode",
        Key::LogIn => "Log ind",
        Key::LoggingIn => "Logger ind…",
        Key::CheckingSession => "Tjekker, om du er logget ind…",
        Key::ErrorPrefix => "Fejl:",
        Key::MissingCredentials => "Udfyld både e-mail og adgangskode.",
        Key::NetworkError => "Kunne ikke få forbindelse til serveren.",
        Key::UnexpectedResponse => "Serveren svarede med noget uventet.",
        Key::SessionNotEstablished => {
            "Du blev logget ind, men sessionen kunne ikke bekræftes. I en browser betyder det \
             som regel, at sessionscookien ikke blev gemt."
        }
        Key::SignedInAs => "Logget ind som",
        Key::LogOut => "Log ud",
        Key::LoggingOut => "Logger ud…",
        Key::FoldersHeading => "Dokumentmapper i en gruppe",
        Key::GroupRef => "Gruppe (id eller kortnavn)",
        Key::GroupRefHint => "f.eks. 778301437293695",
        Key::ShowFolders => "Vis mapper",
        Key::Loading => "Henter…",
        Key::NoFolders => "Gruppen har ingen mapper.",
        Key::DocumentCount => "dokumenter",
    }
}

fn en(key: Key) -> &'static str {
    match key {
        Key::Language => "Language",
        Key::LoginHeading => "Log in to Theta",
        Key::ServerUrl => "Server address",
        Key::Email => "Email",
        Key::Password => "Password",
        Key::LogIn => "Log in",
        Key::LoggingIn => "Logging in…",
        Key::CheckingSession => "Checking whether you are logged in…",
        Key::ErrorPrefix => "Error:",
        Key::MissingCredentials => "Enter both email and password.",
        Key::NetworkError => "Could not reach the server.",
        Key::UnexpectedResponse => "The server sent an unexpected response.",
        Key::SessionNotEstablished => {
            "You were logged in, but the session could not be confirmed. In a browser this \
             usually means the session cookie was not stored."
        }
        Key::SignedInAs => "Logged in as",
        Key::LogOut => "Log out",
        Key::LoggingOut => "Logging out…",
        Key::FoldersHeading => "Document folders in a group",
        Key::GroupRef => "Group (id or slug)",
        Key::GroupRefHint => "e.g. 778301437293695",
        Key::ShowFolders => "Show folders",
        Key::Loading => "Loading…",
        Key::NoFolders => "The group has no folders.",
        Key::DocumentCount => "documents",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kl_falls_back_to_da_and_en_differs() {
        assert_eq!(t(Lang::Kl, Key::LogIn), t(Lang::Da, Key::LogIn));
        assert_ne!(t(Lang::En, Key::LogIn), t(Lang::Da, Key::LogIn));
    }
}
