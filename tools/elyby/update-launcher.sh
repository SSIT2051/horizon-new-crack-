#!/usr/bin/env bash
# Updates Horizon Offline Launcher from a GitHub fork's releases.
#
#   curl -fsSL https://raw.githubusercontent.com/SSIT2051/horizon-new-crack-/elyby-auth/tools/elyby/update-launcher.sh -o update-horizon
#   less update-horizon
#   bash update-horizon --check
#   bash update-horizon
#
# Downloads over HTTPS and checks the release's SHA256SUMS before replacing anything.
set -euo pipefail

REPO="${HORIZON_REPO:-SSIT2051/horizon-new-crack-}"
API="${HORIZON_API:-https://api.github.com}"
GITHUB="${HORIZON_GITHUB:-https://github.com}"
TAG=""
INSTALL_DIR=""
CHECK=0
DRY_RUN=0
FORCE=0
VERIFY=1
TOKEN="${GITHUB_TOKEN:-}"

usage() {
    cat <<EOF
Update Horizon Offline Launcher from $REPO.

Usage: $(basename "$0") [options]

  --check              Only compare the installed version with the latest release.
  --dry-run            Download and verify, but do not replace the launcher.
  --force              Reinstall even when the installed version is current.
  --repo OWNER/REPO    Release repository (default: $REPO).
  --tag TAG            Release tag (default: the latest release).
  --install-dir DIR    Where the launcher is installed (default: found on PATH).
  --no-verify          Skip the SHA256SUMS check (not recommended).
  -h, --help           Show this help.

Environment: HORIZON_REPO, HORIZON_LAUNCHER (path to the installed binary),
GITHUB_TOKEN (for a private repository or a higher API rate limit).

Exit codes: 0 up to date or updated, 1 update available (--check), 2 error.
EOF
}

say() { printf '  %s\n' "$*"; }
warn() { printf 'warning: %s\n' "$*" >&2; }
fail() { printf 'error: %s\n' "$*" >&2; exit 2; }

while [[ $# -gt 0 ]]; do
    case "$1" in
        --check) CHECK=1; shift ;;
        --dry-run) DRY_RUN=1; shift ;;
        --force) FORCE=1; shift ;;
        --repo) [[ $# -ge 2 ]] || fail "--repo needs a value"; REPO="$2"; shift 2 ;;
        --tag) [[ $# -ge 2 ]] || fail "--tag needs a value"; TAG="$2"; shift 2 ;;
        --install-dir) [[ $# -ge 2 ]] || fail "--install-dir needs a value"; INSTALL_DIR="$2"; shift 2 ;;
        --no-verify) VERIFY=0; shift ;;
        -h|--help) usage; exit 0 ;;
        *) fail "unknown option: $1 (try --help)" ;;
    esac
done

command -v curl >/dev/null 2>&1 || fail "curl is required"

case "$(uname -s)" in
    Linux)
        case "$(uname -m)" in
            x86_64|amd64) ASSET="horizon-launcher-linux-x86_64.tar.gz"; KIND=tar ;;
            *) fail "Linux builds are x86_64 only; this machine is $(uname -m)" ;;
        esac
        BINARY="horizon-launcher"
        ;;
    Darwin)
        case "$(uname -m)" in
            arm64|aarch64) ASSET="horizon-launcher-macos-arm64.zip" ;;
            x86_64) ASSET="horizon-launcher-macos-x64.zip" ;;
            *) fail "unsupported macOS architecture: $(uname -m)" ;;
        esac
        BINARY="horizon-launcher"
        KIND=zip
        ;;
    MINGW*|MSYS*|CYGWIN*)
        case "$(uname -m)" in
            x86_64|amd64) ASSET="horizon-launcher-windows-x64.zip" ;;
            aarch64|arm64) ASSET="horizon-launcher-windows-arm64.zip" ;;
            *) fail "unsupported Windows architecture: $(uname -m)" ;;
        esac
        BINARY="horizon-launcher.exe"
        KIND=zip
        ;;
    *) fail "unsupported system: $(uname -s)" ;;
esac

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

fetch() {
    if [[ -n "$TOKEN" ]]; then
        curl -H "Authorization: Bearer $TOKEN" "$@"
    else
        curl "$@"
    fi
}

# The latest release redirects to /releases/tag/<tag>; no API rate limit needed.
resolve_tag() {
    if [[ -n "$TAG" ]]; then
        printf '%s\n' "$TAG"
        return 0
    fi
    local location
    location="$(fetch -fsSI "$GITHUB/$REPO/releases/latest" 2>/dev/null \
        | tr -d '\r' | awk 'tolower($1) == "location:" { print $2 }' | tail -1)"
    if [[ -z "$location" ]]; then
        location="$(fetch -fsSL -H 'Accept: application/vnd.github+json' \
            "$API/repos/$REPO/releases/latest" 2>/dev/null \
            | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -1)"
    fi
    [[ -n "$location" ]] || return 1
    location="${location%%\?*}"
    location="${location##*/}"
    printf '%s\n' "${location//%40/@}"
}

# 0 when $1 is newer than $2; both are dotted numeric versions.
version_gt() {
    awk -v a="$1" -v b="$2" 'BEGIN {
        na = split(a, x, "[.-]"); nb = split(b, y, "[.-]");
        n = (na > nb ? na : nb);
        for (i = 1; i <= n; i++) {
            ai = (i <= na ? x[i] + 0 : 0);
            bi = (i <= nb ? y[i] + 0 : 0);
            if (ai > bi) exit 0;
            if (ai < bi) exit 1;
        }
        exit 1;
    }'
}

find_binary() {
    if [[ -n "${HORIZON_LAUNCHER:-}" && -x "$HORIZON_LAUNCHER" ]]; then
        printf '%s\n' "$HORIZON_LAUNCHER"
        return 0
    fi
    local name path
    for name in horizon-offline-launcher horizon-launcher; do
        if path="$(command -v "$name" 2>/dev/null)"; then
            printf '%s\n' "$path"
            return 0
        fi
    done
    case "$(uname -s)" in
        Linux)
            for path in "$HOME/.local/share/horizon-offline-launcher/horizon-offline-launcher" \
                        "$HOME/.local/bin/horizon-offline-launcher"; do
                [[ -x "$path" ]] && { printf '%s\n' "$path"; return 0; }
            done
            ;;
        Darwin)
            for path in "$HOME/Applications/Horizon Offline Launcher/horizon-offline-launcher" \
                        "$HOME/.local/bin/horizon-offline-launcher"; do
                [[ -x "$path" ]] && { printf '%s\n' "$path"; return 0; }
            done
            ;;
        MINGW*|MSYS*|CYGWIN*)
            for path in "${LOCALAPPDATA:-$HOME/AppData/Local}/Programs/HorizonOfflineLauncher/horizon-offline-launcher.exe" \
                        "${LOCALAPPDATA:-$HOME/AppData/Local}/Programs/HorizonOfflineLauncher/horizon-launcher.exe"; do
                [[ -f "$path" ]] && { printf '%s\n' "$path"; return 0; }
            done
            ;;
    esac
    return 1
}

sha256_file() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{ print $1 }'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{ print $1 }'
    else
        fail "neither sha256sum nor shasum is installed"
    fi
}

say "Horizon Offline Launcher updater"
say "Repository: $REPO"

LATEST_TAG="$(resolve_tag)" || fail "no releases found at $GITHUB/$REPO/releases"
LATEST="${LATEST_TAG#launcher@}"
[[ "$LATEST" =~ ^[0-9]+(\.[0-9]+)+ ]] || fail "unexpected release tag: $LATEST_TAG"

if [[ -n "$INSTALL_DIR" ]]; then
    TARGET="$INSTALL_DIR/horizon-offline-launcher"
    case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) TARGET="$TARGET.exe" ;; esac
    INSTALLED=""
elif TARGET="$(find_binary)"; then
    INSTALLED="$("$TARGET" --version 2>/dev/null | grep -Eo '[0-9]+(\.[0-9]+)+' | head -1 || true)"
else
    fail "Horizon Offline Launcher is not installed; run install.sh first, or pass --install-dir"
fi

while [[ -L "$TARGET" ]]; do
    link="$(readlink "$TARGET")"
    case "$link" in
        /*) TARGET="$link" ;;
        *) TARGET="$(dirname "$TARGET")/$link" ;;
    esac
done

say "Installed: ${INSTALLED:-none}"
say "Latest:    $LATEST"

if [[ -n "$INSTALLED" && "$FORCE" -eq 0 ]] && ! version_gt "$LATEST" "$INSTALLED"; then
    say "Up to date."
    exit 0
fi

if [[ "$CHECK" -eq 1 ]]; then
    say "Update available: $LATEST"
    exit 1
fi

BASE="$GITHUB/$REPO/releases/download/$LATEST_TAG"
say "Downloading $ASSET"
fetch -fL --progress-bar "$BASE/$ASSET" -o "$TMP/$ASSET" \
    || fail "download failed: $BASE/$ASSET"

if [[ "$VERIFY" -eq 1 ]]; then
    if fetch -fsSL "$BASE/SHA256SUMS" -o "$TMP/SHA256SUMS" 2>/dev/null; then
        EXPECTED="$(awk -v a="$ASSET" '$2 == a || $2 == "*" a { print $1; exit }' "$TMP/SHA256SUMS")"
        [[ -n "$EXPECTED" ]] || fail "SHA256SUMS has no entry for $ASSET"
        ACTUAL="$(sha256_file "$TMP/$ASSET")"
        [[ "$EXPECTED" = "$ACTUAL" ]] || fail "checksum mismatch for $ASSET"
        say "Checksum verified."
    else
        fail "this release has no SHA256SUMS; pass --no-verify to skip the check"
    fi
else
    warn "checksum verification is off"
fi

mkdir -p "$TMP/unpack"
case "$KIND" in
    tar) tar -xzf "$TMP/$ASSET" -C "$TMP/unpack" ;;
    zip)
        if command -v unzip >/dev/null 2>&1; then
            unzip -q -o "$TMP/$ASSET" -d "$TMP/unpack"
        elif command -v powershell.exe >/dev/null 2>&1; then
            powershell.exe -NoProfile -Command \
                "Expand-Archive -LiteralPath '$(cygpath -w "$TMP/$ASSET")' -DestinationPath '$(cygpath -w "$TMP/unpack")' -Force"
        else
            fail "unzip is required"
        fi
        ;;
esac

NEW_BIN="$(find "$TMP/unpack" -type f -name "$BINARY" | head -1)"
[[ -n "$NEW_BIN" ]] || fail "the archive has no $BINARY"

if [[ "$DRY_RUN" -eq 1 ]]; then
    say "Would install $LATEST to $TARGET"
    exit 0
fi

case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*)
        if tasklist.exe 2>/dev/null | grep -qi 'horizon-offline-launcher.exe'; then
            fail "close Horizon Offline Launcher before updating it"
        fi
        ;;
esac

mkdir -p "$(dirname "$TARGET")"
if [[ -e "$TARGET" ]]; then
    cp -p "$TARGET" "$TARGET.bak"
    say "Backed up the old launcher to $TARGET.bak"
fi
if command -v install >/dev/null 2>&1; then
    install -m 755 "$NEW_BIN" "$TARGET"
else
    cp "$NEW_BIN" "$TARGET"
    chmod 755 "$TARGET" 2>/dev/null || true
fi

case "$(uname -s)" in
    Darwin) xattr -dr com.apple.quarantine "$TARGET" 2>/dev/null || true ;;
esac

say "Updated to $LATEST at $TARGET"
