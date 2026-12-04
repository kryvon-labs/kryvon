#!/usr/bin/env bash
set -euo pipefail

binary=$1
target=$2
case $target in
  x86_64-apple-darwin|aarch64-apple-darwin|x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu) ;;
  *) printf 'Unsupported target: %s\n' "$target" >&2; exit 1 ;;
esac

stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
install -m 755 "$binary" "$stage/kryvon"
install -m 644 COPYING "$stage/COPYING"
"$stage/kryvon" --version
mkdir -p releases
asset="releases/kryvon-$target.tar.gz"
tar -czf "$asset" -C "$stage" kryvon COPYING
if command -v sha256sum >/dev/null; then
  digest=$(sha256sum < "$asset")
else
  digest=$(shasum -a 256 < "$asset")
fi
printf '%s\n' "${digest%% *}" > "$asset.sha256"
