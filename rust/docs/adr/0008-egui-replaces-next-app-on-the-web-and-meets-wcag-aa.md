# egui replaces next-app on the web, and its web build meets WCAG 2.1 AA

**Status: superseded** by [ADR 0009](0009-dioxus-replaces-next-app-on-the-web-egui-stays-on-the-desktop.md) on the same day (2026-12-08): Dioxus, not egui, replaces `next-app` on the web, and the egui web build gets no accessibility work. What still stands from this record: slices build their frontend screens alongside the backend ([#97](https://github.com/jonasbove/theta/issues/97)), now in both Dioxus web and egui desktop.

The egui web build is the replacement for `next-app` in the browser, not only a desktop client, and the accessibility gap that [ADR 0004](0004-egui-as-a-parallel-wasm-first-client.md) recorded as its main risk is to be closed, not accepted: every egui screen must meet WCAG 2.1 AA and the house rules in [`CONVENTIONS.md`](../../../CONVENTIONS.md#accessibility-rules-ci-enforces) before it can stand in for the page it replaces. This is the owner's decision on [#14](https://github.com/jonasbove/theta/issues/14) (2026-12-08). It amends ADR 0004's consequence "the web build cannot meet it today": that remains true today, and is now work to do rather than a reason to stop at the desktop.

The same decision ends backend-only runs ([#97](https://github.com/jonasbove/theta/issues/97)): from now on a slice also builds its egui screen(s) in `theta-egui` on `theta-client`, wasm32-compatible, with state and logic tests, and the wasm build and those tests are gates. Slices already merged get egui tickets of their own under #97.

## How the gap is closed

Not decided yet; the accessibility epic ([#101](https://github.com/jonasbove/theta/issues/101)) starts with a spike ([#102](https://github.com/jonasbove/theta/issues/102)) that builds a working prototype on the login and the folders screens and compares:

- **AccessKit with a web adapter.** egui already produces AccessKit tree updates, but eframe's web runner discards them (see the egui crate's README).
- **A hidden DOM/ARIA layer** kept in step with egui's widget tree, with the canvas hidden from assistive technology.

Either way the spike covers keyboard and focus, real screen readers (NVDA, VoiceOver, Orca), contrast, zoom and forced colours, and what of upstream's gate in `scripts/a11y` can run against the egui build. The path it picks is recorded by amending this ADR. Until then, egui screens use AccessKit-friendly widgets with labels, so whichever path is chosen has names and roles to expose.

## Consequences

- Frontend parity rows are not done until the screen passes the accessibility gate the epic builds; that gate is added to the frontend definition of done in `PARITY.md` when it exists.
- [#13](https://github.com/jonasbove/theta/issues/13) keeps its full scope: the front door serves the egui web build from the API's own origin, which the cookie session needs (ADR 0004).
- The cost is real and front-loaded: a canvas UI has to publish its own accessibility tree, and every screen pays for it. The alternative, keeping `next-app` on the web and egui on the desktop only, was considered and rejected by the owner.
