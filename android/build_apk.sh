#!/usr/bin/env bash
# Usage: build_apk.sh <libmain.so> <out.apk>
#        build_apk.sh --shell <out.apk>
# Packages the Android shell around the engine (aarch64, exporting SDL_main) and libgame_code.so, taken from the same folder.
# With --shell: without either and unsigned, for OpenFayth Setup, which adds both and signs.
# See env.sh for the variables to set. The APK holds code built from your disc: keep it to yourself.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"

fail() { echo "build_apk: $*" >&2; exit 1; }
trap 'fail "step failed at line $LINENO"' ERR

[ $# -eq 2 ] || fail "usage: build_apk.sh <libmain.so|--shell> <out.apk>"
SDL_SRC="${SDL2_SRC:?set SDL2_SRC to the unpacked SDL2 source folder}"
SDK="${ANDROID_HOME:?set ANDROID_HOME to the Android SDK}"
BT="$SDK/build-tools/34.0.0"
PLATFORM="$SDK/platforms/android-34/android.jar"
GAME="$1"
OUT="$2"
if [ "$GAME" != --shell ]; then
[ -f "$GAME" ] || fail "no such library: $GAME"
CODE="$(dirname "$GAME")/libgame_code.so"
[ -f "$CODE" ] || fail "no such library: $CODE"
"$NDK_BIN/llvm-readelf" -h "$GAME" | grep AArch64 >/dev/null || fail "$GAME is not an aarch64 ELF library"
"$NDK_BIN/llvm-nm" -D --defined-only "$GAME" | grep ' T SDL_main$' >/dev/null || fail "$GAME does not export SDL_main"
"$NDK_BIN/llvm-readelf" -lW "$GAME" | awk '$1=="LOAD" && $NF!="0x4000" && $NF!="0x10000" {bad=1} END {exit bad}' \
    || fail "$GAME is not 16 KB page aligned (link with -Wl,-z,max-page-size=16384)"
fi

SDL_LIB="$BUILD/libs/arm64-v8a/libSDL2.so"
[ -f "$SDL_LIB" ] || "$HERE/build_sdl.sh"

WORK="$BUILD/apk"
rm -rf "$WORK"
mkdir -p "$WORK/gen" "$WORK/classes" "$WORK/dex" "$WORK/pkg/lib/arm64-v8a"

# One version for OpenFayth Setup and the application, always growing: 1.2.3 is 10203 for Android.
VERSION="$(sed -n 's/^version = "\([0-9.]*\)"$/\1/p' "$ROOT/tools/setup/app/Cargo.toml" | head -1)"
IFS=. read -r MAJOR MINOR PATCH <<< "$VERSION"
[ -n "$PATCH" ] || fail "no version in tools/setup/app/Cargo.toml"

"$BT/aapt2" compile --dir "$HERE/res" -o "$WORK/res.zip"
"$BT/aapt2" link -I "$PLATFORM" --manifest "$HERE/AndroidManifest.xml" \
    --version-code $((MAJOR * 10000 + MINOR * 100 + PATCH)) --version-name "$VERSION" \
    --java "$WORK/gen" -o "$WORK/base.apk" "$WORK/res.zip"

find "$SDL_SRC/android-project/app/src/main/java/org/libsdl/app" "$HERE/java" "$WORK/gen" \
    -name '*.java' > "$WORK/sources.txt"
# -parameters: d8 34.0.0 crashes on the unnamed MethodParameters that JDK 21 writes otherwise.
javac -parameters -nowarn -Xlint:-options -encoding UTF-8 -source 8 -target 8 -classpath "$PLATFORM" \
    -d "$WORK/classes" @"$WORK/sources.txt"
find "$WORK/classes" -name '*.class' > "$WORK/classes.txt"
"$BT/d8" --release --min-api 26 --lib "$PLATFORM" --output "$WORK/dex" @"$WORK/classes.txt"

cp "$WORK/dex"/classes*.dex "$WORK/pkg/"
cp "$SDL_LIB" "$WORK/pkg/lib/arm64-v8a/libSDL2.so"
mkdir -p "$WORK/pkg/assets/licenses"
{
    cat "$HERE/NOTICE.txt"
    printf '\n\n===== Credits and third-party licences =====\n\n'
    cat "$ROOT/CREDITS.md"
    printf '\n\n===== GNU General Public License v3.0 =====\n\n'
    cat "$ROOT/LICENSE"
    printf '\n\n===== Additional licence texts =====\n\n'
    for f in "$ROOT"/LICENSES/*.txt \
             "$ROOT"/crates/ffx-engine/fonts/LICENSE-*.txt \
             "$ROOT"/game/ffx-play/src/launcher/fonts/LICENSE-*.txt; do
        printf '\n--- %s ---\n\n' "$(basename "$f")"
        cat "$f"
    done
    printf '\n\n===== SDL2 =====\n\n'
    cat "$SDL_SRC/LICENSE.txt"
} > "$WORK/pkg/assets/licenses/NOTICE.txt"
[ "$GAME" = --shell ] || "$NDK_BIN/llvm-strip" --strip-unneeded -o "$WORK/pkg/lib/arm64-v8a/libmain.so" "$GAME"
[ "$GAME" = --shell ] || "$NDK_BIN/llvm-strip" --strip-unneeded -o "$WORK/pkg/lib/arm64-v8a/libgame_code.so" "$CODE"

python3 -I "$HERE/zip_align.py" pack "$WORK/base.apk" "$WORK/pkg" "$WORK/aligned.apk"

if [ "$GAME" = --shell ]; then
    mkdir -p "$(dirname "$OUT")"
    mv "$WORK/aligned.apk" "$OUT"
    echo "Built $OUT (no game inside, not signed)"
    exit 0
fi

KEY="$BUILD/debug.keystore"
[ -f "$KEY" ] || keytool -genkeypair -keystore "$KEY" -storepass android -keypass android \
    -alias debug -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug"
mkdir -p "$(dirname "$OUT")"
"$BT/apksigner" sign --ks "$KEY" --ks-pass pass:android --key-pass pass:android \
    --v4-signing-enabled false --out "$OUT" "$WORK/aligned.apk"
"$BT/zipalign" -c 4 "$OUT"
python3 -I "$HERE/zip_align.py" check "$OUT"
"$BT/apksigner" verify "$OUT"
echo "Built $OUT"
