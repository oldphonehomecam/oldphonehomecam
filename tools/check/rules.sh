#!/usr/bin/env bash
# Our own rules: file size, the dictionary, who may use whom, one set of Rust lints, the gaps in the texts.
source "$(dirname "$0")/lib.sh"
status=0
for rule in size terms layers circles lints texts; do
  python3 "$TOOLS/rules/$rule.py" || status=1
done
exit $status
