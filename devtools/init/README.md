# KRYVON Init Scripts

## Run KRYVON in daemon mode

KRYVON has a builtin daemon mode, command to run KRYVON in daemon mode(only for Linux/MacOS):

```bash
kryvon run --daemon
```

Check daemon status:

```bash
kryvon daemon --check
```

Stop daemon process:

```bash
kryvon daemon --stop
```

The daemon mode is only for Linux/MacOS, and the KRYVON service will not be started automatically after reboot.

## Init/Service Scripts

This folder provides the init/service scripts to start KRYVON node and miner as
daemons on various Unix like distributions.

See the README in each folder for the detailed instructions.

### Disclaimer

Users are expected to know how to administer their system, and these files
should be considered as only a guide or suggestion to setup KRYVON.
