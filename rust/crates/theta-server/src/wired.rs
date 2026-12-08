//! THE WIRED ROUTES, declared once.
//!
//! A wired route is one row of [`WIRED`]: the operation it answers, by the
//! method and path the OpenAPI document keys it with, whether its session may
//! come from the session cache, and its handler. Everything else is derived:
//!
//!   - which requests the route leaves to the original ([`Route::accept`]):
//!     the path and query parameters the DOCUMENT declares for the operation
//!     say what the handler may be given, and a handful of rules that hold for
//!     every route say what the original's router and hooks answer before any
//!     handler runs;
//!   - the contract test (`responses_match_the_openapi_contract`), which
//!     walks this table and fails for an operation without cases for every
//!     status it has to prove.
//!
//! Where the rules come from in the original: `defineRoute` validates the
//! query with the route's schema, or a strict empty object when it has none
//! (`NO_QUERY` in `backend/src/http/define-route.ts`), and the params with
//! theirs; both schemas are what the document publishes. The rules for every
//! route are find-my-way's (`maxParamLength`, its decoding), the legacy-id
//! shim's (`backend/src/http/legacy-ids.ts`) and CORS's
//! (`backend/src/server.ts`).
//!
//! The front door still has to be told which paths to route here
//! (`rust-anything app wire`, which writes `rust/app/rust-anything.json` and
//! `units/mod.rs`); a test in `rust/app` fails when that list and this table
//! disagree and prints the command.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

use axum::http::{HeaderMap, Method, Uri, header};
use axum::response::Response;

use crate::openapi::{Document, Operation, Param};
use crate::request::{self, Caller, Incoming};
use crate::session::Freshness;
use crate::{
    AppState, Error, discovery, documents, group_rules, groups, me, meta, places, sessions,
};
use std::net::IpAddr;

/// One wired route, as its author writes it.
pub struct Wired {
    pub method: Method,
    /// The operation's path in `backend/openapi.json` (no `/api/v1`).
    pub path: &'static str,
    /// May the session be answered from the session cache? `Fresh` for a
    /// route the original declares `freshSession` (`GET /me`).
    pub freshness: Freshness,
    pub handler: Handler,
}

/// A handler is given the caller `request::answer` let in: the session is
/// resolved and the request counted before it runs.
pub type Handler = for<'a> fn(
    &'a AppState,
    &'a Call<'a>,
    Caller,
) -> Pin<Box<dyn Future<Output = Answer> + Send + 'a>>;

/// A handler's `Err` is not a 500: the front door sends the request to the
/// original (see [`crate::Error`]).
pub type Answer = Result<Response, Error>;

/// THE DECLARATIONS. Adding a wired route is one row here plus its handler.
pub static WIRED: &[Wired] = &[
    Wired {
        method: Method::GET,
        path: "/groups/{ref}/documents/folders",
        freshness: Freshness::MayBeCached,
        handler: |state, call, caller| {
            Box::pin(documents::get_folders(state, caller, call.path("ref")))
        },
    },
    Wired {
        method: Method::GET,
        path: "/groups/{ref}/rules",
        freshness: Freshness::MayBeCached,
        handler: |state, call, caller| {
            Box::pin(group_rules::get_rules(
                state,
                caller,
                call.path("ref"),
                call.query("limit"),
                call.query("cursor"),
            ))
        },
    },
    Wired {
        method: Method::GET,
        path: "/groups/{ref}",
        freshness: Freshness::MayBeCached,
        handler: |state, call, caller| {
            Box::pin(groups::shell::get_group(state, caller, call.path("ref")))
        },
    },
    Wired {
        method: Method::GET,
        path: "/group-count",
        freshness: Freshness::MayBeCached,
        handler: |state, call, caller| {
            Box::pin(discovery::get_group_count(
                state,
                caller,
                call.query("q"),
                call.query("parent"),
                // The schema admits one value, `true`: present is on.
                call.query("public").is_some(),
            ))
        },
    },
    Wired {
        method: Method::GET,
        path: "/places/areas/{token}/shape",
        freshness: Freshness::MayBeCached,
        handler: |_state, call, caller| Box::pin(places::get_shape(caller, call.path("token"))),
    },
    Wired {
        method: Method::GET,
        path: "/me",
        // `freshSession`: verification shows the moment MitID is done.
        freshness: Freshness::Fresh,
        handler: |state, call, caller| Box::pin(me::get_me(state, caller, call.query("ifChanged"))),
    },
    Wired {
        method: Method::GET,
        path: "/meta",
        freshness: Freshness::MayBeCached,
        handler: |state, _call, caller| Box::pin(meta::get_meta(state, caller)),
    },
    Wired {
        method: Method::GET,
        path: "/sessions",
        freshness: Freshness::MayBeCached,
        handler: |state, call, caller| {
            Box::pin(sessions::get_sessions(
                state,
                caller,
                call.query("cursor"),
                call.query("limit"),
            ))
        },
    },
];

/// The path parameters whose OLD ids the port translates itself, as
/// `(the segment before it, its name)`: `PARAM_ENTITIES` in
/// `backend/src/http/legacy-ids.ts`, as far as it is ported. A group's
/// `{ref}` is rewritten by `groups::open`, which every group-scoped handler
/// goes through. Any other parameter with a 1 to 14 digit value still goes to
/// the original.
const LEGACY_IDS_TRANSLATED_HERE: [(&str, &str); 1] = [("groups", "ref")];

/// The routes the original declares `freshSession` (`defineRoute` in
/// `backend/src/http/define-route.ts`; today `GET /me`,
/// `backend/src/routes/v1/session.ts`): their answer must show a revocation
/// or a verification at once. The document does not publish the flag, so it
/// is kept here, and [`Table::new`] refuses such a route declared otherwise.
const FRESH_SESSION: [(&Method, &str); 1] = [(&Method::GET, "/me")];

/// A request a wired route accepted: only parameters the operation declares,
/// with values its schemas admit.
pub struct Call<'a> {
    pub headers: &'a HeaderMap,
    /// The request path, without its query: what the limiter's buckets are
    /// told apart by.
    request_path: String,
    path: HashMap<String, String>,
    query: HashMap<String, String>,
}

impl Call<'_> {
    /// A path parameter the operation declares; the table does not build
    /// unless the route's `{names}` are the document's. Empty for any other
    /// name, which no accepted value is: a handler that asks for a name its
    /// operation does not have sees no match, not somebody else's value.
    pub fn path(&self, name: &str) -> &str {
        self.path.get(name).map(String::as_str).unwrap_or_default()
    }

    /// A query parameter the request carried.
    pub fn query(&self, name: &str) -> Option<&str> {
        self.query.get(name).map(String::as_str)
    }
}

/// The declarations joined with the document.
pub struct Table {
    routes: Vec<Route>,
}

pub struct Route {
    operation: Operation,
    /// The route as the front door is wired with it: prefix and path.
    template: String,
    freshness: Freshness,
    /// `(parameter, value)`: a value that is a literal route of the original
    /// (`/groups/near` beside `/groups/{ref}`).
    literal_siblings: Vec<(String, String)>,
    /// The parameters whose old ids the handler translates.
    legacy_ids_translated: Vec<String>,
    handler: Handler,
}

impl Table {
    /// [`WIRED`] against the committed document. The data files a wired
    /// handler compiles in are parsed here too, at startup, so a broken one
    /// stops the front door (`port::init`) instead of every request to its
    /// route falling back unnoticed.
    pub fn committed() -> Result<Self, Error> {
        places::Areas::committed()?;
        Self::new(&Document::committed()?, WIRED)
    }

    /// Refuses a declaration the document does not back: an operation that is
    /// not in it, one declared twice, or a path parameter or REQUIRED query
    /// parameter whose schema this port cannot evaluate (the route could
    /// then never answer).
    pub fn new(doc: &Document, wired: &[Wired]) -> Result<Self, Error> {
        let prefix = doc.prefix()?;
        let mut routes: Vec<Route> = Vec::new();
        for declared in wired {
            let operation = doc.operation(&declared.method, declared.path)?;
            let name = operation.name();
            if routes.iter().any(|r| r.operation.name() == name) {
                return Err(Error::Contract(format!("{name}: declared twice")));
            }
            if FRESH_SESSION.contains(&(&declared.method, declared.path))
                && declared.freshness != Freshness::Fresh
            {
                return Err(Error::Contract(format!(
                    "{name}: the original never answers this route from the session cache (`freshSession`); declare it `Freshness::Fresh`"
                )));
            }
            let mut in_path: Vec<&str> = declared
                .path
                .split('/')
                .filter_map(|s| s.strip_prefix('{')?.strip_suffix('}'))
                .collect();
            let mut in_doc: Vec<&str> = operation
                .path_params
                .iter()
                .map(|p| p.name.as_str())
                .collect();
            in_path.sort_unstable();
            in_doc.sort_unstable();
            if in_path != in_doc {
                return Err(Error::Contract(format!(
                    "{name}: the path names {in_path:?}, the document declares {in_doc:?}"
                )));
            }
            let always_refused = operation
                .path_params
                .iter()
                .chain(operation.query_params.iter().filter(|p| p.required))
                .find(|p| !p.is_read());
            if let Some(param) = always_refused {
                return Err(Error::Contract(format!(
                    "{name}: the schema of parameter {} uses a keyword `openapi.rs` does not evaluate",
                    param.name
                )));
            }
            let segments: Vec<&str> = declared.path.split('/').collect();
            let legacy_ids_translated = segments
                .windows(2)
                .filter_map(|pair| {
                    let name = pair[1].strip_prefix('{')?.strip_suffix('}')?;
                    LEGACY_IDS_TRANSLATED_HERE
                        .contains(&(pair[0], name))
                        .then(|| name.to_owned())
                })
                .collect();
            routes.push(Route {
                literal_siblings: doc.literal_siblings(declared.path),
                legacy_ids_translated,
                template: format!("{prefix}{}", declared.path),
                operation,
                freshness: declared.freshness,
                handler: declared.handler,
            });
        }
        Ok(Self { routes })
    }

    pub fn routes(&self) -> &[Route] {
        &self.routes
    }

    /// The route wired at `template` (`/api/v1/groups/{ref}/…`) for `method`.
    pub fn route(&self, method: &Method, template: &str) -> Option<&Route> {
        self.routes
            .iter()
            .find(|r| r.template == template && r.operation.method == *method)
    }
}

/// Fastify's `maxParamLength` default: a longer path parameter is a 414 from
/// the router, before any handler.
const MAX_PARAM_LENGTH: usize = 100;

impl Route {
    pub fn operation(&self) -> &Operation {
        &self.operation
    }

    pub fn template(&self) -> &str {
        &self.template
    }

    /// Decide whether the port answers this request, and with which
    /// parameters. `Err` says why it is the original's: a **Fallback**.
    ///
    /// What the port answers itself is the handler's own territory. A request
    /// the original's ROUTER, HOOKS or SCHEMA VALIDATION answer before its
    /// handler runs goes to the original, which answers it in its own words.
    /// `path` holds the route's path parameters as the front door's router
    /// extracted them.
    pub fn accept<'a>(
        &self,
        uri: &Uri,
        path: &HashMap<String, String>,
        headers: &'a HeaderMap,
    ) -> Result<Call<'a>, &'static str> {
        every_route(uri, headers)?;
        let mut accepted = HashMap::new();
        for param in &self.operation.path_params {
            let value = path
                .get(&param.name)
                .map(String::as_str)
                .unwrap_or_default();
            if self
                .literal_siblings
                .iter()
                .any(|(name, literal)| *name == param.name && literal == value)
            {
                return Err("a literal route of the original takes this path");
            }
            path_param(
                param,
                value,
                self.legacy_ids_translated.contains(&param.name),
            )?;
            accepted.insert(param.name.clone(), value.to_owned());
        }
        let query = query(
            &self.operation.query_params,
            uri.query().unwrap_or_default(),
        )?;
        Ok(Call {
            headers,
            request_path: uri.path().to_owned(),
            path: accepted,
            query,
        })
    }

    /// Resolve the session, count the request against the caller's
    /// allowance, and run the handler if it is inside it (`request::answer`).
    /// `peer` is the socket's peer: an anonymous caller is counted under the
    /// client address, which starts there.
    pub async fn answer(&self, state: &AppState, call: &Call<'_>, peer: IpAddr) -> Answer {
        let incoming = Incoming {
            method: &self.operation.method,
            path: &call.request_path,
            headers: call.headers,
            peer,
        };
        request::answer(state, &incoming, self.freshness, |caller| {
            (self.handler)(state, call, caller)
        })
        .await
    }
}

/// The rules that do not depend on the operation. Each was a replay mismatch
/// or a review finding first; none can be read from the document, because
/// they are the original's router and hooks, not its schemas.
fn every_route(uri: &Uri, headers: &HeaderMap) -> Result<(), &'static str> {
    // Node reads these as latin1; this side cannot read them as a string.
    for name in [header::AUTHORIZATION, header::COOKIE] {
        if headers
            .get_all(name)
            .iter()
            .any(|value| value.to_str().is_err())
        {
            return Err("credential header with non-ASCII bytes");
        }
    }
    // With an allow-list configured the original registers CORS, which adds
    // headers to any request that carries `Origin`. The recording runs with
    // the list empty, so that is unproven here.
    if headers.contains_key(header::ORIGIN)
        && std::env::var("CORS_ORIGINS").is_ok_and(|list| !list.trim().is_empty())
    {
        return Err("Origin header while CORS is configured");
    }
    // find-my-way decodes under its own rules.
    if uri.path().contains('%') {
        return Err("percent-escape in the path");
    }
    Ok(())
}

fn path_param(param: &Param, value: &str, legacy_id_translated: bool) -> Result<(), &'static str> {
    // The legacy-id shim (`backend/src/http/legacy-ids.ts`), a `preValidation`
    // hook, rewrites a path id of 1 to 14 digits to the id the row has now.
    // It names the parameters it applies to; the document does not, so every
    // path parameter is treated as one of them, except the ones the port
    // translates itself (`LEGACY_IDS_TRANSLATED_HERE`).
    if !legacy_id_translated
        && (1..=14).contains(&value.len())
        && value.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("a short numeric id may be a legacy id");
    }
    if value.is_empty() {
        return Err("empty path parameter");
    }
    if value.len() > MAX_PARAM_LENGTH {
        return Err("path parameter over maxParamLength");
    }
    if !param.admits(value) {
        return Err("path parameter its schema refuses");
    }
    Ok(())
}

/// The query string against the operation's declared query parameters. The
/// original validates it with a strict object: an undeclared key is a 400, as
/// is a value off its schema, and both stay the original's to phrase.
///
/// Narrower than the original where its parsing is not proven by a replay
/// case: an escape, a `+`, a repeated key or a pair without `=` go to it too.
fn query(declared: &[Param], raw: &str) -> Result<HashMap<String, String>, &'static str> {
    let mut accepted = HashMap::new();
    if !raw.is_empty() {
        if declared.is_empty() {
            return Err("query string on an operation that declares no query parameters");
        }
        if raw.contains(['%', '+']) {
            return Err("escape in the query string");
        }
        for pair in raw.split('&') {
            let Some((key, value)) = pair.split_once('=') else {
                return Err("query pair without a value");
            };
            let Some(param) = declared.iter().find(|p| p.name == key) else {
                return Err("query parameter the operation does not declare");
            };
            if !param.admits(value) {
                return Err("query value its schema refuses");
            }
            if accepted.insert(key.to_owned(), value.to_owned()).is_some() {
                return Err("repeated query parameter");
            }
        }
    }
    if declared
        .iter()
        .any(|p| p.required && !accepted.contains_key(&p.name))
    {
        return Err("required query parameter missing");
    }
    Ok(accepted)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use axum::http::HeaderValue;

    const FOLDERS: &str = "/api/v1/groups/{ref}/documents/folders";

    fn table() -> Table {
        Table::committed().unwrap()
    }

    /// Why slice 0's route leaves `uri` to the original, if it does.
    fn declined(uri: &str, group: &str, headers: &HeaderMap) -> Option<&'static str> {
        let table = table();
        let route = table.route(&Method::GET, FOLDERS).unwrap();
        let path = HashMap::from([("ref".to_owned(), group.to_owned())]);
        route.accept(&uri.parse().unwrap(), &path, headers).err()
    }

    fn folders(group: &str) -> String {
        format!("/api/v1/groups/{group}/documents/folders")
    }

    #[test]
    fn every_declaration_is_backed_by_the_document() {
        let table = table();
        assert_eq!(table.routes().len(), WIRED.len());
        let route = table.route(&Method::GET, FOLDERS).unwrap();
        assert_eq!(route.template(), FOLDERS);
        assert_eq!(
            route.operation().name(),
            "GET /groups/{ref}/documents/folders"
        );
        // Wired without a method in the front door; the method is matched here.
        assert!(table.route(&Method::POST, FOLDERS).is_none());
        assert!(table.route(&Method::HEAD, FOLDERS).is_none());
        assert!(table.route(&Method::GET, "/api/v1/groups").is_none());
    }

    #[test]
    fn a_declaration_the_document_does_not_back_is_refused() {
        let doc = Document::committed().unwrap();
        let handler = WIRED[0].handler;
        let declare = |method: Method, path: &'static str| {
            vec![Wired {
                method,
                path,
                freshness: Freshness::MayBeCached,
                handler,
            }]
        };
        let refused = |wired: Vec<Wired>| Table::new(&doc, &wired).err().unwrap().to_string();
        assert!(refused(declare(Method::GET, "/no/such/operation")).contains("not an operation"));
        assert!(
            refused(declare(Method::PUT, "/groups/{ref}/documents/folders"))
                .contains("not an operation")
        );
        assert!(
            refused(declare(Method::GET, "/me")).contains("freshSession"),
            "a route the original never caches the session for"
        );
        let mut twice = declare(Method::GET, "/groups/{ref}/documents/folders");
        twice.extend(declare(Method::GET, "/groups/{ref}/documents/folders"));
        assert!(refused(twice).contains("declared twice"));
        // {"type":"string","pattern":"^[1-9][0-9]{0,14}$"}
        assert!(refused(declare(Method::GET, "/news/{id}/image")).contains("does not evaluate"));
        // a required query parameter with a `pattern`
        assert!(refused(declare(Method::GET, "/conversations/with")).contains("does not evaluate"));
    }

    #[test]
    fn the_handlers_own_territory() {
        let none = HeaderMap::new();
        let id = "760154783278244";
        assert_eq!(declined(&folders(id), id, &none), None);
        assert_eq!(
            declined("/api/v1/groups/a-slug/documents/folders?", "a-slug", &none),
            None
        );
        assert_eq!(declined("/x", &"a".repeat(MAX_PARAM_LENGTH), &none), None);
        // 1 to 14 digits is an old id: a group's is translated by the
        // handler (`groups::open`), so it is not the original's any more.
        assert_eq!(declined("/x", "42", &none), None);
        assert_eq!(declined("/x", "12345678901234", &none), None);
    }

    /// The shim's range still goes to the original for a parameter the port
    /// does not translate.
    #[test]
    fn an_old_id_the_port_does_not_translate_is_the_originals() {
        let doc = Document::committed().unwrap();
        let operation = doc.operation(&Method::GET, "/groups/{ref}").unwrap();
        let param = &operation.path_params[0];
        assert!(path_param(param, "42", false).is_err());
        assert!(path_param(param, "12345678901234", false).is_err());
        assert!(path_param(param, "123456789012345", false).is_ok());
        assert!(path_param(param, "42", true).is_ok());
    }

    #[test]
    fn what_the_original_answers_before_its_handler() {
        let none = HeaderMap::new();
        assert!(declined("/api/v1/groups/%C3%B8/documents/folders", "ø", &none).is_some());
        assert!(declined("/api/v1/groups/a/documents/folders?limit=1", "a", &none).is_some());
        assert!(declined("/api/v1/groups//documents/folders", "", &none).is_some());
        assert!(declined("/x", &"a".repeat(MAX_PARAM_LENGTH + 1), &none).is_some());
        // A literal route of the original beside the parameter.
        let table = table();
        let shell = table.route(&Method::GET, "/api/v1/groups/{ref}").unwrap();
        let near = HashMap::from([("ref".to_owned(), "near".to_owned())]);
        assert_eq!(
            shell
                .accept(&"/api/v1/groups/near".parse().unwrap(), &near, &none)
                .err(),
            Some("a literal route of the original takes this path")
        );
        let mut latin1 = HeaderMap::new();
        latin1.insert(
            "cookie",
            HeaderValue::from_bytes(b"a=\xe9; _t=k1.x").unwrap(),
        );
        assert!(declined("/x", "a-slug", &latin1).is_some());
    }

    #[test]
    fn an_accepted_call_carries_the_declared_parameters() {
        let table = table();
        let route = table.route(&Method::GET, FOLDERS).unwrap();
        let headers = HeaderMap::new();
        let path = HashMap::from([
            ("ref".to_owned(), "a-slug".to_owned()),
            ("stray".to_owned(), "x".to_owned()),
        ]);
        let call = route
            .accept(&folders("a-slug").parse().unwrap(), &path, &headers)
            .unwrap();
        assert_eq!(call.path("ref"), "a-slug");
        assert_eq!(call.path("stray"), "", "only what the operation declares");
        assert_eq!(call.query("limit"), None);
    }

    /// The query rules, on an operation that declares query parameters
    /// (`GET /groups`: `q`, `sort`, `limit`, …). It is not wired; the rules
    /// are derived the same way for the first one that is.
    #[test]
    fn a_query_string_against_the_declared_parameters() {
        let doc = Document::committed().unwrap();
        let declared = doc.operation(&Method::GET, "/groups").unwrap().query_params;
        let accepted = query(&declared, "q=have&limit=20&sort=newest").unwrap();
        assert_eq!(accepted.get("q").map(String::as_str), Some("have"));
        assert_eq!(accepted.get("limit").map(String::as_str), Some("20"));
        assert!(query(&declared, "").unwrap().is_empty());
        for (raw, why) in [
            ("page=2", "does not declare"),
            ("limit=0", "schema refuses"),
            ("limit=1e1", "schema refuses"),
            ("sort=oldest", "schema refuses"),
            ("q=", "schema refuses"),
            ("q=a%20b", "escape"),
            ("q=a+b", "escape"),
            ("q=a&q=b", "repeated"),
            ("q", "without a value"),
            ("q=a&", "without a value"),
        ] {
            let refused = query(&declared, raw).err();
            assert!(
                refused.is_some_and(|r| r.contains(why)),
                "{raw}: {refused:?}"
            );
        }
        // No declared parameters: any query string at all.
        assert!(query(&[], "x").is_err() && query(&[], "&").is_err());
        assert!(query(&[], "").is_ok());
    }
}
