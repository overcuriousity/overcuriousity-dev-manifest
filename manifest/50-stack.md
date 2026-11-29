# 50 · Stack

Applies to: web, tui, cli.

## Every language

- MUST STK-01: authentication and authorisation stay separate: the auth layer says who, the app decides what they may do.
- NEVER STK-02: an SPA framework (React, Svelte, Leptos), Alpine, or Datastar in a new app. *Why: Datastar needs `unsafe-eval` (data-star.dev/reference/security).* An existing SPA follows `53-js.md`.
- MAY STK-03: Postgres when a project needs several nodes, and ClickHouse or another analytical store when data volume outgrows SQLite.
- MAY STK-04: an external vector store (for example Qdrant) when retrieval needs it.
- MAY STK-05: native mobile clients (Kotlin, Swift). They are not SPAs; they use the visual tokens.

## Rust

| Area | Choice |
|---|---|
| Web | axum 0.8 + tower-http |
| Templates | Askama (compile-time checked, auto-escaping) |
| Interactivity | htmx 2, vendored, with its SSE extension; small vanilla ES modules |
| Live updates | server-sent events fed by `tokio::sync::broadcast` |
| OpenAPI | utoipa + utoipa-axum, spec generated from the routes at `/api/v1/openapi.json` |
| MCP | rmcp streamable HTTP at `/mcp`; tools are adapters over the same service functions the pages use |
| Database | SQLite through sqlx with compile-time-checked queries (`.sqlx` committed) and migrations |
| Sessions | tower-sessions with the SQLite store |
| Browser auth | backend-for-frontend: OIDC code flow + PKCE (openidconnect 4), passkeys (webauthn-rs), argon2 local passwords |
| API and MCP auth | bearer: IdP JWTs validated against JWKS, or app-issued prefixed tokens stored argon2-hashed and shown once |
| Assets | rust-embed, content-hashed URLs, `immutable` caching |
| Releases | static musl binaries for x86_64 and aarch64 |

- MUST STK-06 [web]: htmx runs with this config: `{"allowEval":false,"allowScriptTags":false,"includeIndicatorStyles":false,"selfRequestsOnly":true,"attributesToSettle":["class","width","height"],"responseHandling":[{"code":"204","swap":false},{"code":"[23]..","swap":true},{"code":"422","swap":true},{"code":"[45]..","swap":false,"error":true}]}`. *Why: anything else needs eval or writes inline styles under the strict CSP; 422 swaps so validation messages appear in place.*
- NEVER STK-07 [web]: `hx-on` or htmx event filters (both need eval).
- MUST STK-08 [web]: wrap table elements in out-of-band swaps in `<template>`. *Why: a bare `<td>` outside a table is dropped by the HTML parser.*
- MUST STK-09 [web]: SSE events always carry a data line. *Why: browsers drop events without data.*
- MUST STK-10 [web]: pin current stable versions in `Cargo.lock`; this page names minimum majors only.
- MUST STK-11 [web]: `unsafe_code = "forbid"`, clippy `-D warnings`, `unwrap_used` and `expect_used` denied outside tests.
- MAY STK-12 [web]: `unsafe_code = "deny"` with a module-scoped `#[allow(unsafe_code)]` for FFI to a native library, each with a why-comment.
- MUST STK-13 [web]: `cargo-deny` checks advisories, licences, bans and sources; ignored advisories are argued in `deny.toml`.
- MUST STK-14 [web]: one `thiserror` error type per crate and `tracing` for logs.

## Using `oc-kit`

The kit is the reference implementation of these rules. Read it, copy from it, or depend on it; none is required.

- MAY STK-15: depend on it by CalVer tag: `oc-kit = { git = "https://github.com/overcuriousity/overcuriousity-dev-manifest", tag = "v2026.11.2" }`. It is SQLite only.
- MUST STK-16: when depending on it, run kit and app migrations with `set_ignore_missing(true)` on both migrators (kit versions are small integers, app versions 14-digit timestamps), and leave the `oc_*` tables to the kit.
