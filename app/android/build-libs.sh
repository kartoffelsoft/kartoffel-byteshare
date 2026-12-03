#!/usr/bin/env bash


#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

# Adjust this if your Rust crate is located elsewhere.
RUST_DIR="$PROJECT_ROOT"

# Android app's JNI library directory.
JNI_LIBS="$SCRIPT_DIR/app/src/main/jniLibs"

echo "Building Rust library for Android..."

mkdir -p "$JNI_LIBS"

build_android() {
    local target="$1"
    local abi="$2"

    echo "Building $target..."

    cargo ndk \
        --target "$target" \
        --platform 24 \
        -- \
        build --release --manifest-path "$RUST_DIR/Cargo.toml"

    mkdir -p "$JNI_LIBS/$abi"

    # Replace libbyteshare.so with your actual Rust library name.
    cp "$RUST_DIR/target/$target/release/libbyteshare.so" \
       "$JNI_LIBS/$abi/"
}

build_android aarch64-linux-android arm64-v8a
build_android armv7-linux-androideabi armeabi-v7a
build_android x86_64-linux-android x86_64

echo "Android Rust libraries successfully built!"



$HOME/.cargo/bin/cargo run \
    -p uniffi-bindgen \
    -- \
    generate \
    --library target/${TARGET}/${BUILDVARIANT}/libbyteshare_bridge.so \
    --language kotlin \
    --out-dir target/generated/android

