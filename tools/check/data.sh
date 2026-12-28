#!/usr/bin/env bash
# Data and pages: YAML, XML and SVG, SQL, HTML, CSS and JavaScript, settings files, workflows.
source "$(dirname "$0")/lib.sh"
files '*.yml' '*.yaml' | on yamllint --strict -c "$CONFIG/yamllint.yaml"
files '*.xml' '*.svg' '*.nsi.xml' | on xmllint --noout
files '*.sql' | on sqlfluff lint --config "$CONFIG/sqlfluff.cfg" --nofail-on-warning --disable-progress-bar
files '*.html' | on html-validate --config "$CONFIG/htmlvalidate.json"
files '*.css' '*.js' '*.mjs' '*.json' '*.webmanifest' | on biome lint --config-path "$CONFIG/biome" --error-on-warnings
files '*.env' | on dotenv-linter check --quiet --ignore-checks UnorderedKey --ignore-checks QuoteCharacter
files '.github/workflows/*' | on actionlint
