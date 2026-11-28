#!/usr/bin/env bash
# Build mu downloads from an exact committed source tree.
set -euo pipefail

if [ "$#" -ne 4 ]; then
    printf 'Usage: bash %s MU_REPO COMMIT TARGET OUTPUT_DIR\n' "$0" >&2
    exit 2
fi
repo=$1
commit=$(git -C "$repo" rev-parse --verify "$2^{commit}")
target=$3
out=$4
case "$target" in
    x86_64-unknown-linux-musl|x86_64-apple-darwin|aarch64-apple-darwin) ;;
    *) printf 'Unsupported target: %s\n' "$target" >&2; exit 2 ;;
esac
short=${commit:0:7}
version=$(git -C "$repo" show "$commit:Cargo.toml" | awk -F '"' '/^version[[:space:]]*=/ {print $2; exit}')
case "$version" in
    ''|*[!0-9.]*) printf 'Invalid package version\n' >&2; exit 1 ;;
esac
mkdir -p "$out/$short"
out=$(cd "$out/$short" && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/mu-package.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
prefix="mu-$version-$short"
# The wiki link points outside the repository; it is not part of the source distribution.
git -C "$repo" archive --format=tar --prefix="$prefix/" "$commit" -- . ':(exclude)docs/wiki' > "$tmp/source.tar"
gzip -n "$tmp/source.tar"
tar -xzf "$tmp/source.tar.gz" -C "$tmp"
cargo build --locked --release --target "$target" --manifest-path "$tmp/$prefix/Cargo.toml"
target_dir=${CARGO_TARGET_DIR:-"$tmp/$prefix/target"}
tar -czf "$tmp/binary.tar.gz" -C "$target_dir/$target/release" mu
for pair in "source.tar.gz:mu-source-$short.tar.gz" "binary.tar.gz:mu-$short-$target.tar.gz"; do
    src=${pair%%:*}; dest=${pair#*:}
    if [ -e "$out/$dest" ]; then
        if [ "$src" = binary.tar.gz ]; then
            # Tar timestamps and ownership can differ for identical executables.
            [ "$(tar -tzf "$out/$dest")" = mu ] &&
                tar -xOzf "$out/$dest" mu > "$tmp/existing-mu" &&
                cmp -s "$tmp/existing-mu" "$target_dir/$target/release/mu" || {
                printf 'Refusing to replace %s\n' "$out/$dest" >&2; exit 1;
            }
        else
            cmp -s "$tmp/$src" "$out/$dest" || { printf 'Refusing to replace %s\n' "$out/$dest" >&2; exit 1; }
        fi
    else
        cp "$tmp/$src" "$out/$dest"
    fi
done
(
    cd "$out"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum mu-*.tar.gz > SHA256SUMS.tmp
    else
        shasum -a 256 mu-*.tar.gz > SHA256SUMS.tmp
    fi
    mv SHA256SUMS.tmp SHA256SUMS
)
printf 'Packaged commit %s for %s in %s\n' "$commit" "$target" "$out"
