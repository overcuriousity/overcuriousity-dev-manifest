# 70 · Ops

Applies to: web, tui, cli.

- MUST OPS-01: CalVer `YYYY.M.N`, tags `vYYYY.M.N`, Keep a Changelog. Each repo has one version; in this repo the manifest, `oc-kit`, `oc-check` and the demo share it.
- MUST OPS-02: a rule change (a MUST, SHOULD, NEVER or MAY added, removed or changed) is a release.
- MUST OPS-03: copy the CI templates for the app's language into every app: `templates/.github/` (Rust), `templates/python/.github/`, `templates/shell/.github/`. Rust `ci.yml` runs fmt, clippy, tests, cargo-deny, the MSRV check, `oc-check`, shellcheck and the static musl builds for x86_64 and aarch64 with artefacts; the other languages run the jobs their profile page names.
- MUST OPS-04: `release.yml` checks that the tag, the package version (`Cargo.toml`, `pyproject.toml`) and the CHANGELOG heading agree, builds both targets, runs `templates/scripts/bundle.sh`, attests build provenance and publishes the release.
- MUST OPS-05: Dependabot for the language's package ecosystem (`cargo`, `uv`, `npm`) and `github-actions`, weekly, grouped, prefix `chore(deps)`.

## Install

- MUST OPS-06: every release ships an offline bundle with the licences and `SHA256SUMS`; the language's profile page says what else it holds.
- MUST OPS-07 [web]: a web app's bundle holds the binary, `install.sh`, systemd unit, nginx template and example config, plus a vendored source archive.
- MUST OPS-08 [web]: every app ships `install.sh`. It does the whole lifecycle under systemd: first install, update, rollback. Whether to use it is the deployer's choice.
- MUST OPS-09: with `--archive FILE` the installer never touches the network. Without it, it downloads the release bundle it belongs to and verifies it. It never calls sudo in either mode.
- MUST OPS-10: the whole script is one function called on the last line. *Why: a cut-off download then runs nothing.*
- MUST OPS-11 [web]: an update runs the new binary's `check-config` against the existing config before changing anything. *Why: an update must never restart onto a config the new version refuses.* Every question the installer asks has an environment variable that presets it, so the script runs unattended.
- MUST OPS-12 [web]: every app has a `check-config` subcommand. It loads and validates the config and the app's settings without opening or migrating data. It exits 0 and prints `bind=…` and `public_url=…` lines, or exits non-zero with the reason.
- MUST OPS-13 [web]: every app answers `/healthz`.
- MUST OPS-14: an app whose purpose is observing a network still installs offline. Its network function is configuration, on by default only when it is the app's sole purpose, and the README says so.
- MUST OPS-15: `AIRGAP.md` documents install, update and rollback, TLS with a local CA or self-signed certificate, plain http, and an offline build. See `docs/AIRGAP.md`.

## Deployment

- MUST OPS-16 [web]: bind address, `public_url`, `trusted_proxies`, data directory and install prefix are configuration. The defaults (`127.0.0.1:8080`, loopback proxies) are a safe start, not a requirement.
- MUST OPS-17 [web]: `public_url` (the address users see) is required unless the app is reached via localhost. It drives the host and origin checks, the OIDC redirect URI and the passkey relying-party ID.
- MAY OPS-18 [web]: `extra_hosts` adds bare host names the host check accepts (for example a short-link domain); writes still need the main origin.
- SHOULD OPS-19 [web]: https, with TLS terminated by a reverse proxy. The app does not terminate TLS itself.
- MAY OPS-20 [web]: plain http on a LAN, when the deployer sets `allow_plain_http = true`; without it the app refuses an http `public_url` on a non-loopback host. *Why opt-in: passwords and cookies then cross the network in clear, a choice to make knowingly.*
- MAY OPS-21 [web]: any reverse proxy, or none. A proxy forwards `Host`, `X-Forwarded-For` and `X-Forwarded-Proto`, does not buffer SSE routes and adds no security headers; `templates/deploy/nginx.conf` is the reference.
- SHOULD OPS-22 [web]: run under the hardened systemd unit from `templates/deploy/app.service` (`DynamicUser`, `ProtectSystem=strict`, `NoNewPrivileges`, `MemoryDenyWriteExecute`, `UMask=0077`, `Type=notify` with watchdog). MAY: another service manager or a container.
- MUST OPS-23: every repo has README, CHANGELOG, SECURITY.md, AIRGAP.md, THIRD-PARTY-LICENSES, LICENSE and an AGENTS.md naming the manifest version it follows.
