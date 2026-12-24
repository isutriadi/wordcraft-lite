#!/usr/bin/env bash
# Cross-compile the GUI against real Alpine armhf libraries. Static musl
# cannot dlopen the X11 and GL drivers used by winit/glutin.
set -euo pipefail
cd "$(dirname "$0")/../.."
export LC_ALL=C
target=arm-unknown-linux-musleabihf
manifest=apps/wordcraft-lite/Cargo.toml
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=false
work=$(mktemp -d)
export ALPINE_ROOT="$work/root"
mkdir "$ALPINE_ROOT"
image=alpine:3.23
# Take the ARM signing keys and package database from the matching platform.
container=$(docker create --pull=always --platform linux/arm/v6 "$image" /bin/true)
trap 'docker rm -f "$container" >/dev/null; sudo rm -rf "$work"' EXIT
docker export "$container" | tar -xf - -C "$ALPINE_ROOT" --no-same-owner
docker run --rm --platform linux/amd64 -v "$ALPINE_ROOT:/target" "$image" \
  apk --root /target --arch armhf --no-cache --no-scripts add \
  musl-dev gcc linux-headers libgcc libx11 libxcursor libxi libxrandr libxkbcommon-x11 \
  mesa-gl mesa-egl mesa-dri-gallium font-dejavu
cat "$ALPINE_ROOT/etc/alpine-release"
test -f "$ALPINE_ROOT/lib/ld-musl-armhf.so.1"
gcc_dir=$(find "$ALPINE_ROOT/usr/lib/gcc" -name crtbeginS.o -printf '%h\n' -quit)
test -n "$gcc_dir"
export ALPINE_GCC="$gcc_dir"
# Do not resolve an absolute libc.so symlink against the Ubuntu build host.
sudo ln -sfn ../../lib/ld-musl-armhf.so.1 "$ALPINE_ROOT/usr/lib/libc.so"
cat > "$work/arm-cc" <<'CC'
#!/bin/sh
exec clang --target=arm-linux-musleabihf --sysroot="$ALPINE_ROOT" \
  -march=armv6 -marm -mfpu=vfp -mfloat-abi=hard -fuse-ld=lld \
  -B"$ALPINE_GCC/" -B"$ALPINE_ROOT/usr/lib/" -L"$ALPINE_GCC" \
  -Wl,--dynamic-linker=/lib/ld-musl-armhf.so.1 "$@"
CC
chmod +x "$work/arm-cc"
export CARGO_TARGET_ARM_UNKNOWN_LINUX_MUSLEABIHF_LINKER="$work/arm-cc"
export CC_arm_unknown_linux_musleabihf="$work/arm-cc"
export AR_arm_unknown_linux_musleabihf=llvm-ar
export CARGO_TARGET_ARM_UNKNOWN_LINUX_MUSLEABIHF_RUSTFLAGS="-C target-cpu=arm1176jzf-s -C target-feature=-crt-static -C link-self-contained=no"
export CARGO_TARGET_ARM_UNKNOWN_LINUX_MUSLEABIHF_RUNNER="qemu-arm-static -cpu arm1176 -L $ALPINE_ROOT"
# Validate the linker and loader before compiling the whole dependency graph.
echo 'fn main() { println!("ARMv6 musl loader OK"); }' > "$work/probe.rs"
rustc --target "$target" -C linker="$work/arm-cc" -C target-cpu=arm1176jzf-s \
  -C target-feature=-crt-static -C link-self-contained=no "$work/probe.rs" -o "$work/probe"
qemu-arm-static -cpu arm1176 -L "$ALPINE_ROOT" "$work/probe"
cargo build --locked --release --target "$target" --manifest-path "$manifest"
bin="$CARGO_TARGET_DIR/$target/release/wordcraft-lite"
arm-linux-gnueabihf-strip "$bin"
file "$bin"
readelf -l "$bin" | grep -F 'Requesting program interpreter: /lib/ld-musl-armhf.so.1]'
readelf -d "$bin" | grep NEEDED
attrs=$(readelf -A "$bin")
echo "$attrs"
grep -Eq 'Tag_CPU_arch: v6(KZ|K)?$' <<< "$attrs"
grep -q 'Tag_ABI_VFP_args: VFP registers' <<< "$attrs"
if grep -Eq 'Advanced_SIMD|VFPv[3-9]|Thumb-2' <<< "$attrs"; then exit 1; fi
qemu-arm-static -cpu arm1176 -L "$ALPINE_ROOT" "$bin" --check-runtime | grep -F 'arm / musl'
cargo test --locked --release --target "$target" --manifest-path "$manifest"
# Exercise both modes that need no GL with GLX disabled, before loading Mesa in classic mode.
xvfb-run -a -s '-screen 0 800x600x16 -extension GLX' bash ports/armv6/page-window.sh qemu-arm-static -cpu arm1176 -L "$ALPINE_ROOT" "$bin"
xvfb-run -a -s '-screen 0 800x600x16 -extension GLX' bash ports/armv6/direct-window.sh qemu-arm-static -cpu arm1176 -L "$ALPINE_ROOT" "$bin" --direct
# Exercise the same executable against Xvfb with Alpine's software GL stack.
xvfb-run -a -s '-screen 0 1024x768x24' bash ports/armv6/alpine-window.sh "$bin"
