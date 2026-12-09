#!/bin/sh
# RofLoxBox's version: 0.<n>.0, n counting the commits that change the app.
# Commits that only change documentation or repository settings (the paths
# in scripts/not-the-app.txt) keep the version. With uncommitted changes to
# the app it is the version they will become, marked: 0.<n + 1>.0-dev.
#   --commit   the commit's own version, whatever is uncommitted
# Outside a git checkout: the version in crates/app/Cargo.toml.
cd "$(dirname "$0")/.."
COMMIT_ONLY=""
[ "${1:-}" = "--commit" ] && COMMIT_ONLY=1
# The commits made before docs-only ones kept the version, all counted.
EARLIER_DOCS_ONLY=3
set -f # the paths are patterns for git, not the shell
set -- .
for path in $(grep -v '^#' scripts/not-the-app.txt); do
    set -- "$@" ":(exclude)$path"
done
if count=$(git rev-list --count HEAD -- "$@" 2>/dev/null); then
    count=$((count + EARLIER_DOCS_ONLY))
    if [ -z "$COMMIT_ONLY" ] &&
        [ -n "$(git status --porcelain --untracked-files=no -- "$@" 2>/dev/null)" ]; then
        echo "0.$((count + 1)).0-dev"
    else
        echo "0.$count.0"
    fi
else
    sed -n 's/^version = "\(.*\)"/\1/p' crates/app/Cargo.toml | head -1
fi
