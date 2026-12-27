#!/usr/bin/env bash
# Decide how much of the Rust CI a change needs.
#
# The script reads the changed paths from standard input, one on each line, and prints one word:
#   none      no Rust job reads the changed files: the website, prose and changelogs
#   examples  the examples or the diagrams changed. The workspace needs its checks, but not the
#             recursa-codegen tests, which take most of the time
#   full      anything else, which includes an empty list and a path that this script doesn't know
#
# Usage: git diff --name-only --no-renames BASE HEAD | scripts/ci-scope.sh

set -euo pipefail

scope=
while IFS= read -r path; do
  case "$path" in
    # The recursa-codegen tests read these files.
    docs/acceptance/* | examples/json/*) scope=full; break ;;
    examples/* | recursa/assets/* | scripts/update-docs-diagrams.sh) scope=examples ;;
    site/* | docs/* | design_handoff_explorer_ast_workspace/* | .github/workflows/site.yml \
      | README.md | AGENTS.md | CONTEXT.md | recursa*/README.md | recursa*/CHANGELOG.md)
      # In a pattern, `*` also matches `/`, but only a crate's own files belong here.
      if [[ $path == recursa*/*/* ]]; then scope=full; break; fi
      scope=${scope:-none}
      ;;
    *) scope=full; break ;;
  esac
done
echo "${scope:-full}"
