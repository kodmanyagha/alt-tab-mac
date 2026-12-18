#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Puts the filled-in cask into the Homebrew tap repository and pushes it.
# Authenticates with a deploy key that has write access to the tap only.
#
# Usage:  TAP_DEPLOY_KEY="<private key>" scripts/push-tap-cask.sh [cask]
#   cask defaults to dist/alt-tab-mac.rb (from scripts/update-cask.sh)
# Env:    TAP_REPO (default kodmanyagha/homebrew-tap)
# Without TAP_DEPLOY_KEY nothing is pushed (forks, local runs).
set -euo pipefail

cd "$(dirname "$0")/.."

CASK="${1:-dist/alt-tab-mac.rb}"
TAP_REPO="${TAP_REPO:-kodmanyagha/homebrew-tap}"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"

[[ -f "${CASK}" ]] || { echo "${CASK} not found, run scripts/update-cask.sh first" >&2; exit 1; }
if [[ -z "${TAP_DEPLOY_KEY:-}" ]]; then
    echo "TAP_DEPLOY_KEY is not set, the tap is not updated" >&2
    exit 0
fi

WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT
KEY="${WORK}/deploy_key"
(umask 077 && printf '%s\n' "${TAP_DEPLOY_KEY}" > "${KEY}")
export GIT_SSH_COMMAND="ssh -i ${KEY} -o IdentitiesOnly=yes -o StrictHostKeyChecking=accept-new"

git clone --quiet --depth 1 "git@github.com:${TAP_REPO}.git" "${WORK}/tap"
mkdir -p "${WORK}/tap/Casks"
cp "${CASK}" "${WORK}/tap/Casks/alt-tab-mac.rb"

cd "${WORK}/tap"
if [[ -z "$(git status --porcelain)" ]]; then
    echo "==> ${TAP_REPO} already has alt-tab-mac ${VERSION}"
    exit 0
fi
git add Casks/alt-tab-mac.rb
git -c user.name="Emir Buğra Köksalan" -c user.email="kodmanyagha@gmail.com" \
    commit --quiet -m "alt-tab-mac ${VERSION}"
git push --quiet origin HEAD
echo "==> ${TAP_REPO}: alt-tab-mac ${VERSION}"
