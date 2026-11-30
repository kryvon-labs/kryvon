# Quick Start

The following steps will assume that the shell can find the executable `kryvon`.

First create a directory to run KRYVON

```shell
mkdir kryvon-dev
cd kryvon-dev
```

All the following commands will run in the same directory.

Then init the directory with the default config files.

```shell
kryvon init
```

See how to [configure KRYVON](configure.md) if you like to tweak the options.

Windows users can double click `kryvon-init-mainnet.bat` to initialize a mainnet
node directory.

## Start Node

Start the node from the directory

```shell
kryvon run
```

Restarting in the same directory will reuse the data.

Windows users can double click `kryvon-run.bat` to start the node.

## Use RPC

Find RPC port in the log output, the following command assumes 8114 is used:

```shell
curl -d '{"id": 1, "jsonrpc": "2.0", "method":"get_tip_header","params": []}' \
  -H 'content-type:application/json' 'http://localhost:8114'
```

## Run Miner

Miner is disabled by default, unless you have setup the miner lock
to keep your mined KRYVON safe. See the comment of the section `[block_assembler]`
in `kryvon.toml` how to configure it.

After setting up the config file, restart the process `kryvon run`, and start the
miner process:

```shell
kryvon miner
```
