//! The fallback sentences of the legacy-shaped errors (`/theta/*`). Ported
//! from `backend/src/messages/errors.ts`.

use crate::locale::{Locale, Localized};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorMessage {
    Generic,
    BadRequest,
    NotSignedIn,
    InvalidCredentials,
    Forbidden,
    /// Kept verbatim in every language: see `badCsrf` in `http/errors.ts`.
    BadCsrf,
    NotFound,
    Conflict,
    Unprocessable,
    RateLimited,
    BadGateway,
    NotImplemented,
    UnknownEndpoint,
    InternalError,
}

impl ErrorMessage {
    pub const ALL: [Self; 14] = [
        Self::Generic,
        Self::BadRequest,
        Self::NotSignedIn,
        Self::InvalidCredentials,
        Self::Forbidden,
        Self::BadCsrf,
        Self::NotFound,
        Self::Conflict,
        Self::Unprocessable,
        Self::RateLimited,
        Self::BadGateway,
        Self::NotImplemented,
        Self::UnknownEndpoint,
        Self::InternalError,
    ];

    /// The key in the original's table.
    pub fn key(self) -> &'static str {
        match self {
            Self::Generic => "generic",
            Self::BadRequest => "badRequest",
            Self::NotSignedIn => "notSignedIn",
            Self::InvalidCredentials => "invalidCredentials",
            Self::Forbidden => "forbidden",
            Self::BadCsrf => "badCsrf",
            Self::NotFound => "notFound",
            Self::Conflict => "conflict",
            Self::Unprocessable => "unprocessable",
            Self::RateLimited => "rateLimited",
            Self::BadGateway => "badGateway",
            Self::NotImplemented => "notImplemented",
            Self::UnknownEndpoint => "unknownEndpoint",
            Self::InternalError => "internalError",
        }
    }
}

impl Localized for ErrorMessage {
    fn render(&self, locale: Locale) -> String {
        let sides = match self {
            Self::Generic => [
                "Der opstod en fejl.",
                "An error occurred.",
                "Kukkusoqarpoq.",
            ],
            Self::BadRequest => [
                "Ugyldig forespørgsel.",
                "Invalid request.",
                "Apeqquteqaat atorsinnaanngitsoq.",
            ],
            Self::NotSignedIn => [
                "Du skal være logget ind.",
                "You need to sign in.",
                "Isersimasussaavutit.",
            ],
            Self::InvalidCredentials => [
                "Forkert brugernavn eller adgangskode.",
                "Wrong username or password.",
                "Atuisup aqqa imaluunniit isissutissaq kukkuvoq.",
            ],
            Self::Forbidden => [
                "Du har ikke adgang til dette.",
                "You don't have access to this.",
                "Uunga isersinnaatitaanngilatit.",
            ],
            Self::BadCsrf => ["BAD CSRF", "BAD CSRF", "BAD CSRF"],
            Self::NotFound => ["Blev ikke fundet.", "Not found.", "Nassaarineqanngilaq."],
            Self::Conflict => ["Konflikt.", "Conflict.", "Aaqqiagiinngissut."],
            Self::Unprocessable => [
                "Ugyldige felter.",
                "Invalid fields.",
                "Immersugassat atorsinnaanngitsut.",
            ],
            Self::RateLimited => [
                "For mange forsøg. Prøv igen senere.",
                "Too many attempts. Try again later.",
                "Misiliinerit amerlavallaarput. Kingusinnerusukkut misileeqqikkina.",
            ],
            Self::BadGateway => [
                "En ekstern tjeneste svarede ikke.",
                "An external service didn't respond.",
                "Kiffartuussivik avataaneersoq akinngilaq.",
            ],
            Self::NotImplemented => [
                "Dette endpoint er ikke implementeret endnu.",
                "This endpoint hasn't been implemented yet.",
                "Naanera una suli pilersinneqanngilaq.",
            ],
            Self::UnknownEndpoint => [
                "Ukendt endpoint.",
                "Unknown endpoint.",
                "Naanera ilisimaneqanngitsoq.",
            ],
            Self::InternalError => [
                "Der opstod en serverfejl.",
                "A server error occurred.",
                "Serverimi kukkusoqarpoq.",
            ],
        };
        locale.pick(sides).to_owned()
    }
}
