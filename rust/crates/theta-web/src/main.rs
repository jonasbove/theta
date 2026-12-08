//! The binary `dx` builds: the wasm client (feature `web`) and, for `dx`'s
//! own fullstack build, a server. The front door serves the real thing.
fn main() {
    dioxus::launch(theta_web::App);
}
