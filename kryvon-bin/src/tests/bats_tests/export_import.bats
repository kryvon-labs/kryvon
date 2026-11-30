#!/usr/bin/env bats
bats_load_library 'bats-assert'
bats_load_library 'bats-support'

_export() {
  bash -c "kryvon export -C ${KRYVON_DIRNAME} -t ${TMP_DIR}"
}

function export { #@test
  run _export
  [ "$status" -eq 0 ]
  # output is dynamically print on console, skip the content match
}

_import() {
  bash -c "kryvon init -C ${TMP_DIR}/import"
  bash -c "kryvon import -C ${TMP_DIR}/import ${TMP_DIR}/kryvon*.jsonl"
}

function kryvon_import { #@test
  run _import
  [ "$status" -eq 0 ]
}

function export_range() { #@test
    bash -c "kryvon init -C ${TMP_DIR}/import_range"
    bash -c "kryvon export -C ${TMP_DIR}/import -t ${TMP_DIR}/import_range --from 1 --to 200"
    bash -c "kryvon export -C ${TMP_DIR}/import -t ${TMP_DIR}/import_range --from 200 --to 300"
    bash -c "kryvon export -C ${TMP_DIR}/import -t ${TMP_DIR}/import_range --from 300 --to 400"
    bash -c "kryvon export -C ${TMP_DIR}/import -t ${TMP_DIR}/import_range --from 400 --to 500"
    bash -c "kryvon import -C ${TMP_DIR}/import_range ${TMP_DIR}/import_range/kryvon-1-200.jsonl"
    bash -c "kryvon import -C ${TMP_DIR}/import_range ${TMP_DIR}/import_range/kryvon-200-300.jsonl"
    bash -c "kryvon import -C ${TMP_DIR}/import_range ${TMP_DIR}/import_range/kryvon-300-400.jsonl --skip-script-verify"
    bash -c "kryvon import -C ${TMP_DIR}/import_range ${TMP_DIR}/import_range/kryvon-400-500.jsonl --skip-all-verify"
}

function export_to_stdout() { #@test
    bash -c "kryvon init -C ${TMP_DIR}/export_to_stdout"
    bash -c "kryvon export -C ${TMP_DIR}/import --from 1 --to 200 -t - >${TMP_DIR}/export_to_stdout/kryvon.jsonl"
    wc -l ${TMP_DIR}/export_to_stdout/kryvon.jsonl
    stat ${TMP_DIR}/export_to_stdout/kryvon.jsonl
}

function import_from_stdin() { #@test
    bash -c "kryvon init -C ${TMP_DIR}/import_from_stdin"
    bash -c "cat ${TMP_DIR}/export_to_stdout/kryvon.jsonl | kryvon import -C ${TMP_DIR}/import_from_stdin - "
}


# test export to pipe and use gzip to compress
function export_to_pipe() { #@test
    bash -c "kryvon init -C ${TMP_DIR}/export_to_pipe"
    bash -c "kryvon export -C ${TMP_DIR}/import --from 1 --to 200 -t - | gzip >${TMP_DIR}/export_to_pipe/kryvon.jsonl.gz"
    wc -l ${TMP_DIR}/export_to_pipe/kryvon.jsonl.gz
    stat ${TMP_DIR}/export_to_pipe/kryvon.jsonl.gz
    # import from pipe and use gzip to decompress
    bash -c "kryvon init -C ${TMP_DIR}/import_from_pipe"
    bash -c "gzip -dc ${TMP_DIR}/export_to_pipe/kryvon.jsonl.gz | kryvon import -C ${TMP_DIR}/import_from_pipe -"
}

setup_file() {
  rm -f ${TMP_DIR}/kryvon*.jsonl
  rm -rvf ${TMP_DIR}/import
  rm -rvf ${TMP_DIR}/import_range
  rm -rvf ${TMP_DIR}/export_to_stdout
  rm -rvf ${TMP_DIR}/import_from_stdin
  rm -rvf ${TMP_DIR}/export_to_pipe
  rm -rvf ${TMP_DIR}/import_from_pipe
}

teardown_file() {
  rm -f ${TMP_DIR}/kryvon*.jsonl
  rm -rvf ${TMP_DIR}/import
  rm -rvf ${TMP_DIR}/import_range
  rm -rvf ${TMP_DIR}/export_to_stdout
  rm -rvf ${TMP_DIR}/import_from_stdin
  rm -rvf ${TMP_DIR}/export_to_pipe
  rm -rvf ${TMP_DIR}/import_from_pipe
}
