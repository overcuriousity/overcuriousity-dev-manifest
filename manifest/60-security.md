# 60 · Security

Applies to: web, tui, cli.

## Headers

- MUST SEC-01 [web]: every HTML response carries exactly this CSP (reference: `oc_kit::security::secure`):

  `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; manifest-src 'self'; worker-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'`

- MUST SEC-02 [web]: also `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer` (`same-origin` over plain http), `Cross-Origin-Opener-Policy: same-origin`, HSTS when `public_url` is https, and `Cache-Control: no-store` on authenticated responses.
- NEVER SEC-03 [web]: `style=` attributes. Dynamic sizes go through the CSSOM.
- NEVER SEC-04 [web]: inline `<script>` or `on*=` attributes.
- NEVER SEC-05 [web]: `unsafe-inline`, `unsafe-eval` or `unsafe-hashes` in the CSP.
- MAY SEC-06 [web]: `'wasm-unsafe-eval'` in `script-src` when the app ships WebAssembly. It is the only addition to the CSP. *Why: browsers compile WebAssembly only with it; it allows no JavaScript eval.*

## Sessions and requests

- MUST SEC-07 [web]: the session cookie is `__Host-<app>-session`, HttpOnly, Secure, SameSite=Lax; the session id rotates on sign-in. *Why Lax: the OIDC callback is a cross-site navigation; the origin check covers CSRF.*
- MUST SEC-08 [web]: over plain http on a non-loopback host the cookie is `<app>-session` without Secure, and passkeys are off. *Why: browsers keep Secure cookies and offer WebAuthn only in a secure context.*
- MUST SEC-09 [web]: state-changing requests pass the origin check: a present `Origin` must be ours; otherwise `Sec-Fetch-Site` must be `same-origin` or `none`; with neither, the request may carry no cookie. `Origin: null` counts as absent. *Why: browsers send `Origin: null` on same-origin form posts under `no-referrer`, and no `Sec-Fetch-Site` over plain http, hence `same-origin` there.*
- MUST SEC-10 [web]: the `Host` header must be the public host (or loopback in development); otherwise 421. *Why: DNS rebinding, as the MCP spec warns.*
- MUST SEC-11 [web]: `X-Forwarded-*` is trusted only from `trusted_proxies` (default loopback).
- MUST SEC-12 [web]: rate-limit sign-in and API routes per client address; limit request bodies (default 1 MiB); routes that take uploads MAY raise both limits, by path, in one place.
- MUST SEC-13 [web]: accounts are created by an admin or by a first OIDC login when `auto_provision` is on; OIDC identities match on issuer and subject, never e-mail.
- MUST SEC-14 [web]: API tokens look like `<prefix>_<id>.<secret>`, are stored as argon2 hashes and are shown once.
- MUST SEC-15 [web]: with an IdP, `/mcp` is an OAuth 2.1 resource server and `/.well-known/oauth-protected-resource` points at the IdP; without one, MCP uses app-issued tokens. NEVER: a built-in authorization server.

## Code and supply chain

- MUST SEC-16: CI audits dependencies for advisories and licences (Rust: `cargo-deny`; other languages: their profile page). Allowed licences: MIT, Apache-2.0 (with LLVM exception), BSD-2/3-Clause, ISC, Zlib, 0BSD, CC0-1.0, Unicode-3.0, Unicode-DFS-2016, MPL-2.0, OFL-1.1 (fonts), CDLA-Permissive-2.0 (CA data).
- NEVER SEC-17: GPL, AGPL or LGPL dependencies. The app's own licence is free to choose.
- MUST SEC-18: every ignored advisory carries a written reachability argument next to the ignore.
- MUST SEC-19: GitHub Actions pinned to full commit SHAs with minimal `permissions:`; Dependabot weekly.
- MUST SEC-20: no egress unless configured, no telemetry, no CDN.
- MUST SEC-21: `SECURITY.md` asks for private advisories, never public issues.
