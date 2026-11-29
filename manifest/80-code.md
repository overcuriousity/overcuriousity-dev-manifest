# 80 · Code

Applies to: web, tui, cli.

- MUST COD-01: comment only where the code is not self-explanatory, and then say why, briefly.
- NEVER COD-02: narrate obvious steps, restate signatures in prose, write section-banner comments, or write a comment longer than the code it explains.
- MUST COD-03: one error type (or exception hierarchy) per component, mapped to HTTP statuses where it serves HTTP; user-facing errors are one actionable sentence.
- NEVER COD-04: code that aborts on an unexpected value outside tests (Rust: `unwrap()`, `expect()`; Python: bare `except`, `assert` for control flow).
- MUST COD-05: structured logs; no secrets in logs; authorization and cookie headers are redacted.
- MUST COD-06: configuration is a TOML file plus `APP__SECTION__KEY` environment overrides; secrets may come from files (`*_FILE` or `file://`); `config.example.toml` is committed; app settings live under `[app]`.
- MUST COD-07 [web]: an optional subsystem that is not configured shows no UI entry point.
- MUST COD-08: test names read as sentences (`a_deleted_note_can_be_restored_within_30_days`); tests use the real database, not mocks.
- MUST COD-09 [web]: keep the contrast test, the OpenAPI/route parity test and a test that checks rendered pages against the CSP rules (Rust: `oc_check::check_html_for`).
- MUST COD-10: the language's formatter and strict linter run in CI with warnings as errors (Rust: rustfmt and clippy with the lint table from `templates/lints.toml`; others: their profile page).
- NEVER COD-11: commit agent working files (`.superpowers/`, `.claude/`, generated specs, plans, scratch). `docs/` holds reference documentation only.
