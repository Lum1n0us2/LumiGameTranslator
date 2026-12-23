#!/usr/bin/env bash
# Used only by GitHub Actions while the maintainer signs outside the runner.
set -euo pipefail
stage="signing-${GITHUB_RUN_ID:?}-$GITHUB_RUN_ATTEMPT"
api="repos/$GH_REPO/releases"
digest=$(sha256sum unsigned.apk | cut -d' ' -f1)
release=$(gh api "$api" -F draft=true -f tag_name="$stage" -f target_commitish="$GITHUB_SHA" \
  -f name="$stage" -f body="Temporary Android signing exchange for $GITHUB_SHA" --jq '.id')
[[ "$release" =~ ^[0-9]+$ ]]
cleanup() {
  # Only remove our own temporary draft, never a published release.
  if [[ "$(gh api "$api/$release" --jq 'select(.draft) | .tag_name')" == "$stage" ]]; then
    gh api -X DELETE "$api/$release" --silent
  fi
}
trap cleanup EXIT
gh api "https://uploads.github.com/$api/$release/assets?name=unsigned.apk" \
  -H 'Content-Type: application/octet-stream' --input unsigned.apk --silent
echo "::notice::Run scripts/sign-draft.sh $release $digest on the signing machine."
for attempt in {1..90}; do
  reply=$(gh api "$api/$release" --jq 'select(.draft) | .body')
  if [[ "$reply" =~ ^([0-9a-f]{64})\ ([A-Za-z0-9+/=]+)$ ]]; then
    signed=${BASH_REMATCH[1]}
    printf '%s' "${BASH_REMATCH[2]}" | base64 -d > signature.zst
    zstd -dq --patch-from unsigned.apk signature.zst -o signed.apk
    echo "$signed  signed.apk" | sha256sum -c -
    echo "::notice::Signed APK SHA-256 $signed"
    exit 0
  fi
  sleep 12
done
echo '::error::Timed out waiting for the signed APK.'
exit 1
