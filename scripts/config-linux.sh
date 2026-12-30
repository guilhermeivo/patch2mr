#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

DIST_DIR="dist"

if ! [ -d "${DIST_DIR}/upstream.git" ]; then
    git clone --bare \
        https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git \
        "${DIST_DIR}/upstream.git"

    # `clone --bare` does not configure the `origin` refspec.
    git config -C "${DIST_DIR}/upstream.git" \
        remote.origin.fetch '+refs/heads/master:refs/heads/master'
    git config -C "${DIST_DIR}/upstream.git" \
        remote.origin.tagopt '--tags'
fi

cd "${DIST_DIR}/upstream.git"

add_tree() {
    git remote add --no-tags "$1" "$2"
    git config "remote.$1.fetch" "+refs/heads/$3:refs/heads/trees/$1/$3"
}

# linux-next
if ! git show-ref --verify --quiet "refs/heads/trees/linux-next/master"; then
    add_tree linux-next https://git.kernel.org/pub/scm/linux/kernel/git/next/linux-next.git master

    git config --add remote.linux-next.fetch '+refs/tags/next-*:refs/tags/next-*'
    git fetch linux-next
fi
