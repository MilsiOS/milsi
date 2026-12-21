#!/usr/bin/env bash
# Milsi installer for Linux
# Usage: curl -fsSL https://install.milsi-lang.com | sh

set -euo pipefail

VERSION="${MILSI_VERSION:-latest}"
ARCH="${MILSI_ARCH:-$(uname -m)}"
OS="linux"

case "${ARCH}" in
  x86_64) TRIPLET="x86_64-unknown-linux-gnu" ;;
  aarch64|arm64) TRIPLET="aarch64-unknown-linux-gnu" ;;
  *) echo "Unsupported architecture: ${ARCH}" >&2; exit 1 ;;
esac

INSTALL_DIR="${MILSI_INSTALL_DIR:-/usr/local/bin}"

if [ "${VERSION}" = "latest" ]; then
  DOWNLOAD_URL="https://github.com/milsi-lang/milsi/releases/latest/download/milsi-${TRIPLET}"
else
  DOWNLOAD_URL="https://github.com/milsi-lang/milsi/releases/download/v${VERSION}/milsi-${TRIPLET}"
fi

echo "Downloading Milsi from ${DOWNLOAD_URL}..."
curl -fsSL "${DOWNLOAD_URL}" -o /tmp/milsi

chmod +x /tmp/milsi

if [ ! -w "${INSTALL_DIR}" ]; then
  echo "Installing to ${INSTALL_DIR} (may require sudo)..."
  sudo mv /tmp/milsi "${INSTALL_DIR}/milsi"
else
  mv /tmp/milsi "${INSTALL_DIR}/milsi"
fi

echo "Milsi installed to ${INSTALL_DIR}/milsi"
echo "Run: milsi --version"
