# Dioxus replaces next-app on the web; egui stays on the desktop

Theta gets two Rust frontends, both built and both in CI, over the shared `theta-types` and `theta-client` crates:

- **Web: Dioxus replaces `next-app`.** A new fullstack crate, `rust/crates/theta-web`, renders on the server and hydrates to WebAssembly, so the browser gets a real DOM. Theta's web parity target is `next-app`.
- **Desktop: egui stays** as the native app (`theta-egui`), with screen-reader names and roles through AccessKit, which egui supports on native platforms.

This is the owner's decision of 2026-12-08 on [#14](https://github.com/jonasbove/theta/issues/14). It supersedes the web half of [ADR 0008](0008-egui-replaces-next-app-on-the-web-and-meets-wcag-aa.md) (egui on the web) and amends [ADR 0004](0004-egui-as-a-parallel-wasm-first-client.md): egui is no longer the web replacement.

## Why

- **A real DOM.** Upstream's WCAG 2.1 AA gates (`scripts/a11y`: axe on rendered pages, contrast, the checklist and its ratchets) and its Playwright end-to-end tests apply to a Dioxus page as they do to a `next-app` page. A canvas UI would need its own accessibility tree first, and every screen would pay for it.
- **Server-side rendering** gives crawlers and link previews real HTML (Open Graph cards), which ADR 0004 listed as having no egui equivalent.
- **Axum-native.** Dioxus fullstack serves through axum 0.8, the same as the front door (`rust/app`), so the web build is served from the API's own origin, which the cookie session needs, and its server functions sit beside the wired routes.

## Version

`dioxus` is pinned exactly to `=0.7.10` (released 2026-07-30, the newest stable; 0.8 is still in alpha), with the matching `dioxus-cli` 0.7.10 for builds. An upgrade is a ticket of its own.

## Consequences

- **The frontend parity gate** is upstream's own frontend suites run against the Dioxus build: the Playwright end-to-end specs for a flow, and the axe/WCAG checks in `scripts/a11y` with their ratchets. They are to the web what `app replay` is to the backend; how they run is in [`rust-port.md`](../rust-port.md#the-frontend-gates). Where no upstream spec covers a flow, the slice writes one, runs it against `next-app` first (it must pass there) and then against Dioxus.
- **Every slice** ports its backend routes and builds the matching screen in Dioxus web (gated by the end-to-end and accessibility checks for that flow) and in egui desktop (gated by state and logic tests and AccessKit labels). The native egui build, and the Dioxus web (wasm) and server builds, are gates. Until the Dioxus tracer ([#102](https://github.com/jonasbove/theta/issues/102)) lands, slices skip the frontend part and file a follow-up ticket.
- **`PARITY.md`** reports the frontend as two columns, `web (dioxus)` and `desktop (egui)`, each with its own percentage.
- **The egui web build** keeps compiling for `wasm32-unknown-unknown` for now but is no longer a product target and gets no accessibility work; removing that target is a later cleanup ticket.
- **[#13](https://github.com/jonasbove/theta/issues/13)**: serving the web build same-origin from the front door is done by the tracer for Dioxus.
- **Mobile**: decided the same day in [ADR 0010](0010-platforms-egui-on-desktop-dioxus-on-web-and-mobile.md): Dioxus mobile replaces the Expo app, and egui is the desktop app only.

## Considered Options

- **egui on the web with an accessibility layer** (ADR 0008, the spike as first written): rejected by the owner; a canvas plus a mirrored DOM/ARIA layer or an AccessKit web adapter is costly on every screen and still leaves SEO unanswered.
- **Keep `next-app` on the web**: rejected; the port's aim is Rust end to end.
