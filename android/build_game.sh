#!/usr/bin/env bash
# Builds the game as libmain.so (engine) and libgame_code.so (translated game) for Android arm64-v8a. Generate the game's code first:
#   python3 tools/generate.py --iso "/path/to/Final Fantasy X.iso"
#   rustup target add aarch64-linux-android
# JOBS (default 1): parallel compilation jobs. PROFILE (default quick): cargo profile.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
[ -d "$ROOT/game/generated" ] || { echo "build_game: run tools/generate.py first" >&2; exit 1; }
PROFILE="${PROFILE:-quick}"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK_BIN/aarch64-linux-android26-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/game/target}"
cargo build --manifest-path "$ROOT/game/Cargo.toml" -p ffx-play --lib --profile "$PROFILE" \
    --target aarch64-linux-android -j"${JOBS:-1}"
cargo build --manifest-path "$ROOT/game/generated/Cargo.toml" -p game-code --profile "$PROFILE" \
    --target aarch64-linux-android -j"${JOBS:-1}"
mkdir -p "$BUILD"
cp "$CARGO_TARGET_DIR/aarch64-linux-android/$PROFILE/libgame_code.so" "$BUILD/libgame_code.so"
cp "$CARGO_TARGET_DIR/aarch64-linux-android/$PROFILE/libmain.so" "$BUILD/libmain.so"
echo "Built $BUILD/libmain.so"
