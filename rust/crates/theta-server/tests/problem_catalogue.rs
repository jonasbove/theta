//! The problem catalogue, its sentences and the locale rule against the
//! ORIGINAL's, byte for byte.
//!
//! `tests/vectors/problem-catalogue.json` is computed by the original
//! (`rust/scripts/parity/problem-vectors.mts` raises every problem inside a
//! Fastify instance built from the original's own handlers and records what
//! was answered). Each vector carries a recipe, `raise`, which this file
//! follows through the Rust API a handler would use; the status, the headers
//! and the body must come out as the original's did.
//!
//! NEEDS `node` (22 or newer) and `backend/node_modules`, and does not skip
//! without: `the_committed_vectors_are_what_the_original_computes` runs the
//! script and fails when the committed file is stale, which is how a code or
//! a sentence the original gains is noticed. `a_postgres_refusal_is_a_problem`
//! needs the replay Postgres (any database on it; it creates nothing lasting).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use serde_json::Value;
use sqlx::{Connection, PgConnection};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;
use theta_server::locale::{Locale, Localized, kl_case, kl_num, locale_of};
use theta_server::messages::errors::ErrorMessage;
use theta_server::messages::http::HttpMessage;
use theta_server::messages::shared::SharedMessage;
use theta_server::problem::legacy::{LegacyCode, LegacyError};
use theta_server::problem::validation::{
    FieldIssue, Format, InvalidValue, Issue, Part, Primitive, Received, Union,
};
use theta_server::problem::{
    Problem, ProblemDetail, ProblemField, ProblemProvider, ProblemTakeover,
};

/// The request id the script's Fastify hands every request.
const REQUEST_ID: &str = "req_vector";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn vectors() -> Value {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/problem-catalogue.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn section<'a>(vectors: &'a Value, name: &str) -> &'a Vec<Value> {
    let list = vectors[name].as_array().unwrap();
    assert!(!list.is_empty(), "the vectors have no `{name}`");
    list
}

fn locale(vector: &Value) -> Locale {
    Locale::parse(vector["locale"].as_str().unwrap()).unwrap()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

// ------------------------------------------------------- following a recipe

fn received(value: &Value) -> Received {
    match (value["type"].as_str().unwrap(), value["nonFinite"].as_str()) {
        ("number", Some("Infinity")) => Received::Infinity,
        ("number", Some("-Infinity")) => Received::NegativeInfinity,
        ("undefined", _) => Received::Undefined,
        ("null", _) => Received::Null,
        ("string", _) => Received::String,
        ("number", _) => Received::Number,
        ("boolean", _) => Received::Boolean,
        ("array", _) => Received::Array,
        ("object", _) => Received::Object,
        ("nan", _) => Received::Nan,
        (other, _) => Received::Other(other.to_owned()),
    }
}

fn primitive(value: &Value) -> Primitive {
    match value {
        Value::String(text) => Primitive::String(text.clone()),
        Value::Number(n) => Primitive::Number(n.as_f64().unwrap()),
        Value::Bool(b) => Primitive::Bool(*b),
        Value::Null => Primitive::Null,
        Value::Object(tagged) if tagged.contains_key("undefined") => Primitive::Undefined,
        Value::Object(tagged) => Primitive::BigInt(text(&tagged["bigint"])),
        Value::Array(_) => panic!("not a primitive: {value}"),
    }
}

fn primitives(value: &Value) -> Vec<Primitive> {
    value.as_array().unwrap().iter().map(primitive).collect()
}

/// A Zod issue as the script wrote it down, as the [`Issue`] a Rust
/// validator would raise for the same thing.
fn issue(raw: &Value) -> Issue {
    let origin = || text(&raw["origin"]);
    let flag = |name: &str| raw[name].as_bool().unwrap_or(false);
    match raw["code"].as_str().unwrap() {
        "invalid_type" => Issue::InvalidType {
            expected: text(&raw["expected"]),
            received: received(&raw["received"]),
        },
        "invalid_value" => Issue::InvalidValue {
            values: primitives(&raw["values"]),
        },
        "too_big" => Issue::TooBig {
            origin: origin(),
            maximum: raw["maximum"].as_f64().unwrap(),
            inclusive: flag("inclusive"),
            exact: flag("exact"),
        },
        "too_small" => Issue::TooSmall {
            origin: origin(),
            minimum: raw["minimum"].as_f64().unwrap(),
            inclusive: flag("inclusive"),
            exact: flag("exact"),
        },
        "invalid_format" => Issue::InvalidFormat(match raw["format"].as_str().unwrap() {
            "starts_with" => Format::StartsWith(text(&raw["prefix"])),
            "ends_with" => Format::EndsWith(text(&raw["suffix"])),
            "includes" => Format::Includes(text(&raw["includes"])),
            "regex" => Format::Regex(text(&raw["pattern"])),
            named => Format::Named(named.to_owned()),
        }),
        "not_multiple_of" => Issue::NotMultipleOf {
            divisor: raw["divisor"].as_f64().unwrap(),
        },
        "unrecognized_keys" => Issue::UnrecognizedKeys {
            keys: raw["keys"].as_array().unwrap().iter().map(text).collect(),
        },
        "invalid_key" => Issue::InvalidKey { origin: origin() },
        "invalid_element" => Issue::InvalidElement { origin: origin() },
        "invalid_union" => Issue::InvalidUnion(if raw["options"].is_array() {
            Union::Discriminator(primitives(&raw["options"]))
        } else if raw["inclusive"] == false {
            Union::MoreThanOneMatched
        } else {
            Union::NoMatch
        }),
        _ => Issue::Custom,
    }
}

/// `by_hand`: the issue is of a `ZodError` thrown by hand, not of the
/// request's own schema.
fn field_issue(raw: &Value, by_hand: bool) -> FieldIssue {
    let path: Vec<String> = raw["path"].as_array().unwrap().iter().map(text).collect();
    let field = if by_hand {
        FieldIssue::new(path.join("."), issue(raw))
    } else {
        FieldIssue::in_request(&path, issue(raw))
    };
    match raw["text"].as_str() {
        Some(own) => field.with_message(own.to_owned()),
        None => field,
    }
}

fn field_issues(validation: &Value) -> Vec<FieldIssue> {
    let by_hand = validation["byHand"] == true;
    validation["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|raw| field_issue(raw, by_hand))
        .collect()
}

fn status_of(thrown: &Value) -> StatusCode {
    StatusCode::from_u16(thrown["statusCode"].as_u64().map_or(500, |s| s as u16)).unwrap()
}

fn legacy_error(recipe: &Value) -> LegacyError {
    let code = LegacyCode::from_code(recipe["code"].as_str().unwrap()).unwrap();
    let mut error = LegacyError::new(code);
    for message in recipe["messages"].as_array().unwrap() {
        error = error.with_message(text(message));
    }
    match recipe["retryAfterSeconds"].as_f64() {
        Some(seconds) => error.with_retry_after_seconds(seconds),
        None => error,
    }
}

/// What a handler under `/api/v1` would raise for this recipe.
fn problem(raise: &Value) -> ProblemDetail {
    let (kind, recipe) = raise.as_object().unwrap().iter().next().unwrap();
    match kind.as_str() {
        "problem" => {
            let code = Problem::from_code(recipe["code"].as_str().unwrap())
                .unwrap_or_else(|| panic!("Rust has no problem `{}`", recipe["code"]));
            let mut detail = code.detail();
            if let Some(status) = recipe["status"].as_u64() {
                detail = detail.with_status(StatusCode::from_u16(status as u16).unwrap());
            }
            if let Some(message) = recipe["message"].as_str() {
                detail = detail.with_message(message.to_owned());
            }
            if let Some(fields) = recipe["fields"].as_array() {
                detail = detail.with_fields(
                    fields
                        .iter()
                        .map(|f| {
                            let code = Problem::from_code(f["code"].as_str().unwrap()).unwrap();
                            let field = ProblemField::new(text(&f["path"]), code);
                            match f["message"].as_str() {
                                Some(message) => field.with_message(message.to_owned()),
                                None => field,
                            }
                        })
                        .collect(),
                );
            }
            if let Some(seconds) = recipe["retryAfter"].as_u64() {
                detail = detail.with_retry_after(seconds);
            }
            if let Some(provider) = recipe.get("provider") {
                detail = detail.with_provider(ProblemProvider {
                    slug: text(&provider["slug"]),
                    name: text(&provider["name"]),
                    verify_label: text(&provider["verifyLabel"]),
                    signup_label: provider["signupLabel"].as_str().map(str::to_owned),
                });
            }
            if let Some(takeover) = recipe.get("takeover") {
                detail = detail.with_takeover(ProblemTakeover {
                    masked_email: text(&takeover["maskedEmail"]),
                    token: text(&takeover["token"]),
                });
            }
            if let Some(call_id) = recipe["callId"].as_i64() {
                detail = detail.with_call_id(call_id);
            }
            detail
        }
        "legacy" => legacy_error(recipe).into(),
        "checkViolation" => ProblemDetail::from_sqlstate("23514", recipe.as_str()).unwrap(),
        "policyRefusal" => ProblemDetail::from_sqlstate("42501", None).unwrap(),
        "thrown" => ProblemDetail::from_status(
            status_of(recipe),
            recipe["message"].as_str(),
            recipe["retryAfterSeconds"].as_f64(),
        ),
        "validation" => {
            let part = match recipe["where"].as_str().unwrap() {
                "params" => Part::Params,
                "querystring" => Part::Querystring,
                "headers" => Part::Headers,
                "body" => Part::Body,
                other => panic!("a part of the request Rust does not validate: {other}"),
            };
            ProblemDetail::from_issues(part, field_issues(recipe))
        }
        "unrouted" => Problem::NotFound.detail(),
        other => panic!("a recipe this test cannot follow: {other}"),
    }
}

/// What a handler outside `/api/v1` would raise for the same recipe.
fn legacy(raise: &Value) -> LegacyError {
    let (kind, recipe) = raise.as_object().unwrap().iter().next().unwrap();
    let internal = || LegacyError::new(LegacyCode::InternalError);
    match kind.as_str() {
        "problem" => LegacyError::from_problem(problem(raise)),
        "legacy" => legacy_error(recipe),
        "checkViolation" => LegacyError::from_sqlstate("23514").unwrap_or_else(internal),
        "policyRefusal" => LegacyError::from_sqlstate("42501").unwrap_or_else(internal),
        "thrown" => LegacyError::from_status(status_of(recipe), recipe["message"].as_str()),
        "validation" => LegacyError::from_issues(field_issues(recipe)),
        "unrouted" => LegacyError::unknown_endpoint(),
        other => panic!("a recipe this test cannot follow: {other}"),
    }
}

/// A response as the vectors hold one.
async fn answered(response: Response) -> Value {
    let header = |name: header::HeaderName| {
        response
            .headers()
            .get(name)
            .map(|v| v.to_str().unwrap().to_owned())
    };
    let head = serde_json::json!({
        "status": response.status().as_u16(),
        "contentType": header(header::CONTENT_TYPE),
        "wwwAuthenticate": header(header::WWW_AUTHENTICATE),
        "retryAfter": header(header::RETRY_AFTER),
    });
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let mut answer = head;
    answer["body"] = Value::String(String::from_utf8(body.to_vec()).unwrap());
    answer
}

fn expected(vector: &Value) -> Value {
    let mut answer = serde_json::Map::new();
    for key in [
        "status",
        "contentType",
        "wwwAuthenticate",
        "retryAfter",
        "body",
    ] {
        answer.insert(key.to_owned(), vector[key].clone());
    }
    Value::Object(answer)
}

// ------------------------------------------------------------------ the tests

#[test]
fn the_catalogue_is_the_originals() {
    let vectors = vectors();
    let original: Vec<(String, u16)> = section(&vectors, "catalogue")
        .iter()
        .map(|c| (text(&c["code"]), c["status"].as_u64().unwrap() as u16))
        .collect();
    let rust: Vec<(String, u16)> = Problem::ALL
        .iter()
        .map(|p| (p.code().to_owned(), p.status().as_u16()))
        .collect();
    // In both directions and in order: a code the original gains, one it
    // drops, and a status that moved all fail here.
    assert_eq!(rust, original);

    let locales: Vec<&str> = Locale::ALL.iter().map(|l| l.as_str()).collect();
    assert_eq!(serde_json::json!(locales), vectors["locales"]);
}

#[tokio::test]
async fn every_problem_is_answered_byte_for_byte() {
    let vectors = vectors();
    let mut raised = BTreeSet::new();
    for vector in section(&vectors, "problems") {
        let locale = locale(vector);
        let detail = problem(&vector["raise"]);
        raised.insert((detail.code().code(), locale.as_str()));
        assert_eq!(
            detail.body(locale, REQUEST_ID),
            vector["body"].as_str().unwrap(),
            "{} in {locale:?}",
            vector["raise"]
        );
        assert_eq!(
            answered(detail.into_response(locale, REQUEST_ID)).await,
            expected(vector),
            "{} in {locale:?}",
            vector["raise"]
        );
    }
    // Every code was raised in every locale, so every default sentence was
    // compared: none is proven by a table alone.
    for code in Problem::ALL {
        for locale in Locale::ALL {
            assert!(
                raised.contains(&(code.code(), locale.as_str())),
                "no vector raises {} in {locale:?}",
                code.code()
            );
        }
    }
}

#[test]
fn slice_0s_404_is_unchanged() {
    // The document the wired route refuses with, three ways: as slice 0
    // wrote it down, as the original's harness answers it, and as every
    // recorded 404 of the route holds it (the recorder wildcards `meta`).
    let slice_0 = r#"{"error":{"code":"notFound","message":"Blev ikke fundet.","fields":null,"retryAfter":null},"meta":{"requestId":"req_vector"}}"#;
    let rust = Problem::NotFound.body(Locale::Da, REQUEST_ID);
    assert_eq!(rust, slice_0);

    let vectors = vectors();
    let vector = section(&vectors, "problems")
        .iter()
        .find(|v| v["raise"]["problem"]["code"] == "notFound" && v["locale"] == "da")
        .unwrap();
    assert_eq!(vector["body"], slice_0);
    assert_eq!(vector["status"], 404);

    let as_recorded = rust.replace(r#""requestId":"req_vector""#, "[..]");
    let mut recorded = 0;
    for entry in std::fs::read_dir(repo().join("rust/app-cases/http")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !(name.contains("documents-folders") && name.ends_with(".body")) {
            continue;
        }
        let body = std::fs::read_to_string(&path).unwrap();
        if body.contains(r#""code":"notFound""#) && body.contains("Blev ikke fundet.") {
            assert_eq!(body, as_recorded, "{name}");
            recorded += 1;
        }
    }
    assert!(
        recorded > 0,
        "the recording holds no Danish 404 of the wired route"
    );
}

#[tokio::test]
async fn every_legacy_error_is_answered_byte_for_byte() {
    let vectors = vectors();
    for vector in section(&vectors, "legacy") {
        let locale = locale(vector);
        let error = legacy(&vector["raise"]);
        assert_eq!(
            answered(error.into_response(locale)).await,
            expected(vector),
            "{} in {locale:?}",
            vector["raise"]
        );
    }
}

#[test]
fn the_locale_rule_is_the_originals() {
    let vectors = vectors();
    let rule = section(&vectors, "localeRule");
    for vector in rule {
        let account = vector["account"]
            .as_str()
            .map(|l| Locale::parse(l).unwrap());
        let mut headers = HeaderMap::new();
        if let Some(cookie) = vector["cookie"].as_str() {
            headers.insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
        }
        assert_eq!(
            locale_of(account, &headers).as_str(),
            vector["locale"].as_str().unwrap(),
            "account {}, cookie {}",
            vector["account"],
            vector["cookie"]
        );
    }
    // The five situations the rule has, each present in the vectors.
    let has = |account: bool, cookie: &dyn Fn(Option<&str>) -> bool| {
        rule.iter()
            .any(|v| v["account"].is_string() == account && cookie(v["cookie"].as_str()))
    };
    let valid = |c: Option<&str>| c == Some("theta_locale=en");
    assert!(
        has(true, &|c| c.is_none()),
        "an account with a stored locale"
    );
    assert!(has(false, &valid), "a cookie only");
    assert!(has(true, &valid), "both");
    assert!(has(false, &|c| c.is_none()), "neither");
    assert!(
        has(false, &|c| c == Some("theta_locale=fr")),
        "an unknown value"
    );
}

/// One key of one of the original's tables, with its arguments.
fn message(table: &str, key: &str, args: &[Value]) -> Option<Box<dyn Localized>> {
    let n = |i: usize| args[i].as_u64().unwrap();
    Some(match (table, key) {
        ("problems", "invalidValue") => Box::new(InvalidValue),
        ("problems", _) => Box::new(Problem::from_code(key)?),
        ("errors", _) => Box::new(ErrorMessage::ALL.into_iter().find(|m| m.key() == key)?),
        ("http", _) => Box::new(
            [
                HttpMessage::ClientHeaderMissing,
                HttpMessage::UnknownOrigin,
                HttpMessage::IdempotencyKeyMissing,
                HttpMessage::NulByte,
            ]
            .into_iter()
            .find(|m| m.key() == key)
            .or_else(|| match key {
                "idempotencyKeyLength" => Some(HttpMessage::IdempotencyKeyLength {
                    min: n(0),
                    max: n(1),
                }),
                "tooManyRequests" => Some(HttpMessage::TooManyRequests { seconds: n(0) }),
                "tooManyAttempts" => Some(HttpMessage::TooManyAttempts { seconds: n(0) }),
                _ => None,
            })?,
        ),
        ("shared", _) => Box::new(
            [
                SharedMessage::FileNotFoundOrNotOwned,
                SharedMessage::FileNotOwned,
                SharedMessage::FieldReadOnly,
                SharedMessage::NoAccessToGroup,
                SharedMessage::ChooseEmoji,
                SharedMessage::EmojiNoColons,
                SharedMessage::CommentEmpty,
                SharedMessage::Anonymous,
            ]
            .into_iter()
            .find(|m| m.key() == key)
            .or_else(|| {
                (key == "unnamedUser").then(|| SharedMessage::UnnamedUser {
                    id: args[0].as_i64().unwrap(),
                })
            })?,
        ),
        _ => return None,
    })
}

#[test]
fn every_message_is_the_originals_in_three_languages() {
    let vectors = vectors();
    let mut seen = BTreeSet::new();
    for vector in section(&vectors, "messages") {
        let (table, key) = (
            vector["table"].as_str().unwrap(),
            vector["key"].as_str().unwrap(),
        );
        let args = vector["args"].as_array().unwrap();
        seen.insert((table, key));
        for locale in Locale::ALL {
            let rust = if (table, key) == ("problems", "unknownParameterNamed") {
                // Only ever said by a query string with a key it does not
                // have, so that is how it is reached here.
                let unknown = Issue::UnrecognizedKeys {
                    keys: vec![text(&args[0])],
                };
                let detail = ProblemDetail::from_issues(
                    Part::Querystring,
                    vec![FieldIssue::in_request::<&str>(&[], unknown)],
                );
                let body: Value = serde_json::from_str(&detail.body(locale, REQUEST_ID)).unwrap();
                text(&body["error"]["message"])
            } else {
                message(table, key, args)
                    .unwrap_or_else(|| panic!("Rust has no message {table}.{key}"))
                    .render(locale)
            };
            assert_eq!(
                rust,
                vector[locale.as_str()].as_str().unwrap(),
                "{table}.{key}{} in {locale:?}",
                vector["args"]
            );
        }
    }
    // And nothing in Rust that the original does not have.
    for code in Problem::ALL {
        assert!(seen.contains(&("problems", code.code())), "{}", code.code());
    }
    for key in HttpMessage::KEYS {
        assert!(seen.contains(&("http", key)), "{key}");
        assert!(
            message("http", key, &[0.into(), 0.into()]).is_some(),
            "{key}"
        );
    }
    for key in SharedMessage::KEYS {
        assert!(seen.contains(&("shared", key)), "{key}");
        assert!(message("shared", key, &[0.into()]).is_some(), "{key}");
    }
    for message in ErrorMessage::ALL {
        assert!(
            seen.contains(&("errors", message.key())),
            "{}",
            message.key()
        );
    }
}

#[test]
fn zods_sentences_for_what_json_cannot_send() {
    let vectors = vectors();
    for vector in section(&vectors, "issues") {
        let issue = issue(&vector["issue"]);
        for locale in Locale::ALL {
            assert_eq!(
                issue.render(locale),
                vector[locale.as_str()].as_str().unwrap(),
                "{} in {locale:?}",
                vector["issue"]
            );
        }
    }
}

#[test]
fn greenlandic_endings_and_intl_tags() {
    let vectors = vectors();
    let i18n = &vectors["i18n"];
    for locale in Locale::ALL {
        assert_eq!(i18n["intlTags"][locale.as_str()], locale.intl_tag());
    }
    for vector in i18n["klNum"].as_array().unwrap() {
        let n = vector["n"].as_u64().unwrap();
        assert_eq!(
            kl_num(n, "-t", "-it"),
            vector["out"].as_str().unwrap(),
            "{n}"
        );
    }
    for vector in i18n["klCase"].as_array().unwrap() {
        let name = vector["name"].as_str().unwrap();
        assert_eq!(
            kl_case(name, "-mut", "-imut"),
            vector["out"].as_str().unwrap(),
            "{name:?}"
        );
    }
}

/// The committed vectors are the ones the original computes TODAY. Without
/// this, a code or a sentence the original gains would leave every test
/// above green against a stale file.
#[test]
fn the_committed_vectors_are_what_the_original_computes() {
    let output = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(repo().join("rust/scripts/parity/problem-vectors.mts"))
        .current_dir(repo().join("backend"))
        .env("NODE_NO_WARNINGS", "1")
        .output()
        .expect("`node` is needed to run the original's catalogue");
    assert!(
        output.status.success(),
        "problem-vectors.mts failed (is backend/node_modules installed?):\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let computed: Value = serde_json::from_slice(&output.stdout).unwrap();
    let committed = vectors();
    for (name, section) in computed.as_object().unwrap() {
        assert!(
            *section == committed[name],
            "`{name}` in tests/vectors/problem-catalogue.json is not what the original computes now. \
             Regenerate it (cd backend && node --experimental-strip-types \
             ../rust/scripts/parity/problem-vectors.mts --write) and port what changed."
        );
    }
    assert_eq!(
        computed.as_object().unwrap().len(),
        committed.as_object().unwrap().len()
    );
}

// --------------------------------------------------------------- Postgres

fn env(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_owned())
}

/// The SQLSTATEs the mapping reads, raised by a real Postgres and read off
/// the driver's error: `from_sqlstate` is proven by the vectors, this proves
/// the driver hands it the code and the constraint's name.
#[tokio::test]
async fn a_postgres_refusal_is_a_problem() {
    let url = format!(
        "postgres://{}:{}@{}:{}/postgres",
        env("REPLAY_ADMIN_USER", "theta"),
        env("REPLAY_ADMIN_PASSWORD", "theta"),
        env("REPLAY_PGHOST", "127.0.0.1"),
        env("REPLAY_PGPORT", "5432")
    );
    let mut conn = PgConnection::connect(&url).await.unwrap();
    let mut refused = async |sql: &str| {
        let error = sqlx::raw_sql(sql).execute(&mut conn).await.unwrap_err();
        ProblemDetail::from_database(&error)
    };
    let body = |detail: Option<ProblemDetail>| detail.map(|d| d.body(Locale::Da, REQUEST_ID));
    let same = |raise: Value| Some(problem(&raise).body(Locale::Da, REQUEST_ID));

    // As `app_assert_group_admin()` raises it.
    let policy =
        refused("DO $$ BEGIN RAISE EXCEPTION 'not an admin' USING ERRCODE = '42501'; END $$").await;
    assert_eq!(
        body(policy),
        same(serde_json::json!({ "policyRefusal": true }))
    );

    // As the tree guard raises it (drizzle/0135): a CHECK violation that names its constraint.
    let guard = refused(
        "DO $$ BEGIN RAISE EXCEPTION 'too deep' USING ERRCODE = '23514', CONSTRAINT = 'groups_max_depth'; END $$",
    )
    .await;
    assert_eq!(
        body(guard),
        same(serde_json::json!({ "checkViolation": "groups_max_depth" }))
    );

    // A CHECK of a table's own.
    let check = refused(
        "CREATE TEMP TABLE problem_catalogue_check (n int CONSTRAINT n_positive CHECK (n > 0)); \
         INSERT INTO problem_catalogue_check VALUES (0)",
    )
    .await;
    assert_eq!(
        body(check),
        same(serde_json::json!({ "checkViolation": "n_positive" }))
    );

    // Anything else is not an answer: the caller's `internalError`.
    assert!(refused("SELECT 1 / 0").await.is_none());
    assert!(ProblemDetail::from_database(&sqlx::Error::RowNotFound).is_none());
}
