#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
app="$root/rust/CommitQuill"

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$app/Cargo.toml" | head -n 1)
arch=$(dpkg --print-architecture)

cargo build --release --manifest-path "$app/Cargo.toml"

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

install -Dm755 "$app/target/release/CommitQuill" "$stage/usr/bin/CommitQuill"
install -Dm644 "$app/assets/logo.png" "$stage/usr/share/icons/hicolor/1024x1024/apps/commitquill.png"
install -Dm644 "$root/packaging/CommitQuill.desktop" "$stage/usr/share/applications/CommitQuill.desktop"
install -Dm644 "$root/LICENSE" "$stage/usr/share/doc/commitquill/copyright"

mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<EOF
Package: commitquill
Version: $version
Section: devel
Priority: optional
Architecture: $arch
Maintainer: Erogz <erogz@users.noreply.github.com>
Homepage: https://github.com/Erogz/CommitQuill
Depends: libc6, libfontconfig1, libxkbcommon0, libwayland-client0, libssl3
Description: Commit message writer for local models
 CommitQuill turns the current git diff into a Conventional Commits
 message with a local model server. No cloud, no account.
EOF

mkdir -p "$root/dist"
output="$root/dist/CommitQuill-${version}-${arch}.deb"
dpkg-deb --root-owner-group -Zxz -b "$stage" "$output"
echo "$output"
