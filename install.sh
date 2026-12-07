#!/usr/bin/env bash
set -euo pipefail
umask 022

log() { printf 'kryvon installer: %s\n' "$*" >&2; }
die() { log "$*"; exit 1; }

case ${1:-} in
  -h|--help) printf 'Usage: bash install.sh [release-tag]\n'; exit 0 ;;
esac
[[ $# -le 1 ]] || die 'Usage: bash install.sh [release-tag]'
release_url=https://github.com/kryvon-labs/kryvon/releases
if [[ $# == 1 ]]; then
  [[ $1 =~ ^(v[0-9][A-Za-z0-9._-]*|main-[a-f0-9]{40})$ ]] || die 'Invalid release tag'
  download="$release_url/download/$1"
  log "Selected release $1"
else
  download="$release_url/latest/download"
  log 'Selected the latest release'
fi

os=$(uname -s)
arch=$(uname -m)
if [[ $os == Darwin ]] && [[ $(sysctl -n hw.optional.arm64 2>/dev/null || true) == 1 ]]; then
  arch=arm64
fi
case "$os/$arch" in
  Darwin/x86_64) target=x86_64-apple-darwin ;;
  Darwin/arm64) target=aarch64-apple-darwin ;;
  Linux/x86_64) target=x86_64-unknown-linux-gnu ;;
  Linux/aarch64|Linux/arm64) target=aarch64-unknown-linux-gnu ;;
  *) die "Unsupported platform: $os / $arch" ;;
esac
log "Detected $os / $arch (release target $target)"
if [[ $os == Linux ]]; then
  libc=$(getconf GNU_LIBC_VERSION 2>/dev/null || true)
  [[ $libc =~ ^glibc\ ([0-9]+)\.([0-9]+)$ ]] || die 'Linux requires glibc 2.34 or newer'
  (( BASH_REMATCH[1] > 2 || (BASH_REMATCH[1] == 2 && BASH_REMATCH[2] >= 34) )) ||
    die 'Linux requires glibc 2.34 or newer'
  log "Confirmed Linux compatibility with $libc"
fi
[[ ${HOME:-} == /* ]] || die 'HOME must be an absolute directory'
command -v curl >/dev/null || die 'Install curl to download the release'

bin_dir="$HOME/.cargo/bin"
install_path="$bin_dir/kryvon"
log "Preparing install directory $bin_dir"
mkdir -p "$bin_dir"
[[ ! -d $install_path ]] || die "$install_path is a directory"
if [[ -e $install_path || -L $install_path ]]; then
  log "Updating the existing installation at $install_path"
else
  log "Starting a fresh installation at $install_path"
fi
log 'Preparing temporary download storage'
scratch=$(mktemp -d)
staged=
cleanup() {
  log 'Cleaning up temporary installer files'
  if [[ -n $staged ]]; then
    rm -f -- "$staged"
  fi
  rm -rf -- "$scratch"
}
trap cleanup EXIT
asset="kryvon-$target.tar.gz"
log "Downloading the checksum for $asset"
curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 3 \
  "$download/$asset.sha256" -o "$scratch/sha256" || die 'Could not download the release checksum'
log "Downloading $asset"
curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 3 \
  "$download/$asset" -o "$scratch/$asset" || die 'Could not download the release archive'
log 'Verifying the downloaded archive with SHA-256'
expected=$(cat "$scratch/sha256")
[[ $expected =~ ^[a-f0-9]{64}$ ]] || die 'Invalid release checksum'
if command -v sha256sum >/dev/null; then
  actual=$(sha256sum < "$scratch/$asset")
else
  actual=$(shasum -a 256 < "$scratch/$asset")
fi
[[ ${actual%% *} == "$expected" ]] || die 'Release checksum mismatch'
log 'SHA-256 checksum verified'

log 'Extracting and preparing the executable'
staged=$(mktemp "$bin_dir/.kryvon.XXXXXXXX")
tar -xOzf "$scratch/$asset" kryvon > "$staged"
chmod 755 "$staged"
log 'Checking the downloaded executable version'
version=$("$staged" --version) || die 'Could not run the downloaded executable'
[[ $version == kryvon\ * ]] || die 'Unexpected executable version output'
log "Installing $version at $install_path"
mv -f -- "$staged" "$install_path"
staged=

node_dir=${KRYVON_HOME:-"$HOME/.kryvon"}
if [[ -f "$node_dir/kryvon.toml" ]]; then
  log "Found existing node configuration in $node_dir"
  if "$install_path" migrate --help | grep -Fq -- '--mainnet-config'; then
    "$install_path" -C "$node_dir" migrate --mainnet-config || die 'Could not update the existing node config'
  fi
fi

configure_path() {
  if grep -Fqx -- "$2" "$1" 2>/dev/null; then
    log "PATH already configured in $1"
  else
    log "Adding $bin_dir to PATH in $1"
    printf '\n%s\n' "$2" >> "$1"
  fi
}

path_line='case "$PATH" in "$HOME/.cargo/bin"|"$HOME/.cargo/bin:"*) ;; *) export PATH="$HOME/.cargo/bin${PATH:+:$PATH}" ;; esac'
shell=${SHELL:-sh}
log "Configuring PATH for ${shell##*/}"
case ${shell##*/} in
  bash)
    login="$HOME/.profile"
    for file in "$HOME/.bash_profile" "$HOME/.bash_login"; do
      if [[ -e $file ]]; then login=$file; break; fi
    done
    configure_path "$HOME/.bashrc" "$path_line"
    configure_path "$login" "$path_line"
    ;;
  zsh) configure_path "${ZDOTDIR:-$HOME}/.zshrc" "$path_line" ;;
  fish)
    fish_dir="${XDG_CONFIG_HOME:-$HOME/.config}/fish"
    mkdir -p "$fish_dir"
    configure_path "$fish_dir/config.fish" 'fish_add_path --move "$HOME/.cargo/bin"'
    ;;
  *) configure_path "$HOME/.profile" "$path_line" ;;
esac
printf 'Installed %s at %s\n' "$version" "$install_path"
if [[ -f "$node_dir/kryvon.toml" ]]; then
  printf 'Restart your node with the updated executable and existing node directory.\n'
else
  printf 'Open a new terminal, then run: kryvon init --chain mainnet\n'
fi
