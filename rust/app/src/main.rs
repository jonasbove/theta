mod original;
mod port;
mod units;

use std::net::SocketAddr;

use axum::serve::ListenerExt;
use original::shutdown_signal;

#[tokio::main]
async fn main() {
    original::report_fallbacks();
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
    // BOUND BEFORE THE ORIGINAL STARTS (#133). A PORT probed free and let go
    // could be taken in the seconds the original takes to boot, and a bind
    // that failed then left the original running with nobody to stop it.
    // Connections wait in the backlog until the original answers and the
    // router serves, so the first answer (not an open port) means both are up.
    let listener = match (port, original::port_range()) {
        // PORT=0 within THETA_PORT_RANGE: a port of the range, claimed by the
        // bind itself, so nothing can take it in between.
        (0, Some((from, to))) => {
            let mut bound = None;
            for _ in 0..256 {
                let candidate = original::random_port(from, to);
                if let Ok(listener) =
                    tokio::net::TcpListener::bind(SocketAddr::from((host, candidate))).await
                {
                    bound = Some(listener);
                    break;
                }
            }
            bound.unwrap_or_else(|| {
                panic!("binding the port: none free in THETA_PORT_RANGE={from}-{to}")
            })
        }
        _ => tokio::net::TcpListener::bind(SocketAddr::from((host, port)))
            .await
            .expect("binding the port"),
    };
    // PORT=0: the system picks a free port as it binds, so nobody can take it
    // in between (#133); the one who asked reads which from this line.
    if port == 0 {
        eprintln!(
            "front door: listening on {}",
            listener.local_addr().expect("the bound address")
        );
    }
    let original = original::Original::start().await;
    port::init(original.clone()).await;
    let app = units::router().with_state(original.clone());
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
