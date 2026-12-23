#!/usr/bin/env bash
# Run from a reviewed checkout matching the Actions run. The key stays local.
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
release=${1:?Expected draft release ID}
digest=${2:?Expected SHA-256 from the signing job}
[[ "$release" =~ ^[0-9]+$ && "$digest" =~ ^[0-9a-f]{64}$ ]]
api="repos/$(gh repo view --json nameWithOwner --jq .nameWithOwner)/releases"
read -r stage commit < <(gh api "$api/$release" --jq 'select(.draft and (.tag_name | test("^signing-[0-9]+-[0-9]+$"))) | [.tag_name,.target_commitish] | @tsv')
[[ "$commit" == "$(git rev-parse HEAD)" ]] || { echo 'Draft does not match HEAD.' >&2; exit 1; }
asset=$(gh api "$api/$release/assets" --jq '.[] | select(.name=="unsigned.apk" and .state=="uploaded") | .id')
[[ "$asset" =~ ^[0-9]+$ ]]
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
gh api "$api/assets/$asset" -H 'Accept: application/octet-stream' > "$temp/unsigned.apk"
echo "$digest  $temp/unsigned.apk" | sha256sum -c -
scripts/sign-apk.sh "$temp/unsigned.apk" "$temp/signed.apk"
# Send only the public APK delta through the draft body. No upload host or
# private signing material is needed on the return path.
zstd -q --patch-from "$temp/unsigned.apk" "$temp/signed.apk" -o "$temp/signature.zst"
signed=$(sha256sum "$temp/signed.apk" | cut -d' ' -f1)
printf '%s ' "$signed" > "$temp/reply"
base64 -w 0 "$temp/signature.zst" >> "$temp/reply"
test "$(wc -c < "$temp/reply")" -le 65000
gh api -X PATCH "$api/$release" -f tag_name="$stage" -F "body=@$temp/reply" --silent
echo "Signed APK SHA-256 $signed"
