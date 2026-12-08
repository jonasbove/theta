//! The committed OpenAPI document (`backend/openapi.json`), as far as the
//! port reads it: which parameters an operation accepts, which rule of
//! visibility it declares, and which statuses it documents.
//!
//! The document is generated from the original's Zod schemas and guarded by
//! `pnpm contract:check`, so reading it here is reading the original's own
//! declaration instead of restating it per route. It is compiled into the
//! binary: the front door must not depend on where it was started from.

use std::collections::BTreeSet;

use axum::http::Method;
use serde_json::Value;

use crate::Error;

const COMMITTED: &str = include_str!("../../../../backend/openapi.json");

pub struct Document {
    root: Value,
}

/// One operation of the document.
#[derive(Clone, Debug)]
pub struct Operation {
    pub method: Method,
    /// As the document keys it: no server prefix, `{name}` parameters.
    pub path: String,
    pub visibility: Visibility,
    /// Every status the operation documents a response for.
    pub documented: BTreeSet<u16>,
    pub path_params: Vec<Param>,
    pub query_params: Vec<Param>,
}

/// `x-theta-visibility`: the declaration `defineRoute` publishes for every
/// operation (`RouteVisibility` in `backend/src/http/define-route.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Public,
    ViewerScoped,
    Authenticated,
    Staff,
    Signed,
    GroupExists,
    GroupContent,
    GroupPeople,
}

impl Visibility {
    fn from_label(label: &str) -> Option<Self> {
        Some(match label {
            "public" => Self::Public,
            "viewerScoped" => Self::ViewerScoped,
            "authenticated" => Self::Authenticated,
            "staff" => Self::Staff,
            "signed" => Self::Signed,
            "group:exists" => Self::GroupExists,
            "group:content" => Self::GroupContent,
            "group:people" => Self::GroupPeople,
            _ => return None,
        })
    }

    /// The statuses this rule DENIES with, from `visibilityGuard` in
    /// define-route.ts: no session is 401, not staff is 403, a group the
    /// viewer may not read is the same 404 as a missing one, and a bad URL
    /// signature is a 404 from the handler.
    ///
    /// The READ denials only. A write is also refused with 403 by the
    /// verification write gate and by its handler (`group-scope.ts`); neither
    /// is in the declaration, so the first slice that wires a write adds them
    /// here before its contract cases can count.
    ///
    /// Every operation documents the same eleven error statuses, so "the
    /// statuses it documents" cannot say which of them a visibility test owes
    /// a case for; this can.
    pub fn denials(self) -> &'static [u16] {
        match self {
            Self::Public | Self::ViewerScoped => &[],
            Self::Authenticated => &[401],
            Self::Staff => &[401, 403],
            Self::Signed | Self::GroupExists | Self::GroupContent => &[404],
            Self::GroupPeople => &[401, 404],
        }
    }
}

/// A path or query parameter and the values its schema admits.
#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub required: bool,
    schema: Schema,
}

#[derive(Clone, Debug)]
enum Schema {
    Text {
        min_length: Option<u64>,
        max_length: Option<u64>,
        one_of: Option<Vec<String>>,
        /// `pattern: "^\\d*$"`, the one pattern read (`?folderId=`): ASCII
        /// digits or nothing. Any other pattern is [`Schema::Unread`].
        digits_only: bool,
    },
    Integer {
        min: Option<i64>,
        max: Option<i64>,
    },
    /// A keyword this module does not evaluate (`format`, a pattern other
    /// than [`DIGITS_ONLY`], a `$ref`, another type): no value is admitted,
    /// so the original answers.
    Unread,
}

impl Param {
    /// Whether the original's validation would let `value` through to its
    /// handler unchanged. Deliberately narrower than the schema where the
    /// original coerces: an integer must be written in plain decimal.
    pub fn admits(&self, value: &str) -> bool {
        match &self.schema {
            Schema::Text {
                min_length,
                max_length,
                one_of,
                digits_only,
            } => {
                // Zod counts UTF-16 code units.
                let length = value.encode_utf16().count() as u64;
                min_length.is_none_or(|min| length >= min)
                    && max_length.is_none_or(|max| length <= max)
                    && one_of
                        .as_ref()
                        .is_none_or(|values| values.iter().any(|v| v == value))
                    && (!digits_only || value.bytes().all(|b| b.is_ascii_digit()))
            }
            Schema::Integer { min, max } => {
                let digits = value.strip_prefix('-').unwrap_or(value);
                let plain = !digits.is_empty()
                    && digits.bytes().all(|b| b.is_ascii_digit())
                    && (digits == "0" || !digits.starts_with('0'))
                    && value != "-0";
                plain
                    && value.parse::<i64>().is_ok_and(|n| {
                        min.is_none_or(|min| n >= min) && max.is_none_or(|max| n <= max)
                    })
            }
            Schema::Unread => false,
        }
    }

    /// False when no value can be admitted because the schema is not read.
    pub fn is_read(&self) -> bool {
        !matches!(self.schema, Schema::Unread)
    }
}

/// A method as the document keys it under a path.
fn key(method: &Method) -> String {
    method.as_str().to_ascii_lowercase()
}

impl Document {
    pub fn committed() -> Result<Self, Error> {
        Self::parse(COMMITTED)
    }

    pub fn parse(text: &str) -> Result<Self, Error> {
        let root = serde_json::from_str(text)
            .map_err(|e| Error::Contract(format!("the OpenAPI document is not JSON: {e}")))?;
        Ok(Self { root })
    }

    /// The whole document, for a validator that resolves `#/components/…`.
    pub fn root(&self) -> &Value {
        &self.root
    }

    /// Where the operations are mounted on the same origin (`/api/v1`).
    pub fn prefix(&self) -> Result<&str, Error> {
        self.root["servers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|server| server["url"].as_str())
            .find(|url| url.starts_with('/'))
            .ok_or_else(|| {
                Error::Contract("the OpenAPI document names no same-origin server".into())
            })
    }

    /// The JSON pointer of an operation, for a `$ref` into the document.
    pub fn pointer(method: &Method, path: &str) -> String {
        format!(
            "#/paths/{}/{}",
            path.replace('~', "~0")
                .replace('/', "~1")
                .replace('{', "%7B")
                .replace('}', "%7D"),
            key(method)
        )
    }

    /// The literal segments the document has where `path` has a parameter:
    /// `/groups/near` beside `/groups/{ref}` gives `("ref", "near")`. The
    /// original's router prefers a literal segment to a parameter, so a
    /// request for one is another route's, whatever its method.
    pub fn literal_siblings(&self, path: &str) -> Vec<(String, String)> {
        let param = |segment: &str| {
            segment
                .strip_prefix('{')
                .and_then(|s| s.strip_suffix('}'))
                .map(str::to_owned)
        };
        let wanted: Vec<&str> = path.split('/').collect();
        let mut found = Vec::new();
        for other in self.root["paths"].as_object().into_iter().flatten() {
            let segments: Vec<&str> = other.0.split('/').collect();
            if segments.len() != wanted.len() || other.0 == path {
                continue;
            }
            let mut literals = Vec::new();
            let same_route = wanted.iter().zip(&segments).all(|(mine, theirs)| {
                match (param(mine), param(theirs)) {
                    (Some(name), None) => {
                        literals.push((name, (*theirs).to_owned()));
                        true
                    }
                    (Some(_), Some(_)) => true,
                    (None, _) => mine == theirs,
                }
            });
            if same_route {
                found.extend(literals);
            }
        }
        found.sort();
        found.dedup();
        found
    }

    pub fn operation(&self, method: &Method, path: &str) -> Result<Operation, Error> {
        let name = format!("{method} {path}");
        let bad = |what: &str| Error::Contract(format!("{name}: {what}"));
        let node = &self.root["paths"][path][key(method)];
        if !node.is_object() {
            return Err(bad("not an operation of the OpenAPI document"));
        }
        let visibility = node["x-theta-visibility"]
            .as_str()
            .and_then(Visibility::from_label)
            .ok_or_else(|| bad("no x-theta-visibility this port knows"))?;
        let documented = node["responses"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(status, _)| status.parse().ok())
            .collect();
        let (mut path_params, mut query_params) = (Vec::new(), Vec::new());
        for param in node["parameters"].as_array().into_iter().flatten() {
            let param = self.resolve(param);
            let name = param["name"]
                .as_str()
                .ok_or_else(|| bad("a parameter without a name"))?;
            let parsed = Param {
                name: name.to_owned(),
                required: param["required"].as_bool().unwrap_or(false),
                schema: Schema::read(self.resolve(&param["schema"])),
            };
            match param["in"].as_str() {
                Some("path") => path_params.push(parsed),
                Some("query") => query_params.push(parsed),
                // A header or cookie parameter would be validation the port
                // does not know about; none exists, and one must not slip by.
                other => return Err(bad(&format!("parameter {name} is in {other:?}"))),
            }
        }
        Ok(Operation {
            method: method.clone(),
            path: path.to_owned(),
            visibility,
            documented,
            path_params,
            query_params,
        })
    }

    /// Follow a local `$ref` (`#/components/…`), if `node` is one.
    fn resolve<'a>(&'a self, node: &'a Value) -> &'a Value {
        let mut node = node;
        for _ in 0..8 {
            let Some(pointer) = node["$ref"].as_str().and_then(|r| r.strip_prefix('#')) else {
                break;
            };
            match self.root.pointer(pointer) {
                Some(target) => node = target,
                None => break,
            }
        }
        node
    }
}

/// The one `pattern` this module evaluates: `^\d*$`, ASCII digits or the
/// empty string (JavaScript's `\d` without the `u` flag is `[0-9]`).
const DIGITS_ONLY: &str = r"^\d*$";

impl Schema {
    fn read(schema: &Value) -> Self {
        let Some(object) = schema.as_object() else {
            return Self::Unread;
        };
        // Keywords that say nothing about which values are valid.
        let annotation = |key: &str| {
            matches!(key, "description" | "default" | "example" | "deprecated")
                || key.starts_with("x-")
        };
        let known = |keys: &[&str]| {
            object
                .keys()
                .all(|key| key == "type" || keys.contains(&key.as_str()) || annotation(key))
        };
        match schema["type"].as_str() {
            Some("string") if known(&["minLength", "maxLength", "enum", "pattern"]) => {
                let digits_only = match object.get("pattern") {
                    None => false,
                    Some(pattern) if pattern.as_str() == Some(DIGITS_ONLY) => true,
                    Some(_) => return Self::Unread,
                };
                let one_of = match object.get("enum") {
                    None => None,
                    Some(values) => {
                        let Some(values) = values.as_array().and_then(|v| {
                            v.iter().map(|x| x.as_str().map(str::to_owned)).collect()
                        }) else {
                            return Self::Unread;
                        };
                        Some(values)
                    }
                };
                Self::Text {
                    min_length: schema["minLength"].as_u64(),
                    max_length: schema["maxLength"].as_u64(),
                    one_of,
                    digits_only,
                }
            }
            Some("integer") if known(&["minimum", "maximum", "exclusiveMinimum"]) => {
                let bound = |key: &str| match object.get(key) {
                    None => Some(None),
                    Some(value) => value.as_i64().map(Some),
                };
                let (Some(minimum), Some(max), Some(exclusive)) = (
                    bound("minimum"),
                    bound("maximum"),
                    bound("exclusiveMinimum"),
                ) else {
                    return Self::Unread;
                };
                let min = match (minimum, exclusive.map(|n| n.saturating_add(1))) {
                    (Some(a), Some(b)) => Some(a.max(b)),
                    (a, b) => a.or(b),
                };
                Self::Integer { min, max }
            }
            _ => Self::Unread,
        }
    }
}

impl Operation {
    /// `GET /groups/{ref}/documents/folders`: how its parity row names it.
    pub fn name(&self) -> String {
        format!("{} {}", self.method, self.path)
    }

    /// The statuses a contract test owes a case for: every success the
    /// operation documents, and every status its rule of visibility denies
    /// with.
    pub fn statuses_to_prove(&self) -> BTreeSet<u16> {
        self.documented
            .iter()
            .copied()
            .filter(|status| (200..300).contains(status))
            .chain(self.visibility.denials().iter().copied())
            .collect()
    }

    /// The statuses to prove that `answered` does not contain.
    pub fn unproven(&self, answered: &BTreeSet<u16>) -> Vec<u16> {
        self.statuses_to_prove()
            .difference(answered)
            .copied()
            .collect()
    }

    /// A `$ref` to the JSON schema of the `status` response, or `None` when
    /// the operation documents no JSON body for that status.
    pub fn response_schema_ref(&self, doc: &Document, status: u16) -> Option<String> {
        let pointer = format!(
            "{}/responses/{status}/content/application~1json/schema",
            Document::pointer(&self.method, &self.path)
        );
        doc.root["paths"][&self.path][key(&self.method)]["responses"][status.to_string()]["content"]
            ["application/json"]["schema"]
            .is_object()
            .then_some(pointer)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn doc() -> Document {
        Document::committed().unwrap()
    }

    #[test]
    fn the_folders_operation_as_the_document_declares_it() {
        let doc = doc();
        assert_eq!(doc.prefix().unwrap(), "/api/v1");
        let op = doc
            .operation(&Method::GET, "/groups/{ref}/documents/folders")
            .unwrap();
        assert_eq!(op.name(), "GET /groups/{ref}/documents/folders");
        assert_eq!(op.visibility, Visibility::GroupContent);
        assert!(op.query_params.is_empty());
        assert_eq!(op.path_params.len(), 1);
        let group = &op.path_params[0];
        assert_eq!((group.name.as_str(), group.required), ("ref", true));
        assert!(group.admits("a") && group.admits("760154783278244"));
        assert!(!group.admits(""), "minLength 1");
        assert_eq!(
            op.statuses_to_prove().into_iter().collect::<Vec<_>>(),
            [200, 404]
        );
    }

    #[test]
    fn what_is_not_in_the_document_is_an_error() {
        let doc = doc();
        assert!(doc.operation(&Method::GET, "/no/such/route").is_err());
        assert!(
            doc.operation(&Method::PUT, "/groups/{ref}/documents/folders")
                .is_err()
        );
        assert!(Document::parse("not json").is_err());
    }

    /// Every operation of the document reads without an error, so the next
    /// slice does not find out at wiring time that its rule or a parameter
    /// location is unknown here.
    #[test]
    fn every_operation_reads() {
        let doc = doc();
        let mut count = 0;
        for (path, methods) in doc.root()["paths"].as_object().unwrap() {
            for method in methods.as_object().unwrap().keys() {
                let method = Method::from_bytes(method.to_ascii_uppercase().as_bytes()).unwrap();
                let op = doc.operation(&method, path).unwrap();
                assert!(
                    op.statuses_to_prove()
                        .iter()
                        .any(|s| (200..300).contains(s)),
                    "{}",
                    op.name()
                );
                count += 1;
            }
        }
        assert!(count > 300, "{count} operations");
    }

    #[test]
    fn query_values_the_schema_admits() {
        let doc = doc();
        let op = doc.operation(&Method::GET, "/groups").unwrap();
        let param = |name: &str| op.query_params.iter().find(|p| p.name == name).unwrap();
        // {"type":"string","minLength":1,"maxLength":100}
        assert!(param("q").admits("have"));
        assert!(!param("q").admits(""));
        assert!(!param("q").admits(&"a".repeat(101)));
        // an enum
        assert!(param("sort").admits("newest"));
        assert!(!param("sort").admits("oldest"));
        // {"type":"integer","minimum":1,"maximum":100}, in plain decimal only
        assert!(param("limit").admits("1") && param("limit").admits("100"));
        for refused in ["0", "101", "", "1e1", "+5", "05", " 5", "5.0", "-0"] {
            assert!(!param("limit").admits(refused), "{refused:?}");
        }
        assert!(!param("limit").required);
    }

    #[test]
    fn the_digits_pattern_is_read() {
        let doc = doc();
        // {"type":"string","pattern":"^\\d*$"}
        let op = doc
            .operation(&Method::GET, "/groups/{ref}/documents")
            .unwrap();
        let folder = op
            .query_params
            .iter()
            .find(|p| p.name == "folderId")
            .unwrap();
        assert!(folder.is_read());
        for admitted in ["", "1", "007", "99999999999999999999"] {
            assert!(folder.admits(admitted), "{admitted:?}");
        }
        for refused in [" 1", "1 ", "-1", "1e3", "a", "١"] {
            assert!(!folder.admits(refused), "{refused:?}");
        }
    }

    #[test]
    fn a_schema_this_module_cannot_evaluate_admits_nothing() {
        let doc = doc();
        let other = Param {
            name: "x".into(),
            required: false,
            schema: Schema::read(&serde_json::json!({"type": "string", "pattern": "^[a-z]+$"})),
        };
        assert!(!other.is_read() && !other.admits("abc"));
        // a `$ref` to an enum in components resolves and is read
        let op = doc
            .operation(&Method::GET, "/groups/{ref}/audience-preview")
            .unwrap();
        let audience = op
            .query_params
            .iter()
            .find(|p| p.name == "audience")
            .unwrap();
        assert!(audience.is_read(), "{audience:?}");
    }

    #[test]
    fn an_exclusive_minimum_is_a_minimum_one_higher() {
        let schema = Schema::read(&serde_json::json!(
            {"type": "integer", "exclusiveMinimum": 0, "maximum": 9007199254740991i64}
        ));
        let id = Param {
            name: "id".into(),
            required: true,
            schema,
        };
        assert!(id.admits("1") && id.admits("9007199254740991"));
        assert!(!id.admits("0") && !id.admits("9007199254740992") && !id.admits("-1"));
    }

    #[test]
    fn what_each_rule_denies_with() {
        assert_eq!(Visibility::Public.denials(), [0u16; 0]);
        assert_eq!(Visibility::Authenticated.denials(), [401]);
        assert_eq!(Visibility::Staff.denials(), [401, 403]);
        assert_eq!(Visibility::GroupContent.denials(), [404]);
        assert_eq!(Visibility::GroupPeople.denials(), [401, 404]);
    }

    #[test]
    fn an_operation_nobody_exercised_has_everything_left_to_prove() {
        let op = doc()
            .operation(&Method::GET, "/groups/{ref}/documents/folders")
            .unwrap();
        assert_eq!(op.unproven(&BTreeSet::new()), [200, 404]);
        assert_eq!(op.unproven(&BTreeSet::from([200])), [404]);
        assert!(op.unproven(&BTreeSet::from([200, 404])).is_empty());
    }
}
