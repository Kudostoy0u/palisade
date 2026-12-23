#!/bin/bash
# Audit every generated mesh against the DESIGN.md names and budgets. --help
. "$(dirname "$0")/_py.sh"
py tools/asset_audit.py "$@"
