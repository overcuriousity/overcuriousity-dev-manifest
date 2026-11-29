# 51 · Python

The Python form of the Rust rules in `50-stack.md`, `60-security.md` and `80-code.md`. Existing Python apps stay Python; new apps are Rust.

Applies to: web, tui, cli.

- MUST PY-01: uv with a committed `uv.lock`; CI installs with `uv sync --locked`.
- MUST PY-02: `ruff check` with the rule sets `E,F,W,I,B,S,BLE,UP,RUF,PT` and `ruff format --check` in CI, warnings as errors.
- MUST PY-03: new modules pass a strict type check (mypy `--strict` or pyright strict); existing modules join as they are touched.
- MUST PY-04: one exception hierarchy per package, rooted in one base class.
- MUST PY-05: `logging` with a filter that redacts secrets, authorization and cookie headers.
- MUST PY-06: pytest with sentence names (`test_a_deleted_note_can_be_restored`), against the real database.
- MUST PY-07: `pip-audit` and a licence check that fails on GPL, AGPL and LGPL dependencies run in CI.
- MUST PY-08 [web]: server-rendered HTML uses Jinja2 with autoescape on.
- MUST PY-09: new configuration is a TOML file plus `APP__SECTION__KEY` overrides. Existing YAML or env-only configuration is a recorded deviation.
- MUST PY-10: the offline install is a wheelhouse bundle (`uv export` plus `pip download`) that `install.sh --archive` installs with `pip install --no-index`, plus `SHA256SUMS`.
- MAY PY-11: a stdlib-only tool ships as one `python -m zipapp` file with `SHA256SUMS` instead.
