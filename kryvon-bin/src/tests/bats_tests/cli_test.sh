#!/usr/bin/env bash
set -euxo pipefail

TEST_EXIT_CODE=0
CURRENT_BATS_CASE=bootstrap

function on_error {
  local line_no=$1
  local command=$2
  local exit_code=$3
  TEST_EXIT_CODE=$exit_code
  echo "cli_test.sh failed at line ${line_no}, exit code ${exit_code}, case ${CURRENT_BATS_CASE}: ${command}"
}
trap 'on_error $LINENO "$BASH_COMMAND" $?' ERR

KRYVON_BATS_TESTBED=/tmp/kryvon_bats_testbed
mkdir -p ${KRYVON_BATS_TESTBED}

function cleanup {
  if [ "${TEST_EXIT_CODE:-0}" -ne 0 ]; then
    echo "cli-test failed while running bats file: ${CURRENT_BATS_CASE}"
    if [ -n "${TMP_DIR:-}" ] && [ -d "${TMP_DIR}" ]; then
      echo "Dumping *.log from ${TMP_DIR}"
      find "${TMP_DIR}" -maxdepth 1 -type f -name "*.log" -print -exec tail -n 200 {} \;
    fi
  fi
  echo "Removing ${KRYVON_BATS_TESTBED}"
  rm -rf ${KRYVON_BATS_TESTBED}
}

git_clone_repo_with_retry() {
    local branch=$1
    local repo_address=$2
    local dir_name=$3
    local retry_count=5
    local retry_delay=5
    local cloned=0

    for i in $(seq 1 $retry_count); do
        rm -rf "$dir_name"
        if git clone --depth 1 --branch "$branch" "$repo_address" "$dir_name"; then
            cloned=1
            break
        fi
        echo "Attempt $i failed. Retrying in $retry_delay seconds..."
        sleep $retry_delay
    done

    if [ "$cloned" -ne 1 ]; then
        echo "Failed to clone repository after $retry_count attempts."
        exit 1
    fi
}

trap cleanup EXIT

cp target/prod/kryvon ${KRYVON_BATS_TESTBED}
cp kryvon-bin/src/tests/bats_tests/*.bats ${KRYVON_BATS_TESTBED}
cp -r kryvon-bin/src/tests/bats_tests/later_bats_job ${KRYVON_BATS_TESTBED}
cp kryvon-bin/src/tests/bats_tests/*.sh ${KRYVON_BATS_TESTBED}
cp resource/specs/mainnet.toml ${KRYVON_BATS_TESTBED}

if [ ! -d "/tmp/kryvon_bats_assets/" ]; then
    git_clone_repo_with_retry "main" "https://github.com/nervosnetwork/ckb-assets" "/tmp/kryvon_bats_assets"
fi
cp /tmp/kryvon_bats_assets/cli_bats_env/kryvon_mainnet_4000.json ${KRYVON_BATS_TESTBED}

KRYVON_BATS_CORE_DIR=/tmp/kryvon_bats_core
if [ ! -d "${KRYVON_BATS_CORE_DIR}/bats" ]; then
    git_clone_repo_with_retry "v1.9.0" "https://github.com/bats-core/bats-core.git" "${KRYVON_BATS_CORE_DIR}/bats"
    ${KRYVON_BATS_CORE_DIR}/bats/install.sh /tmp/kryvon_bats_bin/tmp_install
fi

if [ ! -d "${KRYVON_BATS_CORE_DIR}/bats-support" ]; then
    git_clone_repo_with_retry "v0.3.0" "https://github.com/bats-core/bats-support.git" "${KRYVON_BATS_CORE_DIR}/bats-support"
fi
bash ${KRYVON_BATS_CORE_DIR}/bats-support/load.bash

if [ ! -d "${KRYVON_BATS_CORE_DIR}/bats-assert" ]; then
    git_clone_repo_with_retry "v2.1.0" "https://github.com/bats-core/bats-assert.git" "${KRYVON_BATS_CORE_DIR}/bats-assert"
fi

bash ${KRYVON_BATS_CORE_DIR}/bats-assert/load.bash

cd ${KRYVON_BATS_TESTBED}

./kryvon -C . init --force && sed -i 's/filter = "info"/filter = "debug"/g' kryvon.toml && ./kryvon -C . import kryvon_mainnet_4000.json

export PATH=${KRYVON_BATS_TESTBED}:/tmp/kryvon_bats_bin/tmp_install/bin:${PATH}
export BATS_LIB_PATH=${KRYVON_BATS_CORE_DIR}
export KRYVON_DIRNAME=${KRYVON_BATS_TESTBED}
export TMP_DIR=${KRYVON_BATS_TESTBED}/tmp_dir
mkdir ${TMP_DIR}

for bats_cases in *.bats; do
  CURRENT_BATS_CASE="${bats_cases}"
  echo "Running bats file: ${bats_cases}"
  if ! bats --verbose-run --print-output-on-failure --show-output-of-passing-tests "$bats_cases"; then
    echo "Bats file failed (first attempt): ${bats_cases}"
    echo "Retrying once: ${bats_cases}"
    bats --verbose-run --print-output-on-failure --show-output-of-passing-tests "$bats_cases"
  fi
done

CURRENT_BATS_CASE="./later_bats_job/change_epoch.bats"
echo "Running bats file: ${CURRENT_BATS_CASE}"
if ! bats --verbose-run --print-output-on-failure --show-output-of-passing-tests "${CURRENT_BATS_CASE}"; then
  echo "Bats file failed (first attempt): ./later_bats_job/change_epoch.bats"
  echo "Retrying once: ./later_bats_job/change_epoch.bats"
  bats --verbose-run --print-output-on-failure --show-output-of-passing-tests "${CURRENT_BATS_CASE}"
fi
