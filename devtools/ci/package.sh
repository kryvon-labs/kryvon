#!/bin/bash
set -eu

GIT_TAG_NAME="${GIT_TAG_NAME:-"$(git describe)"}"
KRYVON_CLI_VERSION="${KRYVON_CLI_VERSION:-"$GIT_TAG_NAME"}"
if [ -z "${REL_PKG:-}" ]; then
  if [ "$(uname)" = Darwin ]; then
    REL_PKG=x86_64-apple-darwin.zip
  else
    REL_PKG=x86_64-unknown-linux-gnu.tar.gz
  fi
fi

PKG_NAME="kryvon_${GIT_TAG_NAME}_${REL_PKG%%.*}"
ARCHIVE_NAME="kryvon_${GIT_TAG_NAME}_${REL_PKG}"
echo "ARCHIVE_NAME=$ARCHIVE_NAME"

rm -rf releases
mkdir releases
mkdir "releases/$PKG_NAME"
cp "$1" "releases/$PKG_NAME"
cp README.md COPYING "releases/$PKG_NAME"
cp -R devtools/init "releases/$PKG_NAME"
cp -R docs "releases/$PKG_NAME"
cp rpc/README.md "releases/$PKG_NAME/docs/rpc.md"
mkdir "releases/$PKG_NAME/docs/reference"
for page in rpc/reference/*.md; do
  sed 's|^\[RPC reference\](../README.md)$|[RPC reference](../rpc.md)|' "$page" \
    > "releases/$PKG_NAME/docs/reference/${page##*/}"
done

if [ ! "${SKIP_KRYVON_CLI:-false}" == "true" ]; then
  KRYVON_CLI_REL_PKG="$(echo "$REL_PKG" | sed 's/-portable//')"
  curl -LO "https://github.com/nervosnetwork/ckb-cli/releases/download/${KRYVON_CLI_VERSION}/ckb-cli_${KRYVON_CLI_VERSION}_${KRYVON_CLI_REL_PKG}"
  if [ "${KRYVON_CLI_REL_PKG##*.}" = "zip" ]; then
    unzip "ckb-cli_${KRYVON_CLI_VERSION}_${KRYVON_CLI_REL_PKG}"
  else
    tar -xzf "ckb-cli_${KRYVON_CLI_VERSION}_${KRYVON_CLI_REL_PKG}"
  fi
  mv "ckb-cli_${KRYVON_CLI_VERSION}_${KRYVON_CLI_REL_PKG%%.*}/ckb-cli" "releases/$PKG_NAME/kryvon-cli"
fi

pushd releases
if [ "${REL_PKG#*.}" = "tar.gz" ]; then
  tar -czf $PKG_NAME.tar.gz $PKG_NAME
else
  zip -r $PKG_NAME.zip $PKG_NAME
fi
if [ -n "${KRYVON_RELEASE_GPG_SIGNER:-}" ]; then
  gpg -u "$KRYVON_RELEASE_GPG_SIGNER" -ab "$ARCHIVE_NAME"
fi
popd
