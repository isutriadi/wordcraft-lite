#!/bin/sh
# Run in the cross-rs arm-unknown-linux-gnueabihf toolchain image.
set -eu
cd "$(dirname "$0")/../.."
target=arm-unknown-linux-gnueabihf
export CARGO_TARGET_ARM_UNKNOWN_LINUX_GNUEABIHF_RUSTFLAGS="-C target-cpu=arm1176jzf-s"
export CFLAGS_arm_unknown_linux_gnueabihf="-march=armv6 -mfpu=vfp -mfloat-abi=hard -marm"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=false
# WordCraft Lite is its own Cargo workspace; keep its output in the root target/.
export CARGO_TARGET_DIR="$PWD/target"
manifest=apps/wordcraft-lite/Cargo.toml
cargo build --locked --release --target "$target" --manifest-path "$manifest"
bin=target/$target/release/wordcraft-lite
export LC_ALL=C
attrs=$("$target-readelf" -A "$bin")
echo "$attrs"
echo "$attrs" | grep -Eq 'Tag_CPU_arch: v6(KZ|K)?$'
echo "$attrs" | grep -q 'Tag_ABI_VFP_args: VFP registers'
if echo "$attrs" | grep -Eq 'Advanced_SIMD|VFPv[3-9]|Thumb-2'; then exit 1; fi
"$target-strip" "$bin"
# Exercise the actual document engine on ARM without requiring an X server.
export QEMU_CPU=arm1176
cargo test --locked --release --target "$target" --manifest-path "$manifest"
