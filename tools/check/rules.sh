#!/usr/bin/env bash
# Our own rules: file size, the dictionary, who may use whom, one set of Rust lints.
source "$(dirname "$0")/lib.sh"
status=0
for rule in size terms layers lints; do
  python3 "$TOOLS/rules/$rule.py" || status=1
done
exit $status
