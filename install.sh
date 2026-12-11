#!/bin/sh
set -eu

REPO='utsavshrestha-055/alfred-alias'
VERSION=${VERSION:-}

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  C_ACCENT=$(printf '\033[1;33m')
  C_MUTED=$(printf '\033[2m')
  C_ERR=$(printf '\033[1;31m')
  C_RESET=$(printf '\033[0m')
else
  C_ACCENT=''
  C_MUTED=''
  C_ERR=''
  C_RESET=''
fi

step() {
  printf '%s[%s]%s %s\n' "$C_ACCENT" "$1" "$C_RESET" "$2"
}

ok() {
  printf '  %s[OK]%s %s\n' "$C_ACCENT" "$C_RESET" "$1"
}

info() {
  printf '  %s%s%s\n' "$C_MUTED" "$1" "$C_RESET"
}

fail() {
  printf '%s[ERROR]%s %s\n' "$C_ERR" "$C_RESET" "$1" >&2
  if [ -n "${2:-}" ]; then
    printf '  %s\n' "$2" >&2
  fi
  exit 1
}

format_bytes() {
  awk -v bytes="$1" 'BEGIN {
    if (bytes >= 1048576) printf "%.2f MB", bytes / 1048576;
    else if (bytes >= 1024) printf "%.1f KB", bytes / 1024;
    else printf "%d B", bytes;
  }'
}

printf '%salfred-alias installer%s\n' "$C_ACCENT" "$C_RESET"

if [ -z "$VERSION" ]; then
  step '1/5' 'Checking GitHub for the latest release...'
  LATEST_URL=$(curl -fsSL -o /dev/null -w '%{url_effective}' --retry 2 "https://github.com/$REPO/releases/latest" 2>/dev/null || true)
  VERSION=$(printf '%s' "$LATEST_URL" | sed -n 's|.*/tag/v\([^/?#]*\).*|\1|p')
  if [ -z "$VERSION" ]; then
    if ! RELEASE_JSON=$(curl -fsSL --retry 2 "https://api.github.com/repos/$REPO/releases/latest"); then
      fail "Could not fetch a published release for $REPO." \
        "Verify your internet connection, or build from source: git clone https://github.com/$REPO.git && cd alfred-alias && cargo build --release"
    fi
    VERSION=$(printf '%s' "$RELEASE_JSON" | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"v\([^"]*\)".*/\1/p')
  fi
  [ -n "$VERSION" ] || fail 'GitHub returned a release response without a vX.Y.Z tag.'
else
  VERSION=${VERSION#v}
  step '1/5' "Using requested release v$VERSION..."
fi
ok "Release: v$VERSION"

step '2/5' 'Detecting operating system and CPU...'
OS=$(uname -s)
ARCH=$(uname -m)
case "$OS:$ARCH" in
  Linux:x86_64) TARGET=x86_64-unknown-linux-gnu ;;
  Linux:aarch64|Linux:arm64) TARGET=aarch64-unknown-linux-gnu ;;
  Darwin:x86_64) TARGET=x86_64-apple-darwin ;;
  Darwin:arm64|Darwin:aarch64) TARGET=aarch64-apple-darwin ;;
  *) fail "Unsupported platform: $OS $ARCH" "Prebuilt Unix binaries support Linux/macOS on x86_64 and arm64." ;;
esac

DEST=${INSTALL_DIR:-"$HOME/.local/bin"}
ASSET="alfred-alias-v$VERSION-$TARGET"
BASE="https://github.com/$REPO/releases/download/v$VERSION"
ok "Platform: $OS ($ARCH) -> $TARGET"
info "Destination: $DEST/alfred-alias"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

download() {
  description=$1
  url=$2
  destination=$3
  step_num=$4
  step "$step_num" "$description"
  info "$url"
  if [ -t 2 ]; then
    curl_flags='--progress-bar'
  else
    curl_flags='-sS'
  fi
  if ! curl $curl_flags -fL --proto '=https' --tlsv1.2 "$url" -o "$destination"; then
    fail "Download failed: $url" 'Check that the GitHub Release contains this platform binary and SHA256SUMS.'
  fi
}

download "Downloading $ASSET..." "$BASE/$ASSET" "$TMP/$ASSET" '3/5'
BYTES=$(wc -c < "$TMP/$ASSET" | tr -d ' ')
ok "Downloaded $ASSET ($(format_bytes "$BYTES"))"

download 'Downloading SHA256SUMS...' "$BASE/SHA256SUMS" "$TMP/SHA256SUMS" '4/5'
ok 'Checksums downloaded'

step '5/5' 'Verifying SHA-256 checksum and installing...'
(
  cd "$TMP"
  grep "  $ASSET\$" SHA256SUMS > CHECKSUM || {
    printf 'Asset %s missing from SHA256SUMS\n' "$ASSET" >&2
    exit 1
  }
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -c CHECKSUM >/dev/null
  else
    shasum -a 256 -c CHECKSUM >/dev/null
  fi
) || fail "SHA-256 checksum verification failed for $ASSET."
ok 'Checksum verified (SHA-256)'

# curl creates the downloaded file without its executable bit.
chmod 755 "$TMP/$ASSET"
if ! INSTALLED_VER=$("$TMP/$ASSET" --version); then
  fail 'The downloaded binary could not be started.' \
    'Check that the CPU supports the binary and that execution is permitted.'
fi
mkdir -p "$DEST"
install -m 755 "$TMP/$ASSET" "$DEST/alfred-alias"
ok "Installed $INSTALLED_VER to $DEST/alfred-alias"

printf '\n'
case ":$PATH:" in
  *":$DEST:"*)
    info "Next step: run 'alfred-alias setup' to connect your shell."
    ;;
  *)
    printf '%s[ACTION REQUIRED]%s %s is not on your PATH yet.\n' "$C_ACCENT" "$C_RESET" "$DEST"
    SHELL_NAME=$(basename "${SHELL:-}")
    case "$SHELL_NAME" in
      zsh)
        printf '  Run: echo '\''export PATH="$PATH:%s"'\'' >> ~/.zshrc && source ~/.zshrc\n' "$DEST"
        ;;
      bash)
        if [ "$OS" = 'Darwin' ]; then
          printf '  Run: echo '\''export PATH="$PATH:%s"'\'' >> ~/.bash_profile && source ~/.bash_profile\n' "$DEST"
        else
          printf '  Run: echo '\''export PATH="$PATH:%s"'\'' >> ~/.bashrc && source ~/.bashrc\n' "$DEST"
        fi
        ;;
      fish)
        printf '  Run: fish_add_path %s\n' "$DEST"
        ;;
      *)
        printf '  Add to your shell profile: export PATH="$PATH:%s"\n' "$DEST"
        ;;
    esac
    info "Then run: alfred-alias setup"
    ;;
esac
