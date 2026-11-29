# 95 · Deviations

An app that departs from a rule says so, in one place, with its reason.

Applies to: web, tui, cli.

- MUST DEV-01: every app's `AGENTS.md` has a `## Deviations` table with the columns `Rule`, `Deviation`, `Why` and `Status`, one row per rule ID it departs from.
- MUST DEV-02: `Status` is `accepted` or `planned`.
- MUST DEV-03: an `accepted` row names a necessity or an owner decision, never convenience.
- NEVER DEV-04: dates or deadlines in a `planned` row.
- MAY DEV-05: an `oc-check.toml` at the repo root lists accepted IDs (`accept = ["VIS-06"]`); `oc-check` then reports their findings as notes. Each listed ID needs an `accepted` row in `AGENTS.md`, or `oc-check` fails.
- MUST DEV-06: a project the manifest does not cover is listed under "Not covered" in this repo's `AGENTS.md`.
- NEVER DEV-07: an `accepted` row for a security rule (`SEC-`) or a legibility rule (`VIS-01`, `VIS-02`, `VIS-05`, `VIS-16`, `VIS-17`). Those stay `planned` until fixed; `oc-check` refuses to accept them.
