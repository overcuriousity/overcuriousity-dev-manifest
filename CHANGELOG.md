# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions are CalVer `YYYY.M.N`.

## [Unreleased]

### Security
- CI and templates: install-action 2.90.18.

## [2026.12.2] - 2026-12-14

### Fixed
- `oc-kit`: a passkey on a security key (e.g. a YubiKey) could not sign in. Registration asked for `residentKey: "discouraged"`, so such a key made a credential it offers only when told its id, which usernameless sign-in never does. Registration now requires a discoverable credential (`residentKey: "required"`); a key that cannot store one fails when it is added, with a message saying so. A YubiKey asks for its FIDO2 PIN, or to set one.

### Added
- `oc-kit`: kit migration `0003` adds `oc_passkeys.discoverable`, 1 for passkeys added from this release on. Older passkeys (NULL) carry a note in the passkey list: "Registered before 2026.12.2: may not sign in. Remove it and add it again." `PasskeyItem` has a new `legacy` field.

## [2026.12.1] - 2026-12-12

### Changed
- `oc-check`: in HTML, `external-url` flags a URL only where the browser loads or follows it: `src`, `srcset`, `href`, `action`, `formaction`, `poster`, `data`, `data-src`, htmx verbs, a refresh meta, and CSS `url(...)` and `@import`. A URL that a page only shows, such as a server address the user entered, is no longer a finding. CSS and JS files still flag every URL.

### Security
- Dependencies updated (clap, rand, rust-embed, rmcp, regex, toml 1.x, walkdir, uuid, ipnet, sha2, webauthn-rs 0.6.3 and the rest of the lockfile); this removes a yanked `pin-project-lite` that failed `cargo deny`.
- jsonwebtoken 12, which verifies Ed25519 with ed25519-dalek 3 / curve25519-dalek 5; walkdir 3 in `oc-check`.
- CI and templates: cargo-deny-action 2.1.5 (cargo-deny 0.22.2), install-action 2.90.17.
- `deny.toml` (repo and template): the ignores for RUSTSEC-2026-0387 (crypto-bigint 0.5) and RUSTSEC-2026-0620 (curve25519-dalek 4.x) are gone with jsonwebtoken 12.
- `deny.toml` (repo and template): the ignores for RUSTSEC-2026-0374 (basic-toml) and RUSTSEC-2026-0543 (chrono) are gone; neither crate is in the tree any more.

## [2026.11.3] - 2026-11-29

### Added
- Manifest: every rule has a stable ID (`SEC-04`) and every page says what it applies to (web, tui, cli); `[web]` marks rules for apps that serve HTML.
- Manifest: `51-python.md`, `52-shell.md` and `53-js.md` translate the Rust rules for apps in those languages. Existing apps keep their language; new apps are Rust.
- Manifest: `95-deviations.md`. Each app lists the rules it departs from in a Deviations table in its `AGENTS.md`, as `accepted` or `planned`.
- Manifest: written allowances for `'wasm-unsafe-eval'` in WebAssembly apps, external vector and analytical stores, scoped `unsafe` for FFI, native mobile clients, and apps whose purpose is observing a network.
- `oc-check`: findings name their rule ID, so each line now reads `path:line: ID rule: message`; `.jsx`, `.tsx` and `.ts` files are checked (hex colours only inside string literals); test files (`*.test.*`, `*.spec.*`) and `dist/`, `build/`, `coverage/` are skipped; an `oc-check.toml` accept list turns accepted findings into notes and fails when `AGENTS.md` does not back it or names a security or legibility rule.
- Templates: CI, release and Dependabot for Python (`templates/python/`) and shell (`templates/shell/`); the `AGENTS.md` template has a Deviations table.

### Changed
- Manifest: Rust-only rules (lints, `cargo-deny`, `thiserror`, `tracing`) moved to the Rust section of `50-stack.md`; `60-security.md` and `80-code.md` state them for every language.
- Manifest: the SPA rule applies to new apps; an existing SPA follows `53-js.md`.

### Security
- cookie 0.18.3 (RUSTSEC-2026-0594), url 2.5.9 (RUSTSEC-2026-0592), curve25519-dalek 5.1 (RUSTSEC-2026-0620); the 4.x copy behind JWT verification is argued in `deny.toml`.

## [2026.11.2] - 2026-11-18

### Fixed
- The build on main: `tower-sessions-sqlx-store` 0.16 for sqlx 0.9, and the rand 0.10 `RngExt` and sd-notify 0.5 API changes.
- The rate limiter groups IPv6 by /64 and maps IPv4-mapped addresses to IPv4 (#4).
- `password::generate` compiles with rand 0.10 (#5).

### Added
- `oc-kit`: public `Buckets::new` and `take`, the `extra_hosts` config key (bare host names, matched case-insensitively; a scheme or path is refused), `qr-code`, `upload` and `file` icons, per-route body and timeout limits through `Limits.overrides`, and `config::load_for_check`, which also skips unreadable secret files in `OcConfig::app` (#2).
- `oc-kit`: an autocomplete helper (`complete.js`) and the `CompleteField` component (#6).
- `demo`: the `check-config` subcommand, and a note title that suggests earlier titles.
- Templates: `install.sh` does first install, update with check-before-change, backup, rollback and a health wait, online or offline with `--archive`; every question has an environment preset, and `--prefix` also applies with `--system`; `bundle.sh` bakes the version and repo into it (#7).
- Manifest: the autocomplete SHOULD in `40-interaction.md` and installer items in the review checklist.

### Changed
- Manifest: the deployer decides. Proxy, TLS, bind address, paths and service manager are settings; nginx and the systemd unit are SHOULD, not MUST.
- Manifest: plain http on a LAN MAY be used when `allow_plain_http = true` is set; the old NEVER on an insecure LAN mode is gone.
- Manifest: `oc-kit` is a reference implementation; depending on it is optional, and kit-specific rules moved to "Using `oc-kit`" in `50-stack.md`.
- `oc-kit`: `allow_plain_http` accepts an http `public_url` on a non-loopback host. There the session cookie is `<app>-session` without Secure, passkeys are off and `Referrer-Policy` is `same-origin` so the origin check still works.
- `oc-kit`: `session_layer` takes the deployment again, to pick the cookie name and Secure flag.
- Manifest: `70-ops` "Install" rules cover the installer lifecycle, `check-config`, `/healthz` and the `extra_hosts` MAY.
- Manifest: `60-security` lets uploads raise limits by path.
- Manifest: `20-components` makes Tab an exception to "shortcuts never fire while typing" and describes the autocomplete field.
- `deny.toml` ignores RUSTSEC-2026-0543 (chrono unmaintained), with its reason.

## [2026.11.1]

### Security
- The host check ignores `X-Forwarded-Host`, which a client could set itself.
- JWT bearer validation takes the signing algorithm from the key, never from the token alone.
- A removed passkey can be restored only within an hour.
- The rate limiter shares one bucket per IPv6 /64 and keeps its memory bounded.
- `HxAttrs` drops event handlers, `hx-on` and other disallowed attributes at runtime; `Html` is built from components or the explicit `Html::raw`.

### Fixed
- `*_FILE` environment overrides work for any key, not only secrets.
- `session_layer` no longer takes an unused deployment argument.
- Releases install `cargo-zigbuild` and `cargo-about` as prebuilt binaries.

## [2026.11.0]

### Added
- Manifest rules: principles, visual identity, components, layout profiles, interaction, stack, security, ops, code, anti-patterns and the review checklist.
- `oc-kit`: design tokens with a contrast test, CSS layers and profiles, Atkinson Hyperlegible Next and JetBrains Mono, the Lucide icon vocabulary, vendored htmx with SSE, standalone JS modules, the security layer, users, password and passkey sign-in, OIDC, API tokens, per-user preferences, an SSE helper, soft delete with undo and Trash, and Askama components.
- `oc-check`: a lint for literal colours, inline styles and scripts, inline handlers, `hx-on`, native dialogs, external URLs, an unsafe CSP and small text.
- `demo`: an incident journal with an everyday notes half and a workbench timeline, live ingest, REST API with OpenAPI, and MCP tools.
- Templates for CI, releases with offline bundles, Dependabot, cargo-deny, the systemd unit, nginx and the offline installer.
