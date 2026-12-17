#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Renders the README images from made-up windows (no real windows are captured):
#   docs/images/<scene>.gif   the panel with the selection moving, one GIF per style
#   docs/images/permissions.png   the Permissions tab of the settings window
# Texts are in English. Needs a logged-in macOS session (the panel is drawn offscreen).
#
# Usage: scripts/make-demo-gifs.sh
set -euo pipefail

cd "$(dirname "$0")/.."

OUT="docs/images"
SECONDS_PER_FRAME="0.7"
BINARY="target/release/alt-tab-mac"
WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT

render_frames() {
    cargo build --release --quiet
    ALT_TAB_LANG=en "${BINARY}" --render-demo "${WORK}/demo" > /dev/null
    mkdir -p "${WORK}/settings"
    ALT_TAB_LANG=en "${BINARY}" --render-settings "${WORK}/settings" > /dev/null
}

make_gifs() {
    for scene_dir in "${WORK}"/demo/*/; do
        local scene
        scene="$(basename "${scene_dir}")"
        swift scripts/frames-to-gif.swift "${OUT}/${scene}.gif" "${SECONDS_PER_FRAME}" "${scene_dir}"frame-*.png
        echo "==> ${OUT}/${scene}.gif"
    done
}

mkdir -p "${OUT}"
render_frames
make_gifs
cp "${WORK}"/settings/*-TabPermissions.png "${OUT}/permissions.png"
echo "==> ${OUT}/permissions.png"
