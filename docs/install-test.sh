#!/bin/sh
# Exercise every layout in isolated Git repositories using the actual pinned image.
set -eu
cd "$(dirname "$0")/.."
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
image=$(awk '/^  image:/{print $2}' .chainguard/ci.yaml)
for layout in clean sibling directory; do
  repo="$root/$layout"
  mkdir -p "$repo/.chainguard"
  case $layout in
    clean) dest=ci.yaml ;;
    sibling)
      dest=left-on-read.yaml
      printf 'version: 1\nenvironment:\n  packages: [git]\nchecks:\n  existing:\n    cmd: git status\n' >"$repo/.chainguard/ci.yaml"
      ;;
    directory)
      dest=ci/left-on-read.yaml
      mkdir -p "$repo/.chainguard/ci/env"
      printf 'version: 1\nenvironment:\n  packages: [git]\n' >"$repo/.chainguard/ci/env/default.yaml"
      printf 'version: 1\nchecks:\n  existing:\n    cmd: git status\n' >"$repo/.chainguard/ci/existing.yaml"
      ;;
  esac
  cp .chainguard/ci.yaml "$repo/.chainguard/$dest"
  git -C "$repo" init -q
  for key in savedCart saved_cart; do
    printf 'localStorage.getItem("%s")\n' "$key" >"$repo/shop.ts"
    git -C "$repo" add .
    git -C "$repo" -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm "$key"
  done
  chainctl checks validate "$repo"
  # Give the VM user read access to this disposable repository.
  chmod -R a+rX "$repo"
  status=0
  docker run --rm --network none -v "$repo:/work:ro" -w /work -e CHAINGUARD_BASE_REVISION=HEAD^ "$image" > "$root/output" || status=$?
  test "$status" = 1
  grep -q 'savedCart' "$root/output"
  echo "$layout caught the rename"
done
