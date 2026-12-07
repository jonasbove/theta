//! Native round trip against a running server: login, /me, folders, a 404, logout.
//!
//! ```sh
//! THETA_LOGIN=mette@theta.test THETA_PASSWORD=theta-test-1234 \
//!   cargo run -p theta-client --example login
//! ```
//! `THETA_BASE_URL` (default http://localhost:4000), `THETA_GROUP` (a group id
//! or slug) and `THETA_LOCALE` (da|en|kl) are optional. Never prints the token.

use std::time::Duration;

use theta_client::{ApiError, Client, Locale, Pending, Session};

/// Blocking is fine in a command-line example; a UI polls once per frame instead.
fn wait<T>(mut pending: Pending<T>) -> Result<T, ApiError> {
    loop {
        if let Some(result) = pending.poll() {
            return result;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    let login = env("THETA_LOGIN").ok_or("set THETA_LOGIN")?;
    let password = env("THETA_PASSWORD").ok_or("set THETA_PASSWORD")?;
    let base = env("THETA_BASE_URL").unwrap_or_else(|| "http://localhost:4000".to_owned());

    let mut client = Client::new(&base);
    client.set_locale(match env("THETA_LOCALE").as_deref() {
        Some("en") => Some(Locale::En),
        Some("kl") => Some(Locale::Kl),
        Some("da") => Some(Locale::Da),
        _ => None,
    });

    match wait(client.login(&login, "definitely-not-the-password")) {
        Err(err) => println!("wrong password -> {err}"),
        Ok(_) => return Err("a wrong password was accepted".into()),
    }

    let session = wait(client.login(&login, &password))?;
    let carrier = Session::from_login(&session);
    println!(
        "login ok: session {} expires {} carrier {carrier:?}",
        session.session_id, session.expires_at
    );
    client.set_session(Some(carrier));

    let me = wait(client.me())?.ok_or("/me says signed out right after login")?;
    println!("me: {} <{}> id {}", me.display_name(), me.email, me.id);

    if let Some(group) = env("THETA_GROUP") {
        match wait(client.document_folders(&group)) {
            Ok(folders) => println!("folders of {group}: {folders:?}"),
            Err(err) => println!("folders of {group} -> {err}"),
        }
    }
    match wait(client.document_folders("no-such-group")) {
        Err(err) => println!("unknown group -> {err}"),
        Ok(_) => return Err("an unknown group had folders".into()),
    }

    wait(client.logout())?;
    println!(
        "logout ok; /me now: {:?}",
        wait(client.me())?.map(|me| me.email)
    );
    Ok(())
}
