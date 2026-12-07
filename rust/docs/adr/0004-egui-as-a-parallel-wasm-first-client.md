# The egui frontend grows as a parallel client and must always build for wasm32

The egui app is a second client of the same `/api/v1`, living beside `next-app` until it can replace it, and every crate it is made of must compile for `wasm32-unknown-unknown` from the first commit: non-blocking HTTP, no `std::fs`, threads or tokio in UI code, and a wasm build in CI. We chose a parallel client because an immediate-mode canvas UI cannot take over a Next.js app one page at a time the way the backend takes over routes. We chose wasm-first because Theta is a web app: the browser build is the replacement, the desktop build is a bonus, and browser compatibility is far cheaper to keep than to retrofit.

## Consequences

- In a browser the session is the HttpOnly cookie (the server withholds the token from requests that carry `Origin`), so the web build must be served from the API's own origin; on the desktop it is the bearer token.
- egui paints into one canvas and eframe's web runner does not publish an accessibility tree. Upstream enforces WCAG 2.1 AA; the web build cannot meet it today. This is the main risk to "egui replaces next-app" and is recorded in the egui crate's README.
- Server-rendered things (Open Graph cards for crawlers, the pages the Expo shell shows in WebViews) have no egui equivalent and need their own answer.
