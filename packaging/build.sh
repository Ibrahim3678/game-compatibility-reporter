#!/usr/bin/env bash
# Build all three deliverables on an Arch x86-64 development machine, offline.
set -euo pipefail
export RUSTFLAGS="${RUSTFLAGS:---remap-path-prefix=$HOME=/build}"
cd "$(dirname "$0")/.."
id=game-compatibility-reporter
version=0.1.2
dest="${1:-$PWD/dist}"
mkdir -p "$dest"
dest="$(realpath "$dest")"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
case "$CARGO_TARGET_DIR" in /*) ;; *) CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR";; esac
work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
desktop-file-validate "packaging/$id.desktop"
for size in 16 22 24 32 48 64 96 128 256 512; do
  rsvg-convert -w "$size" -h "$size" -o "packaging/icons/$size.png" "packaging/$id.svg"
done
cargo build --release --offline --locked --bin "$id"
install -Dm755 "$CARGO_TARGET_DIR/release/$id" "bin/$id"
cargo build --release --offline --locked --features installer --bin reporter-setup
install -m755 "$CARGO_TARGET_DIR/release/reporter-setup" "$dest/Game-Compatibility-Reporter-$version-x86_64.run"
tar --owner=0 --group=0 -czf "$work/reporter-$version.tar.gz" bin README.md INSTALL.md USAGE.md BUILDING.md LICENSE THIRD_PARTY_NOTICES.txt docs "packaging/$id.desktop" "packaging/$id.svg" packaging/icons
checksum=$(sha256sum "$work/reporter-$version.tar.gz")
sed "s/@CHECKSUM@/${checksum%% *}/" packaging/PKGBUILD.in > "$work/PKGBUILD"
(
  cd "$work"
  export PKGDEST="$work" SRCDEST="$work" BUILDDIR="$work" PACKAGER="Ibrahim3678 <Ibrahim3678@users.noreply.github.com>"
  makepkg --noconfirm --nosign
  install -m644 "$id-$version-1-x86_64.pkg.tar.zst" "$dest/"
)
tar --owner=0 --group=0 --transform="s,^,$id/," -czf "$dest/Game-Compatibility-Reporter-$version-linux-x86_64.tar.gz" Cargo.toml Cargo.lock README.md INSTALL.md USAGE.md BUILDING.md LICENSE THIRD_PARTY_NOTICES.txt .gitignore src tests docs packaging
