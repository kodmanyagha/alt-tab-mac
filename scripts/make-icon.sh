#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Builds the app icon from packaging/icon/AppIcon.svg:
#   packaging/icon/AppIcon.icns   (copied into the .app by scripts/bundle.sh)
#   packaging/icon/AppIcon.png    (512 px, used by the README)
#
# Usage: scripts/make-icon.sh
set -euo pipefail

cd "$(dirname "$0")/.."

SOURCE="packaging/icon/AppIcon.svg"
OUT_DIR="packaging/icon"
WORK="$(mktemp -d)"
ICONSET="${WORK}/AppIcon.iconset"
trap 'rm -rf "${WORK}"' EXIT

render() {
    swift scripts/render-svg.swift "${SOURCE}" "$2" "$1"
}

make_iconset() {
    mkdir -p "${ICONSET}"
    for size in 16 32 128 256 512; do
        render "${size}" "${ICONSET}/icon_${size}x${size}.png"
        render "$((size * 2))" "${ICONSET}/icon_${size}x${size}@2x.png"
    done
}

make_iconset
iconutil -c icns "${ICONSET}" -o "${OUT_DIR}/AppIcon.icns"
render 512 "${OUT_DIR}/AppIcon.png"
echo "==> ready: ${OUT_DIR}/AppIcon.icns, ${OUT_DIR}/AppIcon.png"
