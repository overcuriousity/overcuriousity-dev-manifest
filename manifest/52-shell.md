# 52 · Shell

Applies to: cli.

- MUST SH-01: bash with `set -euo pipefail`, or POSIX sh with `set -eu`.
- MUST SH-02: shellcheck runs in CI; a disabled check carries a why-comment on the same line.
- NEVER SH-03: `curl … | sudo bash` as the documented install.
- MUST SH-04: the offline install is the script plus `SHA256SUMS`.
- NEVER SH-05: calling sudo inside the script; it asks to be run as root when it needs root.
