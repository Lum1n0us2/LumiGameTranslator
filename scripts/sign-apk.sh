#!/usr/bin/env bash
set -euo pipefail
umask 077
tools=${ANDROID_BUILD_TOOLS:-${ANDROID_HOME:?Set ANDROID_HOME}/build-tools/35.0.0}
dir=${LUMI_SIGNING_DIR:-/workspace/.lumi-signing}
cert=$(keytool -exportcert -alias lumi -keystore "$dir/lumi.p12" \
  -storepass:file "$dir/lumi.pass" | sha256sum | cut -d' ' -f1)
if [[ "$cert" != "$(cat "$(dirname "$0")/../android/signing.sha256")" ]]; then
  echo 'Keystore does not match the pinned certificate.' >&2
  exit 1
fi
# minSdk 28 supports APK signing blocks. Skip legacy META-INF files and the
# separate .idsig file so that the ZIP payload stays exactly as built.
"$tools/apksigner" sign --ks "$dir/lumi.p12" --ks-pass "file:$dir/lumi.pass" \
  --ks-key-alias lumi --v1-signing-enabled false --v4-signing-enabled false \
  --out "${2:?Expected output path}" "${1:?Expected unsigned APK}"
"$(dirname "$0")/verify-apk.sh" "$2"
