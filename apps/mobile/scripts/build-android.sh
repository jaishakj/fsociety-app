#!/usr/bin/env bash
set -euo pipefail

MODE="${1:-debug}"
if [[ "$MODE" != "debug" && "$MODE" != "release" ]]; then
  echo "usage: $0 [debug|release]" >&2
  exit 2
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$REPO_ROOT"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo is required; install Rust stable first" >&2
  exit 1
fi

# Makepad's Android toolchain installer is idempotent and keeps its SDK setup
# independent of a system-wide OpenSSL installation.
cargo makepad android --abi=aarch64 install-toolchain

BUILD_ARGS=(android --abi=aarch64 --package-name=com.fsociety.mobile --app-label=Fsociety build -p fsociety-mobile)
if [[ "$MODE" == "release" ]]; then
  export CARGO_PROFILE_RELEASE_OPT_LEVEL="${CARGO_PROFILE_RELEASE_OPT_LEVEL:-3}"
  export CARGO_PROFILE_RELEASE_LTO="${CARGO_PROFILE_RELEASE_LTO:-thin}"
  export CARGO_PROFILE_RELEASE_CODEGEN_UNITS="${CARGO_PROFILE_RELEASE_CODEGEN_UNITS:-1}"
  export CARGO_PROFILE_RELEASE_STRIP="${CARGO_PROFILE_RELEASE_STRIP:-debuginfo}"
  BUILD_ARGS+=(--release)
fi
cargo makepad "${BUILD_ARGS[@]}"

APK_SOURCE="$(find "$REPO_ROOT/target" -type f -name '*.apk' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n 1 | cut -d' ' -f2-)"
if [[ -z "$APK_SOURCE" ]]; then
  echo "Makepad completed without an APK under target/; inspect the build output above." >&2
  exit 1
fi

DEST="$REPO_ROOT/apps/mobile/dist/fsociety-${MODE}-arm64.apk"
mkdir -p "$(dirname "$DEST")"
cp "$APK_SOURCE" "$DEST"
echo "APK: $DEST"

if [[ "${INSTALL:-0}" == "1" ]]; then
  adb install -r "$DEST"
fi
