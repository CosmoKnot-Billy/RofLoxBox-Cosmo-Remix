# Sourced by the Cosmo Remix builds, from the repository's root. Two versions:
# Cosmo Remix's own (packaging/cosmo-remix/VERSION, bumped by hand: 1.1 for
# fixes, 2.0 for a new feature) and the RofLoxBox it's built on (roflox's
# version at the last upstream/main merged in, counted like version.sh).
COSMO_REMIX_VERSION=$(cat packaging/cosmo-remix/VERSION)
RB_VERSION=""
if BASE=$(git merge-base HEAD upstream/main 2>/dev/null); then
    set -f
    set -- .
    for path in $(grep -v '^#' scripts/not-the-app.txt); do
        set -- "$@" ":(exclude)$path"
    done
    set +f
    RB_VERSION="0.$(($(git rev-list --count "$BASE" -- "$@") + 3)).0"
fi
export COSMO_REMIX_VERSION RB_VERSION
