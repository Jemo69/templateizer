#!/usr/bin/env bash
# Build a signed debug APK for Templateizer without Gradle.
# Usage: scripts/android-apk.sh --abi arm64-v8a|x86_64 [--release]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ABI="arm64-v8a"
PROFILE="debug"
while [ $# -gt 0 ]; do
  case "$1" in
    --abi) ABI="$2"; shift 2 ;;
    --release) PROFILE="release"; shift ;;
    *) echo "Unknown argument: $1" >&2; exit 2 ;;
  esac
done

case "$ABI" in
  arm64-v8a) TARGET="aarch64-linux-android" ;;
  x86_64) TARGET="x86_64-linux-android" ;;
  *) echo "Unsupported ABI: $ABI" >&2; exit 2 ;;
esac

SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
[ -n "$SDK" ] || { echo "ANDROID_HOME is not set" >&2; exit 1; }
NDK="${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_HOME:-}}"
if [ -z "$NDK" ]; then
  NDK="$(ls -1d "$SDK"/ndk/* 2>/dev/null | sort -V | tail -n 1)"
fi
[ -n "$NDK" ] || { echo "Android NDK not found" >&2; exit 1; }

PLATFORM="$(ls -1d "$SDK"/platforms/android-* | sort -V | tail -n 1)"
BUILD_TOOLS="$(ls -1d "$SDK"/build-tools/* | sort -V | tail -n 1)"
ANDROID_JAR="$PLATFORM/android.jar"
NDK_BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
CC_PATH="$(ls -1 "$NDK_BIN/${TARGET}"*-clang | sort -V | tail -n 1)"
AR_PATH="$NDK_BIN/llvm-ar"
TARGET_ENV="${TARGET//-/_}"
export "CC_${TARGET_ENV}=${CC_PATH}"
export "AR_${TARGET_ENV}=${AR_PATH}"
export "CARGO_TARGET_${TARGET_ENV^^}_LINKER=${CC_PATH}"

PROFILE_ARGS=()
[ "$PROFILE" = "release" ] && PROFILE_ARGS=(--release)
cargo build --manifest-path "$ROOT/Cargo.toml" --target "$TARGET" --lib --no-default-features "${PROFILE_ARGS[@]}"

SO="$ROOT/target/$TARGET/$PROFILE/libtemplateizer.so"
[ -f "$SO" ] || { echo "Missing shared library: $SO" >&2; exit 1; }
python3 "$ROOT/scripts/check_android_so.py" --so "$SO" --clang "$CC_PATH" \
  --nm "$NDK_BIN/llvm-nm" --readelf "$NDK_BIN/llvm-readelf" --require-symbol JNI_OnLoad

OUT="$ROOT/target/android/templateizer/$ABI"
mkdir -p "$OUT/dex" "$OUT/apk/lib/$ABI"
mapfile -t KT_SOURCES < <(find "$ROOT/android/kotlin" -type f -name '*.kt' | sort)
kotlinc -cp "$ANDROID_JAR" -jvm-target 11 -d "$OUT/classes.jar" "${KT_SOURCES[@]}"
KOTLIN_STDLIB="${KOTLIN_HOME:-}/lib/kotlin-stdlib.jar"
[ -f "$KOTLIN_STDLIB" ] || KOTLIN_STDLIB="$(dirname "$(dirname "$(command -v kotlinc)")")/lib/kotlin-stdlib.jar"
"$BUILD_TOOLS/d8" --lib "$ANDROID_JAR" --min-api 26 --output "$OUT/dex" "$OUT/classes.jar" "$KOTLIN_STDLIB"
# Resources are compiled separately: `--dir` belongs to `aapt2 compile`, not `link`.
"$BUILD_TOOLS/aapt2" compile --dir "$ROOT/android/res" -o "$OUT/resources.zip"
"$BUILD_TOOLS/aapt2" link -I "$ANDROID_JAR" --manifest "$ROOT/android/AndroidManifest.xml" \
  -o "$OUT/unaligned.apk" "$OUT/resources.zip"
cp "$OUT/dex/classes.dex" "$OUT/apk/classes.dex"
cp "$SO" "$OUT/apk/lib/$ABI/libtemplateizer.so"
(cd "$OUT/apk" && zip -q -r "$OUT/unaligned.apk" classes.dex "lib/$ABI/libtemplateizer.so")
"$BUILD_TOOLS/zipalign" -f -p 4 "$OUT/unaligned.apk" "$OUT/aligned.apk"
keytool -genkeypair -noprompt -keystore "$OUT/debug.keystore" -storepass android -keypass android \
  -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Templateizer,O=Jemo,C=US" >/dev/null 2>&1
APK="$OUT/templateizer-$ABI.apk"
"$BUILD_TOOLS/apksigner" sign --ks "$OUT/debug.keystore" --ks-pass pass:android --key-pass pass:android \
  --out "$APK" "$OUT/aligned.apk"
echo "$APK"
