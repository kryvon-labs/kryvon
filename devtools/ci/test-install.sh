#!/usr/bin/env bash
set -euo pipefail

repo=$(cd "$(dirname "$0")/../.." && pwd)
target=$1
source_dir=$repo/releases
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
export HOME="$scratch/home" SHELL=/bin/bash
unset KRYVON_HOME
export TEST_ASSETS="$scratch/assets"
export TEST_ASSET="kryvon-$target.tar.gz"
export TEST_DOWNLOAD_PREFIX=https://github.com/kryvon-labs/kryvon/releases/latest/download
mkdir -p "$scratch/mock-bin" "$scratch/work" "$TEST_ASSETS"
cp "$source_dir/$TEST_ASSET" "$source_dir/$TEST_ASSET.sha256" "$TEST_ASSETS/"
cat > "$scratch/mock-bin/curl" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
while [[ $1 != https://* ]]; do shift; done
case $1 in
  "$TEST_DOWNLOAD_PREFIX/$TEST_ASSET"|"$TEST_DOWNLOAD_PREFIX/$TEST_ASSET.sha256")
    cp -- "$TEST_ASSETS/${1##*/}" "$3"
    ;;
  *) printf 'Unexpected URL: %s\n' "$1" >&2; exit 1 ;;
esac
MOCK
chmod +x "$scratch/mock-bin/curl"
export PATH="$scratch/mock-bin:$PATH"
cd "$scratch/work"
bash "$repo/install.sh"
installed="$HOME/.cargo/bin/kryvon"
printf '#!/usr/bin/env bash\nprintf "outdated node\\n"\n' > "$scratch/mock-bin/kryvon"
chmod +x "$scratch/mock-bin/kryvon"
bash --noprofile --norc -c '. "$HOME/.bashrc"; [[ $(command -v kryvon) == "$HOME/.cargo/bin/kryvon" ]]; kryvon init --chain mainnet'
test -s "$HOME/.kryvon/kryvon.toml"
config=$(cat "$HOME/.kryvon/kryvon.toml")

printf 'outdated node\n' > "$installed"
export TEST_DOWNLOAD_PREFIX=https://github.com/kryvon-labs/kryvon/releases/download/v0.210.0
bash "$repo/install.sh" v0.210.0
test "$(grep -c '^case ' "$HOME/.bashrc")" -eq 1
test "$(grep -c '^case ' "$HOME/.profile")" -eq 1
test "$(cat "$HOME/.kryvon/kryvon.toml")" = "$config"
version=$("$installed" --version)
printf '%064d\n' 0 > "$TEST_ASSETS/$TEST_ASSET.sha256"
if bash "$repo/install.sh" v0.210.0; then
  printf 'Installer accepted a mismatched checksum\n' >&2
  exit 1
fi
test "$("$installed" --version)" = "$version"
