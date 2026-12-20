#!/usr/bin/env bash
# Build both binaries against a glibc baseline and stage a single common payload.
set -euo pipefail
export RUSTFLAGS="${RUSTFLAGS:---remap-path-prefix=$HOME=/build}"
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
id=game-compatibility-reporter
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
dest="${1:-$PWD/dist}"
mkdir -p "$dest" "$CARGO_TARGET_DIR"
dest="$(realpath "$dest")"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
flags=()
if [[ -n "${BASE_LIBDIR:-}" ]]; then
  # Ensure the linker sees the baseline libc even on a newer build host.
  base=$(realpath "$BASE_LIBDIR")
  extra=$(cc -print-file-name=libc_nonshared.a)
  for f in "$base/libc.so.6" "$base/ld-linux-x86-64.so.2" "$extra"; do test -f "$f"; done
  printf 'GROUP ( "%s/libc.so.6" "%s" AS_NEEDED ( "%s/ld-linux-x86-64.so.2" ) )\n' "$base" "$extra" "$base" >"$tmp/libc.so"
  flags=(-L "native=$tmp")
fi
build(){
  local bin=$1 target=$2
  shift 2
  cargo rustc --offline --release --locked --bin "$bin" "$@" -- "${flags[@]}"
  local artifact="$CARGO_TARGET_DIR/release/$bin"
  local max
  max=$(readelf --version-info "$artifact" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)
  echo "$bin requires up to $max"
  [[ "$(printf '%s\n' "$max" GLIBC_2.34 | sort -V | tail -1)" == GLIBC_2.34 ]] || {
    echo "Use an older build runtime or set BASE_LIBDIR to a compatible libc directory." >&2
    exit 1
  }
  install -Dm755 "$artifact" "$target"
}
desktop-file-validate "packaging/$id.desktop"
build "$id" "bin/$id"
build reporter-setup "$dest/Game-Compatibility-Reporter-$version-x86_64.run" --features installer
if [[ "${BINARIES_ONLY:-0}" == 1 ]]; then exit 0; fi
bash ./packaging/native.sh "$dest"
