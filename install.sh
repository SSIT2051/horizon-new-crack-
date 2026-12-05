#!/bin/sh
# Installs Horizon Offline Launcher on Linux (x86-64) or macOS (Apple Silicon), for this user only.
#   curl -fsSL https://github.com/gerdaroot/Horizon-Offline-Launcher/releases/latest/download/install.sh | sh
# From a fork, set HORIZON_REPO (the release must exist there):
#   curl -fsSL https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/install.sh | HORIZON_REPO=SSIT2051/horizon-new-crack- sh
# Linux: ~/.local/share/horizon-offline-launcher, `horizon-offline-launcher` in ~/.local/bin, and
# the launcher adds itself to the applications menu when it first starts.
# macOS: ~/Applications/Horizon Offline Launcher/, `horizon-offline-launcher` in ~/.local/bin.
set -eu

REPO="${HORIZON_REPO:-gerdaroot/Horizon-Offline-Launcher}"
GITHUB="${HORIZON_GITHUB:-https://github.com}"
BASE="$GITHUB/$REPO/releases/latest/download"

case "$(uname -s)" in
  Linux)
    ASSET="horizon-launcher-linux-x86_64.tar.gz"
    DIR="${XDG_DATA_HOME:-$HOME/.local/share}/horizon-offline-launcher"
    ;;
  Darwin)
    ASSET="horizon-launcher-macos-arm64.zip"
    DIR="$HOME/Applications/Horizon Offline Launcher"
    ;;
  *)
    echo "Unsupported system: $(uname -s). On Windows run install.ps1." >&2
    exit 1
    ;;
esac

echo "Horizon Offline Launcher"
echo "  Downloading $ASSET"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
curl -fL --progress-bar "$BASE/$ASSET" -o "$TMP/$ASSET"

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{print $1}'
  else return 1; fi
}
if curl -fsSL "$BASE/SHA256SUMS" -o "$TMP/SHA256SUMS" 2>/dev/null; then
  EXPECTED="$(awk -v a="$ASSET" '$2 == a || $2 == "*" a { print $1; exit }' "$TMP/SHA256SUMS")"
  if [ -n "$EXPECTED" ]; then
    ACTUAL="$(sha256 "$TMP/$ASSET")" || { echo "No sha256sum or shasum to check the download." >&2; exit 1; }
    [ "$EXPECTED" = "$ACTUAL" ] || { echo "Checksum mismatch for $ASSET." >&2; exit 1; }
  fi
fi

mkdir -p "$DIR"
case "$ASSET" in
  *.tar.gz) tar -xzf "$TMP/$ASSET" -C "$TMP" ;;
  *.zip) (cd "$TMP" && unzip -q "$ASSET") ;;
esac
mv -f "$TMP/horizon-launcher" "$DIR/horizon-offline-launcher"
chmod +x "$DIR/horizon-offline-launcher"
# macOS asks before opening downloaded programs that aren't notarized.
if [ "$(uname -s)" = Darwin ]; then
  xattr -dr com.apple.quarantine "$DIR" 2>/dev/null || true
fi

mkdir -p "$HOME/.local/bin"
ln -sf "$DIR/horizon-offline-launcher" "$HOME/.local/bin/horizon-offline-launcher"
echo "  Installed in $DIR"
echo "  Start it with: horizon-offline-launcher"
case ":$PATH:" in
  *":$HOME/.local/bin:"*) ;;
  *) echo "  (~/.local/bin is not on your PATH: add it, or run $DIR/horizon-offline-launcher)" ;;
esac
echo "  Next: open the launcher, press Prepare (it uses your Minecraft 26.3), then Play."
