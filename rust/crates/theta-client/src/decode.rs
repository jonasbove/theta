use serde::de::DeserializeOwned;
use theta_types::{Envelope, ErrorEnvelope, ErrorField};

/// Why a call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    /// The server refused, with its error envelope.
    Api {
        status: u16,
        /// Stable and machine-readable: `notFound`, `invalidCredentials`, …
        code: String,
        /// Localized by the server; show it as is.
        message: String,
        fields: Vec<ErrorField>,
        /// Seconds.
        retry_after: Option<i64>,
        request_id: String,
    },
    /// No response: DNS, refused connection, timeout, or a CORS refusal
    /// (which a browser reports only as a failed fetch).
    Network(String),
    /// A response that is not the contract's shape, e.g. a proxy's HTML page.
    Decode { status: u16, detail: String },
}

impl ApiError {
    pub fn code(&self) -> Option<&str> {
        match self {
            Self::Api { code, .. } => Some(code),
            _ => None,
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Api {
                status,
                code,
                message,
                ..
            } => write!(f, "{message} ({code}, HTTP {status})"),
            Self::Network(detail) => write!(f, "network error: {detail}"),
            Self::Decode { status, detail } => {
                write!(f, "unexpected response (HTTP {status}): {detail}")
            }
        }
    }
}

impl std::error::Error for ApiError {}

/// Decodes a `{data, meta}` success or an `{error, meta}` failure.
pub fn decode_envelope<T: DeserializeOwned>(status: u16, body: &[u8]) -> Result<T, ApiError> {
    if !is_success(status) {
        return Err(decode_error(status, body));
    }
    serde_json::from_slice::<Envelope<T>>(body)
        .map(|envelope| envelope.data)
        .map_err(|err| ApiError::Decode {
            status,
            detail: err.to_string(),
        })
}

/// For 204s: any 2xx is success and the body is not read.
pub fn decode_empty(status: u16, body: &[u8]) -> Result<(), ApiError> {
    if is_success(status) {
        Ok(())
    } else {
        Err(decode_error(status, body))
    }
}

fn is_success(status: u16) -> bool {
    (200..300).contains(&status)
}

fn decode_error(status: u16, body: &[u8]) -> ApiError {
    match serde_json::from_slice::<ErrorEnvelope>(body) {
        Ok(envelope) => ApiError::Api {
            status,
            code: envelope.error.code,
            message: envelope.error.message,
            fields: envelope.error.fields.unwrap_or_default(),
            retry_after: envelope.error.retry_after,
            request_id: envelope.meta.request_id,
        },
        Err(err) => ApiError::Decode {
            status,
            detail: err.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use theta_types::{AuthenticatedSession, DocumentFolder, Me};

    use super::*;

    macro_rules! fixture {
        ($name:literal) => {
            include_bytes!(concat!("../../theta-types/tests/fixtures/", $name)).as_slice()
        };
    }

    #[test]
    fn login_success() {
        let session: AuthenticatedSession =
            decode_envelope(201, fixture!("login_native.json")).unwrap();
        assert_eq!(
            crate::Session::from_login(&session),
            crate::Session::Bearer("k1.REDACTED".into())
        );

        let session: AuthenticatedSession =
            decode_envelope(201, fixture!("login_browser.json")).unwrap();
        assert_eq!(crate::Session::from_login(&session), crate::Session::Cookie);
    }

    #[test]
    fn wrong_password_is_401_invalid_credentials() {
        let err = decode_envelope::<AuthenticatedSession>(
            401,
            fixture!("error_invalid_credentials.json"),
        )
        .unwrap_err();
        assert_eq!(err.code(), Some("invalidCredentials"));
        assert_eq!(
            err.to_string(),
            "Forkert brugernavn eller adgangskode. (invalidCredentials, HTTP 401)"
        );
        let ApiError::Api {
            request_id,
            fields,
            retry_after,
            ..
        } = err
        else {
            panic!("not Api")
        };
        assert_eq!(request_id, "req_gmIWGCjXjytu");
        assert!(fields.is_empty());
        assert_eq!(retry_after, None);
    }

    #[test]
    fn missing_client_header_is_403() {
        let err = decode_empty(403, fixture!("error_client_header.json")).unwrap_err();
        assert_eq!(err.code(), Some("clientHeaderRequired"));
    }

    #[test]
    fn localized_404() {
        let da = decode_envelope::<Vec<DocumentFolder>>(404, fixture!("error_not_found_da.json"))
            .unwrap_err();
        let en = decode_envelope::<Vec<DocumentFolder>>(404, fixture!("error_not_found_en.json"))
            .unwrap_err();
        assert!(matches!(&da, ApiError::Api { message, .. } if message == "Blev ikke fundet."));
        assert!(matches!(&en, ApiError::Api { message, .. } if message == "Not found."));
    }

    #[test]
    fn me_null_means_signed_out() {
        assert_eq!(
            decode_envelope::<Option<Me>>(200, fixture!("me_signed_out.json")).unwrap(),
            None
        );
        let me = decode_envelope::<Option<Me>>(200, fixture!("me.json"))
            .unwrap()
            .unwrap();
        assert_eq!(me.email, "mette@theta.test");
    }

    #[test]
    fn folders() {
        let folders: Vec<DocumentFolder> =
            decode_envelope(200, fixture!("folders_schema_sample.json")).unwrap();
        assert_eq!(folders.len(), 2);
    }

    #[test]
    fn logout_204_has_no_body() {
        assert_eq!(decode_empty(204, b""), Ok(()));
    }

    #[test]
    fn a_non_json_error_body_is_a_decode_error_not_a_panic() {
        let err = decode_envelope::<Option<Me>>(502, b"<html>Bad Gateway</html>").unwrap_err();
        assert!(matches!(err, ApiError::Decode { status: 502, .. }));
        let err = decode_envelope::<Option<Me>>(200, b"<html></html>").unwrap_err();
        assert!(matches!(err, ApiError::Decode { status: 200, .. }));
    }
}
