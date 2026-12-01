@ECHO off
CLS
PUSHD %~dp0
kryvon -C . init --chain mainnet --force
PAUSE
