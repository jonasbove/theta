//! A request its schema refuses, as a problem with per-field detail. Ported
//! from `fromIssues` in `backend/src/http/problems.ts`, and from the
//! sentences Zod writes for each kind of issue: `zod/v4/locales/da.js` and
//! `en.js` (Zod 4.6.7), which `backend/src/config.ts` installs. Zod ships no
//! Greenlandic, so a Greenlandic request reads the Danish ones.
//!
//! The original's schemas are Zod's and Rust has no Zod: whatever validates a
//! request here says what is wrong as an [`Issue`], and this module says it
//! in the words the original would. A sentence the schema wrote itself
//! (`.min(1, "…")`) is given with [`FieldIssue::with_message`] and is sent as it
//! is.

use super::{Problem, ProblemDetail, ProblemField};
use crate::locale::{Locale, Localized};
use crate::messages;

/// Which part of the request the schema refused (`validationContext`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// A malformed path parameter is `400 badRequest`: a wrong id type is
    /// malformed, not semantically rejected.
    Params,
    /// An unknown key here is §1.4's `400 unknownParameter`, and the message
    /// names it; anything else is `400 badRequest`.
    Querystring,
    /// Refused headers are `400 badRequest` too. No route of the original's
    /// validates its headers today; the mapping has the arm.
    Headers,
    /// Everything on a body is `422 validationFailed`.
    Body,
}

/// What arrived where something else was expected: `util.parsedType(input)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Received {
    /// The key was not there.
    Undefined,
    Null,
    String,
    Number,
    Boolean,
    Array,
    Object,
    /// What a coerced number becomes when the text is not one.
    Nan,
    Infinity,
    NegativeInfinity,
    /// Anything else, by the name JavaScript gives it (`bigint`, `Date`).
    Other(String),
}

impl Received {
    /// The type of a JSON value; `None` is a key that was not sent.
    pub fn of(value: Option<&serde_json::Value>) -> Self {
        use serde_json::Value;
        match value {
            None => Self::Undefined,
            Some(Value::Null) => Self::Null,
            Some(Value::String(_)) => Self::String,
            Some(Value::Number(_)) => Self::Number,
            Some(Value::Bool(_)) => Self::Boolean,
            Some(Value::Array(_)) => Self::Array,
            Some(Value::Object(_)) => Self::Object,
        }
    }

    fn type_name(&self) -> &str {
        match self {
            Self::Undefined => "undefined",
            Self::Null => "null",
            Self::String => "string",
            Self::Number | Self::Infinity | Self::NegativeInfinity => "number",
            Self::Boolean => "boolean",
            Self::Array => "array",
            Self::Object => "object",
            Self::Nan => "nan",
            Self::Other(name) => name,
        }
    }
}

/// A value a schema names in a message: `util.stringifyPrimitive`.
#[derive(Clone, Debug, PartialEq)]
pub enum Primitive {
    String(String),
    Number(f64),
    Bool(bool),
    Null,
    Undefined,
    /// The digits of a bigint.
    BigInt(String),
}

impl Primitive {
    /// `stringifyPrimitive`: a string in quotes (not escaped), a bigint with
    /// its `n`.
    fn quoted(&self) -> String {
        match self {
            Self::String(text) => format!("\"{text}\""),
            Self::BigInt(digits) => format!("{digits}n"),
            _ => self.plain(),
        }
    }

    /// `${value}`.
    fn plain(&self) -> String {
        match self {
            Self::String(text) => text.clone(),
            Self::Number(n) => js_number(*n),
            Self::Bool(b) => b.to_string(),
            Self::Null => "null".to_owned(),
            Self::Undefined => "undefined".to_owned(),
            Self::BigInt(digits) => digits.clone(),
        }
    }
}

/// `util.joinValues`.
fn join_values(values: &[Primitive], separator: &str) -> String {
    values
        .iter()
        .map(Primitive::quoted)
        .collect::<Vec<_>>()
        .join(separator)
}

/// What a string had to look like.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Format {
    StartsWith(String),
    EndsWith(String),
    Includes(String),
    /// The pattern as JavaScript prints it: `/^[a-z]+$/`.
    Regex(String),
    /// A named format: `email`, `url`, `uuid`, `datetime`, … (Zod's names).
    Named(String),
}

/// Why no member of a union took the value.
#[derive(Clone, Debug, PartialEq)]
pub enum Union {
    NoMatch,
    /// A discriminated union, and the discriminator is none of these.
    Discriminator(Vec<Primitive>),
    /// An exclusive union (`z.xor`) and more than one member matched.
    MoreThanOneMatched,
}

/// One thing a schema refused: a Zod issue, as far as its message reads it.
/// `origin` and `expected` are Zod's type names (`string`, `number`, `int`,
/// `array`, …).
#[derive(Clone, Debug, PartialEq)]
pub enum Issue {
    InvalidType {
        expected: String,
        received: Received,
    },
    /// Not the literal, or not one of the enum's values.
    InvalidValue {
        values: Vec<Primitive>,
    },
    TooBig {
        origin: String,
        maximum: f64,
        inclusive: bool,
        /// `.length(n)`: English says "exactly".
        exact: bool,
    },
    TooSmall {
        origin: String,
        minimum: f64,
        inclusive: bool,
        exact: bool,
    },
    InvalidFormat(Format),
    NotMultipleOf {
        divisor: f64,
    },
    /// Keys a strict object does not have. As a field it is
    /// `unknownParameter`; on the query string it is the whole problem.
    UnrecognizedKeys {
        keys: Vec<String>,
    },
    InvalidKey {
        origin: String,
    },
    InvalidUnion(Union),
    InvalidElement {
        origin: String,
    },
    /// A refinement that said no without a sentence, and any issue Zod's
    /// messages have no branch for.
    Custom,
}

impl Localized for Issue {
    fn render(&self, locale: Locale) -> String {
        match locale {
            Locale::En => self.english(),
            // config.ts: "Zod ships no Greenlandic, so a request in
            // Greenlandic gets the Danish ones".
            Locale::Da | Locale::Kl => self.danish(),
        }
    }
}

/// `TypeDictionary` in da.js.
fn danish_type(name: &str) -> &str {
    match name {
        "nan" => "NaN",
        "string" => "streng",
        "number" => "tal",
        "boolean" => "boolean",
        "array" => "liste",
        "object" => "objekt",
        "set" => "sæt",
        "file" => "fil",
        other => other,
    }
}

/// `Sizable` in da.js: `(verb, unit)`.
fn danish_sizing(origin: &str) -> Option<(&'static str, &'static str)> {
    match origin {
        "string" => Some(("havde", "tegn")),
        "file" => Some(("havde", "bytes")),
        "array" | "set" | "map" => Some(("indeholdt", "elementer")),
        _ => None,
    }
}

/// `Sizable` in en.js: the unit (the verb is always "to have").
fn english_unit(origin: &str) -> Option<&'static str> {
    match origin {
        "string" => Some("characters"),
        "file" => Some("bytes"),
        "array" | "set" => Some("items"),
        "map" => Some("entries"),
        _ => None,
    }
}

/// `FormatDictionary`: `[da, en]`. A format neither names is printed raw.
fn format_name(format: &str) -> Option<[&'static str; 2]> {
    Some(match format {
        "regex" | "template_literal" => ["input", "input"],
        "email" => ["e-mailadresse", "email address"],
        "url" => ["URL", "URL"],
        "emoji" => ["emoji", "emoji"],
        "uuid" => ["UUID", "UUID"],
        "uuidv4" => ["UUIDv4", "UUIDv4"],
        "uuidv6" => ["UUIDv6", "UUIDv6"],
        "nanoid" => ["nanoid", "nanoid"],
        "guid" => ["GUID", "GUID"],
        "cuid" => ["cuid", "cuid"],
        "cuid2" => ["cuid2", "cuid2"],
        "ulid" => ["ULID", "ULID"],
        "xid" => ["XID", "XID"],
        "ksuid" => ["KSUID", "KSUID"],
        "datetime" => ["ISO dato- og klokkeslæt", "ISO datetime"],
        "date" => ["ISO-dato", "ISO date"],
        "time" => ["ISO-klokkeslæt", "ISO time"],
        "duration" => ["ISO-varighed", "ISO duration"],
        "ipv4" => ["IPv4-adresse", "IPv4 address"],
        "ipv6" => ["IPv6-adresse", "IPv6 address"],
        "mac" => ["MAC-adresse", "MAC address"],
        "cidrv4" => ["IPv4-spektrum", "IPv4 range"],
        "cidrv6" => ["IPv6-spektrum", "IPv6 range"],
        "base64" => ["base64-kodet streng", "base64-encoded string"],
        "base64url" => ["base64url-kodet streng", "base64url-encoded string"],
        "json_string" => ["JSON-streng", "JSON string"],
        "e164" => ["E.164-nummer", "E.164 number"],
        "credit_card" => ["kreditkortnummer", "credit card number"],
        "currency_code" => ["valutakode", "currency code"],
        "iban" => ["IBAN", "IBAN"],
        "jwt" => ["JWT", "JWT"],
        _ => return None,
    })
}

impl Issue {
    /// `zod/v4/locales/da.js`.
    fn danish(&self) -> String {
        match self {
            Self::InvalidType { expected, received } => {
                let received = danish_type(received.type_name());
                if expected.starts_with(|c: char| c.is_ascii_uppercase()) {
                    format!("Ugyldigt input: forventede instanceof {expected}, fik {received}")
                } else {
                    let expected = danish_type(expected);
                    format!("Ugyldigt input: forventede {expected}, fik {received}")
                }
            }
            Self::InvalidValue { values } => match values.as_slice() {
                [only] => format!("Ugyldig værdi: forventede {}", only.quoted()),
                _ => format!(
                    "Ugyldigt valg: forventede en af følgende {}",
                    join_values(values, "|")
                ),
            },
            Self::TooBig {
                origin,
                maximum,
                inclusive,
                ..
            } => danish_size(
                "For stor",
                origin,
                if *inclusive { "<=" } else { "<" },
                *maximum,
            ),
            Self::TooSmall {
                origin,
                minimum,
                inclusive,
                ..
            } => danish_size(
                "For lille",
                origin,
                if *inclusive { ">=" } else { ">" },
                *minimum,
            ),
            Self::InvalidFormat(format) => match format {
                Format::StartsWith(prefix) => {
                    format!("Ugyldig streng: skal starte med \"{prefix}\"")
                }
                Format::EndsWith(suffix) => format!("Ugyldig streng: skal ende med \"{suffix}\""),
                Format::Includes(part) => format!("Ugyldig streng: skal indeholde \"{part}\""),
                Format::Regex(pattern) => {
                    format!("Ugyldig streng: skal matche mønsteret {pattern}")
                }
                Format::Named(name) => {
                    format!(
                        "Ugyldig {}",
                        format_name(name).map_or(name.as_str(), |n| n[0])
                    )
                }
            },
            Self::NotMultipleOf { divisor } => {
                format!(
                    "Ugyldigt tal: skal være deleligt med {}",
                    js_number(*divisor)
                )
            }
            Self::UnrecognizedKeys { keys } => format!(
                "{}: {}",
                if keys.len() > 1 {
                    "Ukendte nøgler"
                } else {
                    "Ukendt nøgle"
                },
                join_keys(keys)
            ),
            Self::InvalidKey { origin } => format!("Ugyldig nøgle i {origin}"),
            Self::InvalidUnion(_) => {
                "Ugyldigt input: matcher ingen af de tilladte typer".to_owned()
            }
            Self::InvalidElement { origin } => format!("Ugyldig værdi i {origin}"),
            Self::Custom => "Ugyldigt input".to_owned(),
        }
    }

    /// `zod/v4/locales/en.js`.
    fn english(&self) -> String {
        match self {
            Self::InvalidType { expected, received } => {
                let expected = if expected == "nan" { "NaN" } else { expected };
                let received = match received {
                    Received::Nan => "NaN",
                    Received::Infinity => "Infinity",
                    Received::NegativeInfinity => "-Infinity",
                    other => other.type_name(),
                };
                format!("Invalid input: expected {expected}, received {received}")
            }
            Self::InvalidValue { values } => match values.as_slice() {
                [only] => format!("Invalid input: expected {}", only.quoted()),
                _ => format!(
                    "Invalid option: expected one of {}",
                    join_values(values, "|")
                ),
            },
            Self::TooBig {
                origin,
                maximum,
                inclusive,
                exact,
            } => english_size(
                "Too big",
                origin,
                *exact,
                if *inclusive { "<=" } else { "<" },
                *maximum,
            ),
            Self::TooSmall {
                origin,
                minimum,
                inclusive,
                exact,
            } => english_size(
                "Too small",
                origin,
                *exact,
                if *inclusive { ">=" } else { ">" },
                *minimum,
            ),
            Self::InvalidFormat(format) => match format {
                Format::StartsWith(prefix) => {
                    format!("Invalid string: must start with \"{prefix}\"")
                }
                Format::EndsWith(suffix) => format!("Invalid string: must end with \"{suffix}\""),
                Format::Includes(part) => format!("Invalid string: must include \"{part}\""),
                Format::Regex(pattern) => format!("Invalid string: must match pattern {pattern}"),
                Format::Named(name) => {
                    format!(
                        "Invalid {}",
                        format_name(name).map_or(name.as_str(), |n| n[1])
                    )
                }
            },
            Self::NotMultipleOf { divisor } => {
                format!(
                    "Invalid number: must be a multiple of {}",
                    js_number(*divisor)
                )
            }
            Self::UnrecognizedKeys { keys } => format!(
                "Unrecognized key{}: {}",
                if keys.len() > 1 { "s" } else { "" },
                join_keys(keys)
            ),
            Self::InvalidKey { origin } => format!("Invalid key in {origin}"),
            Self::InvalidUnion(Union::Discriminator(options)) if !options.is_empty() => format!(
                "Invalid discriminator value. Expected {}",
                options
                    .iter()
                    .map(|option| format!("'{}'", option.plain()))
                    .collect::<Vec<_>>()
                    .join(" | ")
            ),
            Self::InvalidUnion(Union::MoreThanOneMatched) => {
                "Invalid input: more than one option matched".to_owned()
            }
            Self::InvalidUnion(_) | Self::Custom => "Invalid input".to_owned(),
            Self::InvalidElement { origin } => format!("Invalid value in {origin}"),
        }
    }
}

fn danish_size(lead: &str, origin: &str, adjective: &str, bound: f64) -> String {
    let bound = js_number(bound);
    let name = danish_type(origin);
    match danish_sizing(origin) {
        Some((verb, unit)) => {
            format!("{lead}: forventede {name} {verb} {adjective} {bound} {unit}")
        }
        None => format!("{lead}: forventede {name} havde {adjective} {bound}"),
    }
}

fn english_size(lead: &str, origin: &str, exact: bool, adjective: &str, bound: f64) -> String {
    let adjective = if exact { "exactly " } else { adjective };
    let bound = js_number(bound);
    match english_unit(origin) {
        Some(unit) => format!("{lead}: expected {origin} to have {adjective}{bound} {unit}"),
        None => format!("{lead}: expected {origin} to be {adjective}{bound}"),
    }
}

/// `joinValues(keys, ", ")`: each key in quotes.
fn join_keys(keys: &[String]) -> String {
    keys.iter()
        .map(|key| format!("\"{key}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `Number.prototype.toString()`: what a bound or a divisor prints as.
fn js_number(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_owned();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    if n == 0.0 {
        return "0".to_owned();
    }
    // Both print the shortest digits that read back as the same double;
    // JavaScript switches to an exponent outside this range, and signs it.
    if (1e-6..1e21).contains(&n.abs()) {
        return format!("{n}");
    }
    let scientific = format!("{n:e}");
    match scientific.split_once('e') {
        Some((mantissa, exponent)) if !exponent.starts_with('-') => {
            format!("{mantissa}e+{exponent}")
        }
        _ => scientific,
    }
}

/// One refused field: where it is, what was wrong with it, and the sentence
/// the schema wrote for it if it wrote one.
#[derive(Debug)]
pub struct FieldIssue {
    path: String,
    issue: Issue,
    message: Option<Box<dyn Localized>>,
}

impl FieldIssue {
    /// An issue of a REQUEST's schema (`issuesFromFastify`), at the keys and
    /// indexes that lead to it: `["attachments", "1", "uploadId"]` is
    /// `attachments.1.uploadId`, and none at all is the root, `""`.
    ///
    /// The original rebuilds the path from the validator's `/a/b` form, so
    /// an empty key vanishes from it and a key with a slash in it becomes
    /// two segments. That is kept: it is what a client is sent.
    pub fn in_request<S: AsRef<str>>(path: &[S], issue: Issue) -> Self {
        let dotted = path
            .iter()
            .flat_map(|segment| segment.as_ref().split('/'))
            .filter(|segment| !segment.is_empty())
            .collect::<Vec<_>>()
            .join(".");
        Self::new(dotted, issue)
    }

    /// An issue found by hand (`issuesFromZod`: a repository or a helper
    /// parsing on its own), at a path that is already dotted and is sent as
    /// it is.
    pub fn new(path: impl Into<String>, issue: Issue) -> Self {
        Self {
            path: path.into(),
            issue,
            message: None,
        }
    }

    /// The schema's own sentence, sent instead of Zod's.
    #[must_use]
    pub fn with_message(mut self, message: impl Localized + 'static) -> Self {
        self.message = Some(Box::new(message));
        self
    }

    pub(super) fn path(&self) -> &str {
        &self.path
    }

    /// The sentence this field is refused with.
    pub(super) fn into_message(self) -> Box<dyn Localized> {
        self.message.unwrap_or_else(|| Box::new(self.issue))
    }
}

/// `unknownParameter`, naming the offending keys.
#[derive(Debug)]
struct UnknownParameterNamed(String);

impl Localized for UnknownParameterNamed {
    fn render(&self, locale: Locale) -> String {
        messages::problems::unknown_parameter_named(&self.0, locale)
    }
}

/// `invalidValue`: a refused field that arrived with no sentence at all.
/// The original falls back to it for a validation entry without a message;
/// an [`Issue`] always has one, so nothing here raises it. It is in the
/// catalogue's table and is kept with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidValue;

impl Localized for InvalidValue {
    fn render(&self, locale: Locale) -> String {
        locale.pick(messages::problems::INVALID_VALUE).to_owned()
    }
}

impl ProblemDetail {
    /// `fromIssues`: a validation failure as a problem with per-field detail.
    pub fn from_issues(part: Part, issues: Vec<FieldIssue>) -> Self {
        // The first such issue names the parameter; an issue that names no
        // key at all leaves the code's own sentence.
        let unknown_keys = issues.iter().find_map(|field| match &field.issue {
            Issue::UnrecognizedKeys { keys } => {
                Some((!keys.is_empty()).then(|| UnknownParameterNamed(keys.join(", "))))
            }
            _ => None,
        });
        let fields = issues
            .into_iter()
            .map(|field| {
                let code = match field.issue {
                    Issue::UnrecognizedKeys { .. } => Problem::UnknownParameter,
                    _ => Problem::ValidationFailed,
                };
                ProblemField {
                    path: field.path.clone(),
                    code,
                    message: Some(field.into_message()),
                }
            })
            .collect();
        match (part, unknown_keys) {
            (Part::Querystring, Some(named)) => {
                let detail = Problem::UnknownParameter.detail().with_fields(fields);
                match named {
                    // A 400 that does not say which parameter is a 400
                    // nobody can act on.
                    Some(named) => detail.with_message(named),
                    None => detail,
                }
            }
            (Part::Params | Part::Querystring | Part::Headers, _) => {
                Problem::BadRequest.detail().with_fields(fields)
            }
            (Part::Body, _) => Problem::ValidationFailed.detail().with_fields(fields),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_print_as_javascript_prints_them() {
        for (n, text) in [
            (255.0, "255"),
            (-2.5, "-2.5"),
            (0.0, "0"),
            (-0.0, "0"),
            (9_007_199_254_740_991.0, "9007199254740991"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (1.5e21, "1.5e+21"),
            (0.000_001, "0.000001"),
            (1e-7, "1e-7"),
            (f64::NAN, "NaN"),
            (f64::NEG_INFINITY, "-Infinity"),
        ] {
            assert_eq!(js_number(n), text);
        }
    }

    #[test]
    fn the_type_of_a_json_value() {
        let value = serde_json::json!({ "n": 1, "list": [], "none": null });
        assert_eq!(Received::of(value.get("n")), Received::Number);
        assert_eq!(Received::of(value.get("list")), Received::Array);
        assert_eq!(Received::of(value.get("none")), Received::Null);
        assert_eq!(Received::of(value.get("missing")), Received::Undefined);
        assert_eq!(Received::of(Some(&value)), Received::Object);
    }
}
