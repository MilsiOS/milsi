#!/usr/bin/env bash
# Milsi installer for Unix.
# Usage: curl -fsSL https://raw.githubusercontent.com/MilsiOS/milsi/main/install.sh | sh

set -euo pipefail

REPOSITORY="MilsiOS/milsi"
EDITION="2026"
BASE_URL="${MILSI_BASE_URL:-https://github.com/$REPOSITORY/releases}"
BASE_URL="${BASE_URL%/}"

MILSI_HOME="${MILSI_HOME:-$HOME/.milsi}"
INSTALL_DIR="$MILSI_HOME/bin"
VERSION="${MILSI_VERSION:-latest}"

if [ "${MILSI_NO_MODIFY_PATH:-0}" = "1" ]; then
  MODIFY_PATH="no"
else
  MODIFY_PATH="yes"
fi

TTY="/dev/tty"

if [ -t 1 ]; then
  GREEN="$(printf '\033[0;32m')"
  YELLOW="$(printf '\033[0;33m')"
  RED="$(printf '\033[0;31m')"
  RESET="$(printf '\033[0m')"
else
  GREEN=""
  YELLOW=""
  RED=""
  RESET=""
fi

say() {
  printf '%s\n' "$1"
}

info() {
  say "info: $1"
}

fail() {
  printf 'error: %s\n' "$1" >&2
  exit 1
}

if (: < /dev/tty) 2>/dev/null; then
  CAN_PROMPT="yes"
else
  CAN_PROMPT="no"
fi

can_ask() {
  [ "$CAN_PROMPT" = "yes" ]
}

ask() {
  question="$1"
  default="$2"
  if ! can_ask; then
    REPLY="$default"
    return
  fi
  printf '%s [%s]: ' "$question" "$default"
  IFS= read -r REPLY < "$TTY" || REPLY=""
  if [ -z "$REPLY" ]; then
    REPLY="$default"
  fi
}

confirm() {
  question="$1"
  default="$2"
  if [ "$default" = "yes" ]; then
    hint="Y/n"
  else
    hint="y/N"
  fi
  ask "$question" "$hint"
  if [ "$REPLY" = "$hint" ]; then
    REPLY="$default"
    return
  fi
  case "$REPLY" in
    y|Y|yes|YES|true) REPLY="yes" ;;
    *) REPLY="no" ;;
  esac
}

detect_triplet() {
  if [ -n "${MILSI_TARGET:-}" ]; then
    TRIPLET="$MILSI_TARGET"
    return
  fi

  os="$(uname -s)"
  arch="$(uname -m)"

  if [ "$os" != "Linux" ]; then
    fail "No build is available for $os yet. Supported systems: Linux (x86_64, arm64) and Windows."
  fi

  case "$arch" in
    x86_64|amd64) TRIPLET="x86_64-unknown-linux-gnu" ;;
    aarch64|arm64) TRIPLET="aarch64-unknown-linux-gnu" ;;
    *) fail "Unsupported architecture: $arch" ;;
  esac
}

download_url() {
  if [ "$VERSION" = "latest" ]; then
    printf '%s/latest/download/milsi-%s' "$BASE_URL" "$TRIPLET"
    return
  fi

  case "$VERSION" in
    v*) tag="$VERSION" ;;
    *) tag="v$VERSION" ;;
  esac
  printf '%s/download/%s/milsi-%s' "$BASE_URL" "$tag" "$TRIPLET"
}

show_welcome() {
  say ""
  printf '%sWelcome to Milsi!%s\n' "$GREEN" "$RESET"
  say ""
  say "This will download and install the Milsi programming language"
  say "and its command-line tool."
  say ""
  say "Milsi files will be installed in the Milsi home folder, located at:"
  say ""
  say "  $MILSI_HOME"
  say ""
  say "This can be changed with the MILSI_HOME environment variable."
  say ""
  say "The milsi command will be added to the Milsi bin folder, located at:"
  say ""
  say "  $INSTALL_DIR"
  say ""
  if [ "$MODIFY_PATH" = "yes" ]; then
    say "This folder will then be added to your PATH variable by appending"
    say "one line to your shell profile:"
    say ""
    say "  $PROFILE_FILE"
  else
    say "Your PATH variable will not be changed."
  fi
  say ""
  say "You can uninstall at any time by removing the Milsi home folder."
  say ""
  say "Current installation options:"
  say ""
  say "      default host triplet: $TRIPLET"
  say "          default version: $VERSION"
  say "                  edition: $EDITION"
  say "      modify PATH variable: $MODIFY_PATH"
  say ""
}

read_choice() {
  if ! can_ask; then
    CHOICE="1"
    return
  fi
  say "1) Proceed with standard installation (default - just press enter)"
  say "2) Customize installation"
  say "3) Cancel installation"
  printf '> '
  IFS= read -r CHOICE < "$TTY" || CHOICE=""
  if [ -z "$CHOICE" ]; then
    CHOICE="1"
  fi
}

customize() {
  ask "Milsi home folder" "$MILSI_HOME"
  MILSI_HOME="$REPLY"
  INSTALL_DIR="$MILSI_HOME/bin"
  ask "Version (latest or an exact version)" "$VERSION"
  VERSION="$REPLY"
  confirm "Add $INSTALL_DIR to your PATH?" "$MODIFY_PATH"
  MODIFY_PATH="$REPLY"
  PROFILE_FILE="$(profile_file)"
}

profile_file() {
  if [ -n "${MILSI_PROFILE:-}" ]; then
    printf '%s' "$MILSI_PROFILE"
    return
  fi
  case "${SHELL:-}" in
    */zsh) printf '%s' "$HOME/.zshrc" ;;
    */bash) printf '%s' "$HOME/.bashrc" ;;
    *) printf '%s' "$HOME/.profile" ;;
  esac
}

fetch() {
  url="$1"
  target="$2"
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$url" -o "$target"
  elif command -v wget >/dev/null 2>&1; then
    wget -q "$url" -O "$target"
  else
    fail "curl or wget is required."
  fi
}

install_milsi() {
  url="$(download_url)"
  temp="$(mktemp "${TMPDIR:-/tmp}/milsi-setup-XXXXXX")"

  say ""
  info "syncing channel updates for 'milsi-$VERSION-$TRIPLET'"
  info "downloading $url"

  if ! fetch "$url" "$temp"; then
    rm -f "$temp"
    fail "Download failed. Check your network connection and the version '$VERSION'."
  fi

  chmod +x "$temp"
  mkdir -p "$INSTALL_DIR"
  info "installing milsi to $INSTALL_DIR"
  mv -f "$temp" "$INSTALL_DIR/milsi"
}

update_path() {
  if [ "$MODIFY_PATH" != "yes" ]; then
    return
  fi

  info "updating PATH variable in $PROFILE_FILE"

  if [ -f "$PROFILE_FILE" ] && grep -qF "$INSTALL_DIR" "$PROFILE_FILE" 2>/dev/null; then
    return
  fi

  {
    say ""
    say "# Milsi"
    say "export PATH=\"$INSTALL_DIR:\$PATH\""
  } >> "$PROFILE_FILE"
}

show_done() {
  reported="$("$INSTALL_DIR/milsi" --version 2>/dev/null || true)"
  if [ -z "$reported" ]; then
    reported="milsi (version not reported)"
  fi

  say ""
  printf '%s  milsi installed%s\n' "$GREEN" "$RESET"
  say ""
  say "  toolchain: $TRIPLET"
  say "  version: $reported"
  say "  location: $INSTALL_DIR/milsi"
  say "  edition: $EDITION"
  say ""
  if [ "$MODIFY_PATH" = "yes" ]; then
    say "To get started you need Milsi's bin folder in your PATH."
    say "Run this command in the current shell, or open a new terminal:"
    say ""
    printf '  %sexport PATH="%s:$PATH"%s\n' "$YELLOW" "$INSTALL_DIR" "$RESET"
    say ""
  else
    say "To get started, add Milsi's bin folder to your PATH:"
    say ""
    printf '  %sexport PATH="%s:$PATH"%s\n' "$YELLOW" "$INSTALL_DIR" "$RESET"
    say ""
  fi
  say "Then run:"
  say ""
  say "  milsi --version"
  say "  milsi new hello"
  say "  cd hello"
  say "  milsi run"
  say ""
}

main() {
  detect_triplet
  PROFILE_FILE="$(profile_file)"

  if [ "${MILSI_YES:-0}" = "1" ]; then
    install_milsi
    update_path
    show_done
    return
  fi

  show_welcome
  read_choice

  case "$CHOICE" in
    3)
      say ""
      info "aborting installation"
      return
      ;;
    2)
      customize
      say ""
      say "Current installation options:"
      say ""
      say "      default host triplet: $TRIPLET"
      say "          default version: $VERSION"
      say "                  edition: $EDITION"
      say "      modify PATH variable: $MODIFY_PATH"
      say ""
      ask "1) Proceed with installation 2) Cancel installation" "1"
      if [ "$REPLY" = "2" ]; then
        say ""
        info "aborting installation"
        return
      fi
      ;;
  esac

  install_milsi
  update_path
  show_done
}

main "$@"
