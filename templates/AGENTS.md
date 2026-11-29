# AGENTS.md

<One line: what this app is and who uses it.>

## Rules

This app follows the overcuriousity dev manifest **v2026.11.3**:
https://github.com/overcuriousity/overcuriousity-dev-manifest/tree/v2026.11.3/manifest

- Language: <rust | python | shell>. Kind: <web | tui | cli>.
- Profile: <workbench | everyday> (web only).
- Read the manifest files in number order before changing UI, security or ops.
- Before declaring work done, run `manifest/99-review-checklist.md` and `oc-check .`.

## Layout

- `src/` …
- `migrations/` app tables.

## Commands

- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo deny check`

## Deviations

| Rule | Deviation | Why | Status |
|---|---|---|---|
| <ID> | <what this app does instead> | <necessity or owner decision> | <accepted \| planned> |
