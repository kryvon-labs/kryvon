#!/usr/bin/env bats
bats_load_library 'bats-assert'
bats_load_library 'bats-support'

_init() {
  bash -c "kryvon init -C ${KRYVON_DIRNAME} -f "
}
_init_mainnet() {
  bash -c "kryvon init -f -C ${KRYVON_DIRNAME} -c mainnet"
}
_reset_all() {
  bash -c "kryvon reset-data -C ${KRYVON_DIRNAME} --all -f"
}
function init { #@test
  run _init
  [ "$status" -eq 0 ]
  assert_output --regexp "[iI]nitialized KRYVON directory.*Create.*Genesis Hash: 0x92b197aa1fba0f63633922c61c92375c9c074a93e85963554f5499fe1450d0e5"
}
function init_mainnet { #@test
  run _init_mainnet
  [ "$status" -eq 0 ]
  assert_output --regexp "Reinitialized KRYVON directory.*Create.*Genesis Hash: 0x92b197aa1fba0f63633922c61c92375c9c074a93e85963554f5499fe1450d0e5"
}

function reset_all { #@test
  run _reset_all
  [ "$status" -eq 0 ]
  assert_output --regexp "Deleting .*data"
}

setup_file() {
  # backup test bed files/dirs: kryvon.toml, kryvon-miner.toml, default.db-options, data
  mv ${KRYVON_DIRNAME}/kryvon.toml ${TMP_DIR}/.
  mv ${KRYVON_DIRNAME}/kryvon-miner.toml ${TMP_DIR}/.
  mv ${KRYVON_DIRNAME}/default.db-options ${TMP_DIR}/.
  mv ${KRYVON_DIRNAME}/data ${TMP_DIR}/.
}

teardown_file() {
  # recover test bed files/dirs: kryvon.toml, kryvon-miner.toml, default.db-options, data
  mv ${TMP_DIR}/kryvon.toml ${KRYVON_DIRNAME}/.
  mv ${TMP_DIR}/kryvon-miner.toml ${KRYVON_DIRNAME}/.
  mv ${TMP_DIR}/default.db-options ${KRYVON_DIRNAME}/.
  mv ${TMP_DIR}/data ${KRYVON_DIRNAME}/.
}
