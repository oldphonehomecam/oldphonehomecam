#!/usr/bin/env bash
# No password or key in any commit, nor in what is about to be committed.
source "$(dirname "$0")/lib.sh"
gitleaks git --no-banner --redact --log-level error --config "$CONFIG/gitleaks.toml"
gitleaks git --pre-commit --staged --no-banner --redact --log-level error --config "$CONFIG/gitleaks.toml"
