#!/usr/bin/env bash
set -euo pipefail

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

# linux-next
REFS_LINUX_NEXT="refs/heads/trees/linux-next/master"

if ! git show-ref --verify --quiet "${REFS_LINUX_NEXT}"; then
    git remote add --no-tags linux-next https://git.kernel.org/pub/scm/linux/kernel/git/next/linux-next.git
    git config remote.linux-next.fetch '+refs/heads/master:${REFS_LINUX_NEXT}'
    git config --add remote.linux-next.fetch '+refs/tags/next-*:refs/tags/next-*'
    git fetch linux-next
fi
