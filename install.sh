#!/bin/sh
# Install a prebuilt pxd binary from the GitHub releases of baenv/pel6. Linux and macOS, x86_64 and arm64.
#
#   curl -fsSL https://raw.githubusercontent.com/baenv/pel6/main/install.sh | sh
#
# PXD_VERSION=v0.1.0     install that release instead of the latest
# PXD_INSTALL_DIR=DIR    install into DIR instead of ~/.local/bin
set -eu

REPO="baenv/pel6"
DIR="${PXD_INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${PXD_VERSION:-latest}"

fail() {
    echo "install.sh: $1" >&2
    exit 1
}

case "$(uname -s)" in
    Linux) os="unknown-linux-musl" ;;
    Darwin) os="apple-darwin" ;;
    *) fail "no prebuilt pxd for $(uname -s); build it with: cargo build --release" ;;
esac
case "$(uname -m)" in
    x86_64 | amd64) arch="x86_64" ;;
    arm64 | aarch64) arch="aarch64" ;;
    *) fail "no prebuilt pxd for $(uname -m); build it with: cargo build --release" ;;
esac

archive="pxd-$arch-$os.tar.gz"
if [ "$VERSION" = "latest" ]; then
    base="https://github.com/$REPO/releases/latest/download"
else
    base="https://github.com/$REPO/releases/download/$VERSION"
fi

command -v curl >/dev/null 2>&1 || fail "curl is required"
command -v tar >/dev/null 2>&1 || fail "tar is required"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

echo "downloading $base/$archive"
curl -fsSL "$base/$archive" -o "$tmp/$archive" || fail "could not download $archive ($VERSION); see https://github.com/$REPO/releases"
curl -fsSL "$base/SHA256SUMS" -o "$tmp/SHA256SUMS" || fail "could not download SHA256SUMS ($VERSION)"

want=$(awk -v f="$archive" '$2 == f { print $1 }' "$tmp/SHA256SUMS")
[ -n "$want" ] || fail "$archive is not listed in SHA256SUMS"
if command -v sha256sum >/dev/null 2>&1; then
    got=$(sha256sum "$tmp/$archive" | awk '{ print $1 }')
elif command -v shasum >/dev/null 2>&1; then
    got=$(shasum -a 256 "$tmp/$archive" | awk '{ print $1 }')
else
    fail "sha256sum or shasum is required to check the download"
fi
[ "$got" = "$want" ] || fail "checksum mismatch for $archive: expected $want, got $got"

tar -xzf "$tmp/$archive" -C "$tmp"
mkdir -p "$DIR"
mv "$tmp/pxd" "$DIR/pxd"
chmod 755 "$DIR/pxd"

echo "installed $DIR/pxd"
case ":$PATH:" in
    *":$DIR:"*) ;;
    *) echo "$DIR is not on your PATH; add it with: export PATH=\"$DIR:\$PATH\"" ;;
esac
