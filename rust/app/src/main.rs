mod original;
mod port;
mod units;
mod web;

use std::net::SocketAddr;

use axum::serve::ListenerExt;
use original::shutdown_signal;

#[tokio::main]
async fn main() {
    original::report_fallbacks();
    let original = original::Original::start().await;
    port::init(original.clone()).await;
    let app = web::add(units::router()).with_state(original.clone());
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    // The original's own setting and default (`HOST`, 127.0.0.1): the port's
    // dev-key guard takes a loopback HOST to mean "not reachable from the
    // network", which is only true if this socket honours it too.
    let host: std::net::IpAddr = match std::env::var("HOST").ok().as_deref() {
        None | Some("") | Some("localhost") => std::net::Ipv4Addr::LOCALHOST.into(),
        Some(host) => host.parse().expect("HOST is an IP address or localhost"),
    };
    let listener = tokio::net::TcpListener::bind(SocketAddr::from((host, port)))
        .await
        .expect("binding the port");
    let listener = listener.tap_io(|tcp| {
        let _ = tcp.set_nodelay(true);
    });
    // With the peer's address: an anonymous request is rate-limited under the
    // client address, which starts from the socket (`port::peer`).
    let app = app.into_make_service_with_connect_info::<SocketAddr>();
    let serving = axum::serve(listener, app).with_graceful_shutdown(shutdown_signal());
    tokio::select! {
        served = std::future::IntoFuture::into_future(serving) => served.expect("serving"),
        () = async {
            shutdown_signal().await;
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        } => {}
    }
    original.stop();
}
