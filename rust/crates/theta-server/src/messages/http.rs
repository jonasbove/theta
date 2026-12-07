//! The request-level guards' sentences: headers, NUL bytes, rate limits.
//! Ported from `backend/src/messages/http.ts`.

use crate::locale::{Locale, Localized, kl_num};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpMessage {
    ClientHeaderMissing,
    UnknownOrigin,
    IdempotencyKeyMissing,
    IdempotencyKeyLength { min: u64, max: u64 },
    NulByte,
    TooManyRequests { seconds: u64 },
    TooManyAttempts { seconds: u64 },
}

impl HttpMessage {
    /// Every key of the original's table.
    pub const KEYS: [&'static str; 7] = [
        "clientHeaderMissing",
        "unknownOrigin",
        "idempotencyKeyMissing",
        "idempotencyKeyLength",
        "nulByte",
        "tooManyRequests",
        "tooManyAttempts",
    ];

    /// The key in the original's table.
    pub fn key(self) -> &'static str {
        match self {
            Self::ClientHeaderMissing => "clientHeaderMissing",
            Self::UnknownOrigin => "unknownOrigin",
            Self::IdempotencyKeyMissing => "idempotencyKeyMissing",
            Self::IdempotencyKeyLength { .. } => "idempotencyKeyLength",
            Self::NulByte => "nulByte",
            Self::TooManyRequests { .. } => "tooManyRequests",
            Self::TooManyAttempts { .. } => "tooManyAttempts",
        }
    }
}

impl Localized for HttpMessage {
    fn render(&self, locale: Locale) -> String {
        use Locale::{Da, En, Kl};
        let plain = |sides: [&'static str; 3]| locale.pick(sides).to_owned();
        match *self {
            Self::ClientHeaderMissing => plain([
                "Anmodningen mangler X-Theta-Client.",
                "The request is missing X-Theta-Client.",
                "Qinnuteqaat X-Theta-Client-imik amigaateqarpoq.",
            ]),
            Self::UnknownOrigin => plain([
                "Anmodningen kommer fra et ukendt sted.",
                "The request comes from an unknown origin.",
                "Apeqquteqaat sumiiffimmit ilisimaneqanngitsumit pivoq.",
            ]),
            Self::IdempotencyKeyMissing => plain([
                "Idempotency-Key mangler på denne anmodning.",
                "This request is missing an Idempotency-Key.",
                "Apeqquteqaat una Idempotency-Key-mik imaqanngilaq.",
            ]),
            Self::IdempotencyKeyLength { min, max } => match locale {
                Da => format!("Idempotency-Key skal være mellem {min} og {max} tegn."),
                En => format!("Idempotency-Key must be between {min} and {max} characters."),
                Kl => format!(
                    "Idempotency-Key minnerpaamik naqinnernik {min}-it aamma annerpaamik {max}-it akornanniissaaq imaqassaaq."
                ),
            },
            Self::NulByte => plain([
                "Ugyldige tegn i forespørgslen.",
                "The request contains invalid characters.",
                "Apeqquteqaat naqinnernik atorsinnaanngitsunik imaqarpoq.",
            ]),
            Self::TooManyRequests { seconds } => match locale {
                Da => format!("For mange forespørgsler. Prøv igen om {seconds} sekunder."),
                En => format!("Too many requests. Try again in {seconds} seconds."),
                Kl => format!(
                    "Qinnuteqaatit amerlavallaarput. Sekundit {} qaangiuppata misileeqqikkina.",
                    kl_num(seconds, "-t", "-it")
                ),
            },
            Self::TooManyAttempts { seconds } => match locale {
                Da => format!("For mange forsøg. Prøv igen om {seconds} sekunder."),
                En => format!("Too many attempts. Try again in {seconds} seconds."),
                Kl => format!(
                    "Misiliinerit amerlavallaarput. Sekundit {} qaangiuppata misileeqqikkina.",
                    kl_num(seconds, "-t", "-it")
                ),
            },
        }
    }
}
