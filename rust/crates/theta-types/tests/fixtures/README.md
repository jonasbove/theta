Captured from the dev server (seeded data, `mette@theta.test`) on 2026-12-07,
with the session token redacted. Exceptions, built by hand because the seed has
no such rows or the capture was partial:

- `folders_schema_sample.json`: written from the `DocumentFolder` schema (no seeded group has folders).
- `login_browser.json`: `login_native.json` minus `token`, which is what the server
  returned (verified) for a request carrying an `Origin` header.
- `me.json`: the `user` object of the login response in a `/me` envelope.
