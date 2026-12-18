#!/bin/sh
# Run from any directory. No downloads of toolchains or system packages.
set -eu
cd "$(dirname "$0")/../.."
target=arm-unknown-linux-gnueabihf
case "${1:-armv6}" in
  host)
    version=$(rustc -vV)
    target=$(echo "$version" | sed -n 's/^host: //p')
    test -n "$target"
    ;;
  armv6)
    : "${PI_CC:?Set PI_CC to an absolute ARMv6 hard-float GCC path using a Raspberry Pi OS sysroot}"
    case "$PI_CC" in /*) ;; *) echo "PI_CC must be absolute" >&2; exit 2 ;; esac
    test -x "$PI_CC"
    flags="-march=armv6 -marm -mfpu=vfp -mfloat-abi=hard"
    # A compiler wrapper can supply --sysroot and matching startup objects.
    macros=$("$PI_CC" $flags -dM -E -x c /dev/null)
    for macro in '__ARM_ARCH 6' '__ARM_PCS_VFP 1'; do
      echo "$macros" | grep -qx "#define $macro" || {
        echo "Compiler lacks $macro" >&2; exit 1;
      }
    done
    export CC_arm_unknown_linux_gnueabihf="$PI_CC"
    export CFLAGS_arm_unknown_linux_gnueabihf="$flags"
    export CARGO_TARGET_ARM_UNKNOWN_LINUX_GNUEABIHF_LINKER="$PI_CC"
    export CARGO_TARGET_ARM_UNKNOWN_LINUX_GNUEABIHF_RUSTFLAGS="-C target-cpu=arm1176jzf-s -C link-arg=-march=armv6 -C link-arg=-marm -C link-arg=-mfpu=vfp -C link-arg=-mfloat-abi=hard"
    ;;
  *) echo "usage: sh ports/armv6/build.sh [armv6|host]" >&2; exit 2 ;;
esac
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_STRIP=symbols
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
out=${CARGO_TARGET_DIR:-target}/$target/release/examples/lite_docx
cargo build --locked --release --target "$target" --target-dir "${CARGO_TARGET_DIR:-target}" -p wordcraft-docx --example lite_docx
if [ "$target" = arm-unknown-linux-gnueabihf ]; then
  export LC_ALL=C
  attrs=$(readelf -A "$out")
  echo "$attrs"
  echo "$attrs" | grep -Eq 'Tag_CPU_arch: v6(KZ|K)?$' || { echo "Check ARM architecture" >&2; exit 1; }
  echo "$attrs" | grep -q 'Tag_ABI_VFP_args: VFP registers' || { echo "Check float ABI" >&2; exit 1; }
  if echo "$attrs" | grep -Eq 'Advanced_SIMD|VFPv[3-9]|Thumb-2'; then
    echo "Incompatible ARM features" >&2; exit 1
  fi
fi
echo "$out"
