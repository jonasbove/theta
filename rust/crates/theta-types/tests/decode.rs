//! Decoding against bodies captured from the dev server (see fixtures/README.md).
#![allow(clippy::unwrap_used)]

use theta_types::{
    AuthenticatedSession, DocumentFolder, Envelope, ErrorEnvelope, LoginRequest, Me, PageEnvelope,
};

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("fixtures/", $name))
    };
}

#[test]
fn login_without_origin_carries_a_token() {
    let env: Envelope<AuthenticatedSession> =
        serde_json::from_str(fixture!("login_native.json")).unwrap();
    assert_eq!(env.data.session_id, 707_103_179_789_439);
    assert_eq!(env.data.token.as_deref(), Some("k1.REDACTED"));
    assert_eq!(env.data.user.id, 376_028_438_910_101);
    assert_eq!(env.data.user.display_name(), "Mette Jensen");
    assert!(env.data.user.can.create_group);
    assert_eq!(env.data.user.badges.unread_notification_count, 5);
    assert_eq!(env.meta.request_id, "req_cray1R5TT39s");
}

#[test]
fn login_with_origin_has_no_token() {
    let env: Envelope<AuthenticatedSession> =
        serde_json::from_str(fixture!("login_browser.json")).unwrap();
    assert_eq!(env.data.token, None);
    assert_eq!(env.data.user.email, "mette@theta.test");
}

#[test]
fn me_signed_in_and_signed_out() {
    let env: Envelope<Option<Me>> = serde_json::from_str(fixture!("me.json")).unwrap();
    assert_eq!(env.data.unwrap().locale, None);
    assert_eq!(env.meta.poll_after_ms, Some(15_000));

    let env: Envelope<Option<Me>> = serde_json::from_str(fixture!("me_signed_out.json")).unwrap();
    assert_eq!(env.data, None);
}

#[test]
fn display_name_falls_back_to_email() {
    let me: Me = serde_json::from_str(r#"{"id":1,"name":null,"email":"a@b.test"}"#).unwrap();
    assert_eq!(me.display_name(), "a@b.test");
}

#[test]
fn error_envelopes() {
    let env: ErrorEnvelope =
        serde_json::from_str(fixture!("error_invalid_credentials.json")).unwrap();
    assert_eq!(env.error.code, "invalidCredentials");
    assert_eq!(env.error.message, "Forkert brugernavn eller adgangskode.");
    assert_eq!(env.error.fields, None);
    assert_eq!(env.error.retry_after, None);

    let env: ErrorEnvelope = serde_json::from_str(fixture!("error_not_found_en.json")).unwrap();
    assert_eq!(
        (env.error.code.as_str(), env.error.message.as_str()),
        ("notFound", "Not found.")
    );

    let env: ErrorEnvelope = serde_json::from_str(fixture!("error_client_header.json")).unwrap();
    assert_eq!(env.error.code, "clientHeaderRequired");
}

#[test]
fn error_with_fields_retry_after_and_an_unknown_code() {
    let env: ErrorEnvelope = serde_json::from_str(
        r#"{"error":{"code":"someFutureCode","message":"x","retryAfter":30,"extra":1,
            "fields":[{"path":"login","code":"validationFailed","message":"Skal udfyldes."}]},
            "meta":{"requestId":"req_1"}}"#,
    )
    .unwrap();
    assert_eq!(env.error.code, "someFutureCode");
    assert_eq!(env.error.retry_after, Some(30));
    assert_eq!(env.error.fields.unwrap()[0].path, "login");
}

#[test]
fn paged_collection() {
    let env: PageEnvelope<serde::de::IgnoredAny> =
        serde_json::from_str(fixture!("rules_page_empty.json")).unwrap();
    assert!(env.data.is_empty());
    assert_eq!(env.page.limit, 20);
    assert!(!env.page.has_more);
    assert_eq!(env.page.next_cursor, None);
}

#[test]
fn document_folders() {
    let env: Envelope<Vec<DocumentFolder>> =
        serde_json::from_str(fixture!("folders_empty.json")).unwrap();
    assert!(env.data.is_empty());

    let env: Envelope<Vec<DocumentFolder>> =
        serde_json::from_str(fixture!("folders_schema_sample.json")).unwrap();
    assert_eq!(env.data.len(), 2);
    assert_eq!(env.data[0].name, "Referater");
    assert_eq!(env.data[0].document_count, 3);
}

#[test]
fn login_request_shape() {
    let body = LoginRequest {
        login: "a@b.test".into(),
        password: "pw".into(),
    };
    assert_eq!(
        serde_json::to_string(&body).unwrap(),
        r#"{"login":"a@b.test","password":"pw"}"#
    );
}
