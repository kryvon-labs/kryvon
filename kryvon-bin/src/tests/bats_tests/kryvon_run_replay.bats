#!/usr/bin/env bats
bats_load_library 'bats-assert'
bats_load_library 'bats-support'

_kryvon_run() {
  kryvon run -C ${KRYVON_DIRNAME} &> ${TMP_DIR}/kryvon_run.log &
  PID=$!
  sleep 5
  kill ${PID}

  while kill -0 ${PID} &>/dev/null; do
      echo "waiting for kryvon to exit"
      sleep 1
  done
  tail -n 50 ${TMP_DIR}/kryvon_run.log
}

_kryvon_replay() {
  # from 1 to 2500 enough to trigger profile action
  KRYVON_LOG=err kryvon replay -C ${KRYVON_DIRNAME} --tmp-target ${TMP_DIR} --profile 1 2500
}

function kryvon_run { #@test
  run _kryvon_run
  [ "$status" -eq 0 ]
  # assert_output --regexp "kryvon_chain::chain.*block number:.*, hash:.*, size:.*, cycles:.*"
  assert_output --regexp "INFO kryvon_bin  All tokio tasks and threads have exited. KRYVON shutdown"
}

function kryvon_replay { #@test
  run _kryvon_replay
  [ "$status" -eq 0 ]
  assert_output --regexp "End profiling, duration:.*, txs:.*, tps:.*"
}

teardown_file() {
  rm -f ${TMP_DIR}/kryvon_run.log ${TMP_DIR}/kryvon_run.pid
}
