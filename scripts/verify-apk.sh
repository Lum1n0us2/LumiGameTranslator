#!/usr/bin/env bash
set -euo pipefail
tools=${ANDROID_BUILD_TOOLS:-${ANDROID_HOME:?Set ANDROID_HOME}/build-tools/35.0.0}
pin=$(cat "$(dirname "$0")/../android/signing.sha256")
[[ "$pin" =~ ^[0-9a-f]{64}$ ]]
certs=$("$tools/apksigner" verify --print-certs "${1:?Expected signed APK}")
actual=$(sed -nE 's/^Signer #[0-9]+ certificate SHA-256 digest: ([0-9a-f]+)$/\1/p' <<< "$certs")
if [[ "$actual" != "$pin" ]]; then
  echo 'Unexpected APK signing certificate.' >&2
  exit 1
fi
"$tools/zipalign" -c -P 16 4 "$1"
echo "LumiTrans signer SHA-256 $pin"
