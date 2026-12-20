#!/usr/bin/env bash
# Package the same tested binary in both system formats.
set -euo pipefail
cd "$(dirname "$0")/.."
id=game-compatibility-reporter
export VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
dest="${1:-$PWD/dist}"
mkdir -p "$dest"
dest=$(realpath "$dest")
for kind in deb rpm; do
  if [[ "$kind" == deb ]]; then name="${id}_${VERSION}-1_amd64.deb"; else name="$id-$VERSION-1.x86_64.rpm"; fi
  nfpm package -f packaging/nfpm.yaml -p "$kind" -t "$dest/$name"
done
tar --owner=0 --group=0 --transform="s,^,$id/," -czf "$dest/Game-Compatibility-Reporter-$VERSION-source.tar.gz" Cargo.toml Cargo.lock README.md INSTALL.md USAGE.md BUILDING.md LICENSE THIRD_PARTY_NOTICES.txt .gitignore src tests docs packaging
(cd "$dest" && sha256sum ./*.deb ./*.rpm ./*.run ./*-source.tar.gz >SHA256SUMS)
