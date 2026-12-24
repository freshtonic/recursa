#!/usr/bin/env bash
# Generate the railroad diagrams that the READMEs, the `recursa` crate page and the website show.
#
# The diagrams come from the compiled examples, so the documentation shows real Recursa output.
# The script builds the Rustdoc of the examples in a temporary target directory, then copies the
# diagrams of some Nodes to recursa/assets. It removes the links in each diagram, because they point
# to the Rustdoc pages of the example and not to the page that shows the diagram.
#
# With --check, the script changes no file. It names each diagram that is different and exits with
# status 1. CI runs this check.
#
# Usage: scripts/update-docs-diagrams.sh [--check]

set -euo pipefail

check=0
case "${1-}" in
  "") ;;
  --check) check=1 ;;
  *) echo "usage: $0 [--check]" >&2; exit 2 ;;
esac

repo_root=$(git rev-parse --show-toplevel)
cd "$repo_root"

target=$(mktemp -d)
trap 'rm -rf "$target"' EXIT

cargo doc --quiet --locked --no-deps --target-dir "$target" \
  -p recursa-example-json -p recursa-example-expressions -p recursa-example-timetable \
  -p recursa-example-signalbox

stale=0
# Usage: diagram EXAMPLE NODE ASSET
# The search covers the whole target directory, because the place of a build script's output in it
# is different between Cargo versions. The package name is in the path in each version.
diagram() {
  local source asset="recursa/assets/$3" generated="$target/$3"
  source=$(grep -rlF --include='node-*.svg' ">$2 grammar diagram</title>" "$target" \
    | grep "/recursa-example-$1[-/]") \
    || { echo "error: the $1 example has no diagram for $2" >&2; exit 1; }
  [[ $source != *$'\n'* ]] \
    || { echo "error: more than one diagram for $2:" "$source" >&2; exit 1; }
  perl -pe 's{</?a\b[^>]*>}{}g' "$source" > "$generated"
  [[ -z $(tail -c 1 "$generated") ]] || echo >> "$generated"
  if [[ $check == 0 ]]; then
    cp "$generated" "$asset"
    echo "wrote $asset"
  elif ! cmp -s "$generated" "$asset"; then
    echo "error: $asset is not the current diagram of $1" >&2
    stale=1
  fi
}

diagram json grammar::Value railroad-json-value.svg
diagram expressions grammar::Expr railroad-expr.svg
diagram timetable grammar::Train railroad-train.svg
diagram signalbox grammar::Signal railroad-signal.svg
diagram signalbox grammar::Announce railroad-announce.svg

if [[ $stale == 1 ]]; then
  echo "run scripts/update-docs-diagrams.sh" >&2
  exit 1
fi
