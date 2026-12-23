#!/usr/bin/env bash
# Run from a reviewed checkout matching the Actions run. The key stays local.
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
release=${1:?Expected draft release ID}
digest=${2:?Expected SHA-256 from the signing job}
[[ "$release" =~ ^[0-9]+$ && "$digest" =~ ^[0-9a-f]{64}$ ]]
api="repos/$(gh repo view --json nameWithOwner --jq .nameWithOwner)/releases"
commit=$(gh api "$api/$release" --jq 'select(.draft and (.tag_name | test("^signing-[0-9]+-[0-9]+$"))) | .target_commitish')
[[ "$commit" == "$(git rev-parse HEAD)" ]] || { echo 'Draft does not match HEAD.' >&2; exit 1; }
asset=$(gh api "$api/$release/assets" --jq '.[] | select(.name=="unsigned.apk" and .state=="uploaded") | .id')
[[ "$asset" =~ ^[0-9]+$ ]]
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
gh api "$api/assets/$asset" -H 'Accept: application/octet-stream' > "$temp/unsigned.apk"
echo "$digest  $temp/unsigned.apk" | sha256sum -c -
scripts/sign-apk.sh "$temp/unsigned.apk" "$temp/signed.apk"
gh api "https://uploads.github.com/$api/$release/assets?name=signed.apk" \
  -H 'Content-Type: application/octet-stream' --input "$temp/signed.apk" --silent
