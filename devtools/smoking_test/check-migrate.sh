#!/usr/bin/env bash

set -euo pipefail
set +e
${KRYVON_DIR}/kryvon migrate --check
EXIT_CODE="${PIPESTATUS[0]}"
# check_code = `printf '%d\n' $?`
echo "check_code is "${EXIT_CODE}
if [ ${EXIT_CODE} == 0 ]; then
  ${KRYVON_DIR}/kryvon migrate --force
  EXIT_CODE="${PIPESTATUS[0]}"
  echo "migrate exit code is "${EXIT_CODE}
  if [ ${EXIT_CODE} != 0 ]; then
    echo "migrate failed,please try again"
    exit ${EXIT_CODE}
  else
    echo "DB migrate done"
  fi
fi
