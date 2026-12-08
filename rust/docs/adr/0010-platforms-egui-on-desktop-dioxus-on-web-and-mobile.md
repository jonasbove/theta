# The platforms: egui on the desktop, Dioxus on the web and on mobile

This refines [ADR 0009](0009-dioxus-replaces-next-app-on-the-web-egui-stays-on-the-desktop.md). It is the owner's decision of 2026-12-08, and it settles the mobile question that ADR 0009 left open.

- **egui** is the native desktop app on macOS, Windows, Linux and FreeBSD. Screen readers get names and roles through AccessKit.
- **Dioxus** covers the web, Android, iOS and iPadOS. Dioxus mobile replaces the Expo app (`mobile/`). Its parity target is what the Expo app does today.

## Why

- **egui on mobile is rough.** IME and soft-keyboard handling, safe areas and AccessKit on mobile platforms are all weak. Theta's mobile users type in Danish and Greenlandic and rely on platform screen readers.
- **Dioxus mobile renders through the system webview.** It gets a real DOM, the platform's own screen readers (TalkBack, VoiceOver), and the screens and components already built for `theta-web`. One component tree then serves the web and both mobile platforms.

## Consequences

- **`PARITY.md`** reports three frontend columns: `web (dioxus)`, `mobile (dioxus)` and `desktop (egui)`.
- **Expo-only native features are now in scope for mobile** and get rows: push through FCM and APNs (replacing Expo push), the MitID app handoff, camera and media, deep links, and calls. Rows marked mobile-only `n/a` earlier are re-evaluated.
- **The mobile work is an epic of its own, blocked on the Dioxus web tracer.** It covers:
  - Android and iOS/iPadOS shells that reuse `theta-web` components
  - the native glue
  - CI: an Android build on Linux and an iOS build on a macOS runner
- **Human gates.** Signing, App Store and Play accounts, and push credentials need the owner (`ready-for-human`).
- **Desktop CI** builds and tests egui on Ubuntu, macOS and Windows runners, and builds it on FreeBSD in a VM job (build-only at first).
