#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
app="$root/rust/CommitQuill"

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$app/Cargo.toml" | head -n 1)
arch=$(dpkg --print-architecture)
machine=$(uname -m)

command -v rpmbuild >/dev/null 2>&1 || {
    echo "rpmbuild not found. Install it first: sudo apt install rpm" >&2
    exit 1
}

command -v mksquashfs >/dev/null 2>&1 || {
    echo "mksquashfs not found. Install it first: sudo apt install squashfs-tools" >&2
    exit 1
}

cargo build --release --manifest-path "$app/Cargo.toml"

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

install -Dm755 "$app/target/release/CommitQuill" "$stage/usr/bin/CommitQuill"
install -Dm644 "$app/assets/logo.png" "$stage/usr/share/icons/hicolor/1024x1024/apps/commitquill.png"
install -Dm644 "$root/packaging/CommitQuill.desktop" "$stage/usr/share/applications/CommitQuill.desktop"
install -Dm644 "$root/LICENSE" "$stage/usr/share/doc/commitquill/copyright"

mkdir -p "$root/dist"

# deb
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
deb="$root/dist/CommitQuill-${version}-${arch}.deb"
dpkg-deb --root-owner-group -Zxz -b "$stage" "$deb"

# rpm
mkdir -p "$stage/rpm"
cat > "$stage/rpm/commitquill.spec" <<EOF
Name: commitquill
Version: $version
Release: 1
Summary: Commit message writer for local models
License: MIT
URL: https://github.com/Erogz/CommitQuill

%description
CommitQuill turns the current git diff into a Conventional Commits
message with a local model server. No cloud, no account.

%install
mkdir -p %{buildroot}
cp -a "$stage/usr" %{buildroot}/

%files
%{_bindir}/CommitQuill
%{_datadir}/applications/CommitQuill.desktop
%{_datadir}/icons/hicolor/1024x1024/apps/commitquill.png
%{_docdir}/commitquill/copyright
EOF
rpmbuild -bb \
    --define "_topdir $stage/rpm/top" \
    --define "debug_package %{nil}" \
    --define "_build_id_links none" \
    "$stage/rpm/commitquill.spec"
rpm="$root/dist/CommitQuill-${version}-${machine}.rpm"
install -Dm644 "$(find "$stage/rpm/top/RPMS" -name '*.rpm' | head -n 1)" "$rpm"

# tar.gz
tarball="$root/dist/CommitQuill-${version}-linux-${machine}.tar.gz"
tar -C "$stage" -czf "$tarball" usr

# appimage
# The runtime tag is pinned: the continuous tag is rebuilt and would break the checksum.
runtime="$root/dist/tools/runtime-x86_64"
runtime_url="https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64"
runtime_sha="2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"
if [ ! -f "$runtime" ]; then
    mkdir -p "$root/dist/tools"
    curl -fsSL --retry 3 -o "$runtime" "$runtime_url"
fi
if ! echo "$runtime_sha  $runtime" | sha256sum -c - >/dev/null; then
    rm -f "$runtime"
    echo "AppImage runtime checksum mismatch; rerun to download it again" >&2
    exit 1
fi

appdir="$stage/appimage/CommitQuill.AppDir"
install -Dm755 "$app/target/release/CommitQuill" "$appdir/usr/bin/CommitQuill"
install -Dm644 "$root/packaging/CommitQuill.desktop" "$appdir/CommitQuill.desktop"
install -Dm644 "$app/assets/logo.png" "$appdir/commitquill.png"
cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
exec "$HERE/usr/bin/CommitQuill" "$@"
EOF
chmod +x "$appdir/AppRun"
mksquashfs "$appdir" "$stage/appimage/app.squashfs" -noappend -no-progress
appimage="$root/dist/CommitQuill-${version}-${machine}.AppImage"
cat "$runtime" "$stage/appimage/app.squashfs" > "$appimage"
chmod +x "$appimage"

echo "$deb"
echo "$rpm"
echo "$tarball"
echo "$appimage"
