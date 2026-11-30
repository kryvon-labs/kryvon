#!/bin/sh

if [ "${1:-}" = "run" ] && ! [ -f kryvon.toml ]; then
  /bin/kryvon init --chain "$KRYVON_CHAIN"
fi

exec /bin/kryvon "$@"
