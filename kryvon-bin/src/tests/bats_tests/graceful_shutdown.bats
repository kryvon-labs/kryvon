#!/usr/bin/env bats
bats_load_library 'bats-assert'
bats_load_library 'bats-support'

_kryvon_graceful_shutdown() {
  kryvon run --indexer -C ${KRYVON_DIRNAME} &> ${TMP_DIR}/kryvon_run.log &
  PID=$!
  sleep 10
  kill ${PID}

  while kill -0 ${PID} &>/dev/null; do
      sleep 1
  done

  tail -n 500 ${TMP_DIR}/kryvon_run.log
}

function kryvon_graceful_shutdown { #@test
  run _kryvon_graceful_shutdown

  [ "$status" -eq 0 ]

  # Keep only the core shutdown invariants to avoid flaky timing-dependent logs.
  assert_output --regexp "INFO kryvon_bin::subcommand::run  Trapped exit signal, exiting..."
  assert_output --regexp "INFO kryvon_bin  Waiting for all tokio tasks to exit..."
  assert_output --regexp "INFO kryvon_bin  All tokio tasks and threads have exited. KRYVON shutdown"
}

teardown_file() {
  rm -f ${TMP_DIR}/kryvon_run.log
}
