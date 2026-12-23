#!/usr/bin/env bash
# Signs unsigned/*.apk with the permanent key, or a throwaway key if none is configured.
set -euo pipefail
tools=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
keystore="$RUNNER_TEMP/signing.jks"
trap 'rm -f "$keystore"' EXIT
umask 077

if [ -n "${KEYSTORE_BASE64:-}" ] && [ -n "${KEYSTORE_PASSWORD:-}" ]; then
  artifact=daymark-apk
  if ! tr -d '[:space:]' <<< "$KEYSTORE_BASE64" | base64 -d > "$keystore"; then
    echo "::error::ANDROID_KEYSTORE_BASE64 is not valid base64. Copy it again."
    exit 1
  fi
  if ! keytool -list -keystore "$keystore" -storepass:env KEYSTORE_PASSWORD -alias daymark > /dev/null 2>&1; then
    echo "::error::Could not open the key. Check ANDROID_KEYSTORE_PASSWORD, the keystore, and that its alias is daymark."
    exit 1
  fi
elif [ -n "${KEYSTORE_BASE64:-}${KEYSTORE_PASSWORD:-}" ]; then
  echo "::error::Only one signing secret is set. Both ANDROID_KEYSTORE_BASE64 and ANDROID_KEYSTORE_PASSWORD are needed."
  exit 1
else
  artifact=daymark-apk-temporary-key
  echo "::warning::No permanent signing key is configured. This APK cannot update an installed copy."
  export KEYSTORE_PASSWORD=temporary
  keytool -genkeypair -keystore "$keystore" -storetype PKCS12 -storepass:env KEYSTORE_PASSWORD \
    -alias daymark -keyalg RSA -keysize 2048 -validity 365 -dname "CN=DAYMARK test build"
fi

mkdir -p out/phone out/emulator
sign() {
  "$tools/apksigner" sign --ks "$keystore" --ks-pass env:KEYSTORE_PASSWORD --ks-key-alias daymark --out "$2" "$1"
  "$tools/apksigner" verify --print-certs "$2" | grep 'SHA-256'
}
sign unsigned/phone.apk out/phone/DAYMARK.apk
sign unsigned/emulator.apk out/emulator/DAYMARK-x86_64.apk
rm -f out/*/*.idsig
echo "artifact=$artifact" >> "$GITHUB_OUTPUT"
