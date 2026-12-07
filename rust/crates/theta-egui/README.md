# theta-egui

egui front end for Theta: login, a home header from `/me`, log out, and one
data view (`GET /api/v1/groups/{ref}/documents/folders`). A skeleton for the
Rust port, not a replacement for `next-app` yet.

## Run

Native (Linux, X11 or Wayland), against a server on `http://localhost:4000`:

```sh
cargo run -p theta-egui
```

Web, from this directory (`trunk` 0.22 and `wasm-bindgen` CLI 0.2.130; the
workspace pins the `wasm-bindgen` crate to the same version):

```sh
trunk serve          # http://localhost:8080, proxies /api/ to localhost:4000
```

The backend must also list the page's origin, exactly as the browser shows it,
in `CORS_ORIGINS` (`backend/.env`), e.g. `CORS_ORIGINS=http://localhost:8080`.
Without it every mutation, login included, is refused with 403
`clientHeaderRequired` ("Anmodningen kommer fra et ukendt sted."): trunk's
proxy rewrites `Host`, so the server's `Origin`-equals-`Host` check fails and
only the allow-list can pass it.

Serving the page from one origin and calling the API on another does NOT work
today, with or without `CORS_ORIGINS`: the server's CORS `allowedHeaders` are
`Content-Type, Accept, X-CSRF-Token`, so the preflight for the required
`X-Theta-Client` header fails. Keep the page and `/api/v1` on one origin.

## Sessions

- Native: the token from the login body, sent as `Authorization: Bearer`.
- Web: the server sends no token to a request with an `Origin` header. The
  HttpOnly `_t` cookie is the session; requests use `credentials: "include"`,
  and on start-up the app asks `/me` whether a session already exists.

## Language

The UI has Danish and English string tables (`src/i18n.rs`). Greenlandic can be
chosen but shows the Danish strings for now. Server-written messages follow the
account's saved locale, then the `theta_locale` cookie, then Danish; the server
ignores `Accept-Language`. Native sends that cookie itself. A web page cannot
set a `Cookie` header, so on web the picker changes only the UI's own strings
until the app writes `theta_locale` through `document.cookie` or saves the
locale with `PATCH /me`.

## Accessibility: what egui can and cannot do

Upstream enforces WCAG 2.1 AA. This is the main known risk of replacing
`next-app` with egui.

Native:
- AccessKit is enabled (`eframe` feature `accesskit`), so widgets are exposed
  to platform screen readers (AT-SPI/Orca on Linux, UI Automation, VoiceOver).
- Every input has a visible label tied to it with `labelled_by`. Errors start
  with the word "Fejl:"/"Error:" instead of relying on red. Enter submits, and
  the focus outline is widened to 2 px. Tab order and Ctrl +/- zoom are egui
  defaults. All of this is implemented but has not been exercised by hand yet.

Web:
- egui paints into one `<canvas>`. There is no DOM for the widgets, so
  browser assistive technology sees a single opaque element: no roles, names,
  headings, landmarks or form semantics.
- eframe 0.38 does not ship AccessKit output on the web: its web runner
  discards the update (`accesskit_update: _, // not currently implemented` in
  `eframe/src/web/app_runner.rs`). The `web_screen_reader` feature is a
  stopgap that speaks egui's own event descriptions through the browser's
  speech synthesis when the app turns it on; it is not screen-reader support.
- Also absent on a canvas: browser text zoom and reflow (WCAG 1.4.4, 1.4.10),
  user style sheets and forced-colours mode, find-in-page, password managers
  and autofill (WCAG 1.3.5), browser translation, and native text selection.
- Consequence: the web build cannot meet WCAG 2.1 AA (1.3.1, 4.1.2 at least)
  until egui exposes an accessibility tree in the browser. Check the upstream
  status before relying on it; nothing in this crate works around it.

Not done here: neither build has been driven by a person or a screen reader,
and contrast was not measured against 1.4.3.
