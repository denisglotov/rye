#!/usr/bin/env bash
set -euo pipefail

# Build a debug APK with an isolated application ID (org.dymka.debug.rye) so it
# can coexist with the Google Play release version on the same device.

PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CARGO_TOML="${PROJECT_ROOT}/Cargo.toml"

# Backup and restore Cargo.toml on exit (success or failure)
cp "$CARGO_TOML" "${CARGO_TOML}.bak"
trap 'mv "${CARGO_TOML}.bak" "$CARGO_TOML"' EXIT

# Patch package_name and label for the debug variant
sed -i '' \
  -e 's/^package_name = "org\.dymka\.rye"$/package_name = "org.dymka.debug.rye"/' \
  -e 's/^label = "Rye"$/label = "Rye (Debug)"/' \
  "$CARGO_TOML"

echo "==> Building debug APK (org.dymka.debug.rye)..."
cargo quad-apk build

BUILD_APK_PATH="${PROJECT_ROOT}/target/android-artifacts/debug/apk/rye.apk"
FINAL_APK_PATH="${PROJECT_ROOT}/target/android-artifacts/debug/apk/rye-debug.apk"
if [ -f "$BUILD_APK_PATH" ]; then
  mv "$BUILD_APK_PATH" "$FINAL_APK_PATH"
  echo "==> Debug APK ready: $FINAL_APK_PATH"
  echo "    Install with: adb install -r $FINAL_APK_PATH"
elif [ -f "$FINAL_APK_PATH" ]; then
  echo "==> Debug APK ready: $FINAL_APK_PATH"
  echo "    Install with: adb install -r $FINAL_APK_PATH"
else
  echo "==> Build finished. Check target/android-artifacts/debug/ for output."
fi
