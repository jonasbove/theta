//! The OpenBao client for DM keys. Ported from
//! `backend/src/crypto/dm/openbao.ts`.
//!
//! Four operations and nothing else: the `theta-backend` policy allows only
//! `transit-dm/datakey/plaintext/theta-dm` and `transit-dm/decrypt/theta-dm`,
//! and the rotation job's `theta-dm-rotate` only `transit-dm/rewrap/theta-dm`.
//!
//! AUTH: Kubernetes auth. The pod's projected ServiceAccount token is read
//! from `token_file` ON EVERY LOGIN, because the kubelet rotates it. The
//! OpenBao token is kept until one minute before its lease ends and then
//! replaced by a fresh login. A 403 logs in again ONCE (a revoked token)
//! before it is final. `Token` auth is for tests and local development.
//!
//! TLS: the original verifies OpenBao against `theta-ca` through
//! `NODE_EXTRA_CA_CERTS`. This client trusts the same file, on top of the
//! public roots (rustls, ring). No test exercises the TLS path: the mock in
//! `tests/dm_crypto.rs` speaks plain HTTP, as the original's stub does.
//!
//! FAILURE: no answer, a timeout, a 5xx (sealed, standby trouble) or an
//! answer that is not what the API promises is `KeysUnavailable`; a
//! deliberate refusal (403, 400) is `OpenBaoRefused`. Neither carries a body,
//! a key or a token: paths and statuses only. The gauge is up only after an
//! operation that succeeded end to end, and down after any that did not.
//!
//! ONE LOGIN AT A TIME: concurrent calls that find the token expired share
//! the login already under way, and its failure.

use super::cipher::node_base64;
use super::metrics::DmMetrics;
use super::{Clock, DataKey, KeysUnavailable, OpenBaoRefused, ProviderError};
use crate::Error;
use reqwest::Method;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::sync::OnceCell;
use zeroize::Zeroizing;

const RENEW_MARGIN_MS: f64 = 60_000.0;

pub enum OpenBaoAuth {
    Kubernetes {
        mount: String,
        role: String,
        token_file: PathBuf,
    },
    Token {
        token: String,
    },
}

pub struct OpenBaoOptions {
    pub addr: String,
    pub transit_mount: String,
    pub key_name: String,
    pub auth: OpenBaoAuth,
    /// How long one request may take. The original's is 5 s.
    pub timeout: Duration,
    /// PEM certificates to trust besides the public roots
    /// (`NODE_EXTRA_CA_CERTS` in the original's deployment).
    pub extra_ca_file: Option<PathBuf>,
}

type Login = Arc<OnceCell<Result<String, ProviderError>>>;

struct Session {
    token: Option<String>,
    /// Milliseconds on the client's clock; infinite for a static token.
    expires_at: f64,
    login: Option<Login>,
}

pub(super) struct OpenBaoClient {
    http: reqwest::Client,
    base: String,
    transit_mount: String,
    key_name: String,
    auth: OpenBaoAuth,
    clock: Clock,
    metrics: Arc<DmMetrics>,
    session: Mutex<Session>,
}

struct Answer {
    status: u16,
    json: Value,
}

#[derive(Serialize)]
struct LoginBody<'a> {
    role: &'a str,
    jwt: &'a str,
}
#[derive(Serialize)]
struct BatchItem<'a> {
    ciphertext: &'a str,
}
#[derive(Serialize)]
struct DecryptBody<'a> {
    batch_input: Vec<BatchItem<'a>>,
    partial_failure_response_code: u16,
}
#[derive(Serialize)]
struct RewrapBody<'a> {
    batch_input: Vec<BatchItem<'a>>,
}

fn unavailable(reason: String) -> ProviderError {
    ProviderError::Unavailable(KeysUnavailable::new(reason))
}

/// An answer that does not have the shape the API promises. The body is
/// never quoted.
fn unusable(path: &str) -> ProviderError {
    unavailable(format!("OpenBao's answer to {path} was not usable"))
}

fn refused(status: u16, path: impl Into<String>) -> ProviderError {
    ProviderError::Refused(OpenBaoRefused {
        status,
        path: path.into(),
    })
}

fn to_json<T: Serialize>(body: &T) -> String {
    // INFALLIBLE: plain structs of strings and integers.
    #[allow(clippy::expect_used)]
    serde_json::to_string(body).expect("OpenBao request bodies always serialize")
}

fn batch<'a>(ciphertexts: &'a [String]) -> Vec<BatchItem<'a>> {
    ciphertexts
        .iter()
        .map(|ciphertext| BatchItem { ciphertext })
        .collect()
}

/// JavaScript's truthiness, for the `r?.error || !r?.plaintext` tests.
fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|n| n != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

/// `Number(value)` for what a lease duration can be: a number, a numeric
/// string, `null` (0), a boolean. Anything else is NaN, as a missing field is.
fn js_number(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) if s.trim().is_empty() => 0.0,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(f64::NAN),
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        _ => f64::NAN,
    }
}

impl OpenBaoClient {
    pub(super) fn new(
        opts: OpenBaoOptions,
        metrics: Arc<DmMetrics>,
        clock: Clock,
    ) -> Result<Self, Error> {
        // `no_proxy`: Node's fetch ignores HTTP_PROXY, so this must as well.
        let mut builder = reqwest::Client::builder().timeout(opts.timeout).no_proxy();
        if let Some(path) = &opts.extra_ca_file {
            // Node warns and carries on without the file; then every call
            // fails its TLS handshake. Refusing here says why, once.
            let unreadable = || {
                Error::Config(format!(
                    "NODE_EXTRA_CA_CERTS={} is not a readable PEM bundle",
                    path.display()
                ))
            };
            let pem = std::fs::read(path).map_err(|_| unreadable())?;
            let certs = reqwest::Certificate::from_pem_bundle(&pem).map_err(|_| unreadable())?;
            for cert in certs {
                builder = builder.add_root_certificate(cert);
            }
        }
        let http = builder
            .build()
            .map_err(|_| Error::Config("the OpenBao HTTP client could not be built".into()))?;
        let (token, expires_at) = match &opts.auth {
            OpenBaoAuth::Token { token } => (Some(token.clone()), f64::INFINITY),
            OpenBaoAuth::Kubernetes { .. } => (None, 0.0),
        };
        Ok(Self {
            http,
            base: opts.addr.trim_end_matches('/').to_owned(),
            transit_mount: opts.transit_mount,
            key_name: opts.key_name,
            auth: opts.auth,
            clock,
            metrics,
            session: Mutex::new(Session {
                token,
                expires_at,
                login: None,
            }),
        })
    }

    fn session(&self) -> std::sync::MutexGuard<'_, Session> {
        // The lock is never held across an await and nothing panics under it.
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// EVERY PUBLIC OPERATION GOES THROUGH HERE: it sets the gauge and counts
    /// the error, once per operation.
    async fn operation<T>(
        &self,
        run: impl Future<Output = Result<T, ProviderError>>,
    ) -> Result<T, ProviderError> {
        let out = run.await;
        match &out {
            Ok(_) => self.metrics.openbao_answered(),
            Err(_) => self.metrics.openbao_failed(),
        }
        out
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        bearer: Option<&str>,
        body: Option<String>,
    ) -> Result<Answer, ProviderError> {
        let mut request = self
            .http
            .request(method, format!("{}/v1/{path}", self.base))
            .header("content-type", "application/json");
        // `bearer ? {...} : {}`: an empty token sends no header at all.
        if let Some(token) = bearer.filter(|t| !t.is_empty()) {
            request = request.header("X-Vault-Token", token);
        }
        if let Some(body) = body {
            request = request.body(body);
        }
        let response = request
            .send()
            .await
            .map_err(|_| unavailable(format!("OpenBao did not answer {path}")))?;
        let status = response.status().as_u16();
        if status >= 500 {
            return Err(unavailable(format!("OpenBao answered {status} to {path}")));
        }
        // BEST EFFORT: the text may hold a data key in base64. It is wiped
        // when it goes; what serde_json copied out of it is not.
        let text = Zeroizing::new(
            response
                .text()
                .await
                .map_err(|_| unavailable(format!("OpenBao's answer to {path} was cut off")))?,
        );
        if text.is_empty() {
            return Ok(Answer {
                status,
                json: Value::Null,
            });
        }
        let json = serde_json::from_str(&text).map_err(|_| unusable(path))?;
        Ok(Answer { status, json })
    }

    async fn login(&self) -> Result<String, ProviderError> {
        let (mount, role, token_file) = match &self.auth {
            OpenBaoAuth::Token { token } => return Ok(token.clone()),
            OpenBaoAuth::Kubernetes {
                mount,
                role,
                token_file,
            } => (mount, role, token_file),
        };
        let path = format!("auth/{mount}/login");
        let jwt = tokio::fs::read_to_string(token_file)
            .await
            .map_err(|_| unavailable("cannot read the ServiceAccount token file".into()))?;
        let body = to_json(&LoginBody {
            role,
            jwt: jwt.trim(),
        });
        let answer = self.call(Method::POST, &path, None, Some(body)).await?;
        if answer.status != 200 {
            return Err(refused(answer.status, path));
        }
        let token = answer
            .json
            .pointer("/auth/client_token")
            .and_then(Value::as_str);
        let lease = js_number(answer.json.pointer("/auth/lease_duration"));
        let Some(token) = token.filter(|t| !t.is_empty() && lease.is_finite()) else {
            return Err(unusable(&path));
        };
        let mut session = self.session();
        session.token = Some(token.to_owned());
        // Milliseconds since the epoch fit an f64 exactly for 285 000 years.
        #[allow(clippy::cast_precision_loss)]
        let now = (self.clock)() as f64;
        session.expires_at = now + lease * 1000.0;
        Ok(token.to_owned())
    }

    async fn current_token(&self) -> Result<String, ProviderError> {
        let login = {
            let mut session = self.session();
            #[allow(clippy::cast_precision_loss)]
            let now = (self.clock)() as f64;
            if let Some(token) = &session.token
                && now < session.expires_at - RENEW_MARGIN_MS
            {
                return Ok(token.clone());
            }
            session.login.get_or_insert_with(Login::default).clone()
        };
        let result = login.get_or_init(|| self.login()).await.clone();
        let mut session = self.session();
        if session
            .login
            .as_ref()
            .is_some_and(|l| Arc::ptr_eq(l, &login))
        {
            session.login = None;
        }
        result
    }

    async fn authed(
        &self,
        method: Method,
        path: &str,
        body: Option<String>,
        accept: &[u16],
    ) -> Result<Answer, ProviderError> {
        let mut attempt = 0;
        loop {
            let token = self.current_token().await?;
            let answer = self
                .call(method.clone(), path, Some(&token), body.clone())
                .await?;
            if accept.contains(&answer.status) {
                return Ok(answer);
            }
            if answer.status == 403
                && matches!(self.auth, OpenBaoAuth::Kubernetes { .. })
                && attempt == 0
            {
                self.session().token = None;
                attempt += 1;
                continue;
            }
            return Err(refused(answer.status, path));
        }
    }

    fn transit(&self, op: &str) -> String {
        format!("{}/{op}/{}", self.transit_mount, self.key_name)
    }

    /// A fresh data key and its wrapped form.
    pub(super) async fn datakey(&self) -> Result<(DataKey, String), ProviderError> {
        self.operation(async {
            let path = self.transit("datakey/plaintext");
            let answer = self
                .authed(Method::POST, &path, Some("{}".into()), &[200, 204])
                .await?;
            let plaintext = answer
                .json
                .pointer("/data/plaintext")
                .and_then(Value::as_str);
            let ciphertext = answer
                .json
                .pointer("/data/ciphertext")
                .and_then(Value::as_str);
            let (Some(plaintext), Some(ciphertext)) = (plaintext, ciphertext) else {
                return Err(unusable(&path));
            };
            let key = DataKey::from_slice(&Zeroizing::new(node_base64(plaintext)))
                .ok_or_else(|| unusable(&path))?;
            Ok((key, ciphertext.to_owned()))
        })
        .await
    }

    /// One call for the whole batch; `None` for an entry OpenBao could not
    /// decrypt. An empty batch asks nothing, so it leaves the gauge alone.
    pub(super) async fn decrypt(
        &self,
        ciphertexts: &[String],
    ) -> Result<Vec<Option<DataKey>>, ProviderError> {
        if ciphertexts.is_empty() {
            return Ok(Vec::new());
        }
        self.operation(async {
            let path = self.transit("decrypt");
            // A bad entry must not fail the page: with
            // partial_failure_response_code the good ones come back 200 with a
            // per-item `error` beside them. When EVERY entry fails OpenBao
            // still answers 400, with the results. A 400 WITHOUT them is a
            // refusal of the whole call and stays one.
            let body = to_json(&DecryptBody {
                batch_input: batch(ciphertexts),
                partial_failure_response_code: 200,
            });
            let answer = self
                .authed(Method::POST, &path, Some(body), &[200, 400])
                .await?;
            let results = answer
                .json
                .pointer("/data/batch_results")
                .and_then(Value::as_array)
                .filter(|results| results.len() == ciphertexts.len());
            let Some(results) = results else {
                return Err(if answer.status == 400 {
                    refused(400, path)
                } else {
                    unusable(&path)
                });
            };
            results
                .iter()
                .map(|result| {
                    let plaintext = result.get("plaintext");
                    if truthy(result.get("error")) || !truthy(plaintext) {
                        return Ok(None);
                    }
                    // `Buffer.from(<not a string>, "base64")` throws, and the
                    // original reports the throw by its name only.
                    let plaintext = plaintext
                        .and_then(Value::as_str)
                        .ok_or_else(|| unavailable("decrypt: TypeError".into()))?;
                    Ok(DataKey::from_slice(&Zeroizing::new(node_base64(plaintext))))
                })
                .collect()
        })
        .await
    }

    /// Re-wrap under the newest key version. An entry OpenBao would not
    /// rewrap is a refusal that names its position.
    pub(super) async fn rewrap(
        &self,
        ciphertexts: &[String],
    ) -> Result<Vec<String>, ProviderError> {
        if ciphertexts.is_empty() {
            return Ok(Vec::new());
        }
        self.operation(async {
            let path = self.transit("rewrap");
            let body = to_json(&RewrapBody {
                batch_input: batch(ciphertexts),
            });
            let answer = self
                .authed(Method::POST, &path, Some(body), &[200, 204])
                .await?;
            let results = answer
                .json
                .pointer("/data/batch_results")
                .and_then(Value::as_array)
                .filter(|results| results.len() == ciphertexts.len())
                .ok_or_else(|| unusable(&path))?;
            results
                .iter()
                .enumerate()
                .map(|(i, result)| {
                    result
                        .get("ciphertext")
                        .and_then(Value::as_str)
                        .filter(|c| !c.is_empty() && !truthy(result.get("error")))
                        .map(str::to_owned)
                        .ok_or_else(|| refused(400, format!("{path}[{i}]")))
                })
                .collect()
        })
        .await
    }

    /// An authenticated no-op (`auth/token/lookup-self`), for the
    /// reachability gauge.
    pub(super) async fn probe(&self) -> Result<(), ProviderError> {
        self.operation(async {
            self.authed(Method::GET, "auth/token/lookup-self", None, &[200, 204])
                .await
                .map(|_| ())
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn request_bodies_are_the_bytes_the_original_sends() {
        // `JSON.stringify` of the objects openbao.ts builds, key order included.
        assert_eq!(
            to_json(&LoginBody {
                role: "theta-backend",
                jwt: "sa-jwt-1"
            }),
            r#"{"role":"theta-backend","jwt":"sa-jwt-1"}"#
        );
        let wrapped = ["vault:v1:a".to_owned(), "vault:v1:b".to_owned()];
        assert_eq!(
            to_json(&DecryptBody {
                batch_input: batch(&wrapped),
                partial_failure_response_code: 200
            }),
            r#"{"batch_input":[{"ciphertext":"vault:v1:a"},{"ciphertext":"vault:v1:b"}],"partial_failure_response_code":200}"#
        );
        assert_eq!(
            to_json(&RewrapBody {
                batch_input: batch(&wrapped[..1])
            }),
            r#"{"batch_input":[{"ciphertext":"vault:v1:a"}]}"#
        );
    }

    #[test]
    fn a_lease_is_read_the_way_number_reads_it() {
        assert_eq!(js_number(Some(&json!(3600))), 3600.0);
        assert_eq!(js_number(Some(&json!("3600"))), 3600.0);
        assert_eq!(js_number(Some(&json!(null))), 0.0);
        assert!(js_number(None).is_nan());
        assert!(js_number(Some(&json!("soon"))).is_nan());
        assert!(js_number(Some(&json!({}))).is_nan());
    }

    #[test]
    fn truthiness_is_javascripts() {
        for falsy in [json!(null), json!(""), json!(0), json!(false)] {
            assert!(!truthy(Some(&falsy)), "{falsy}");
        }
        assert!(!truthy(None));
        for truthy_value in [json!("x"), json!(1), json!(true), json!([]), json!({})] {
            assert!(truthy(Some(&truthy_value)), "{truthy_value}");
        }
    }
}
