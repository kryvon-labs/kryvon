# KRYVON systemd unit configuration

The provided files should work with systemd version 219 or later.

## Instructions

The following instructions assume that:

* you want to run kryvon as user `kryvon` and group `kryvon`, and store data in `/var/lib/kryvon`.
* you want to join mainnet.
* you are logging in as a non-root user account that has `sudo` permissions to execute commands as root.

First, get kryvon and move the binary into the system binary directory, and setup the appropriate ownership and permissions:

```bash
sudo cp /path/to/kryvon /usr/local/bin
sudo chown root:root /usr/local/bin/kryvon
sudo chmod 755 /usr/local/bin/kryvon
```

Setup the directories and generate config files for mainnet.

```bash
sudo mkdir /var/lib/kryvon
sudo /usr/local/bin/kryvon init -C /var/lib/kryvon --chain mainnet --log-to stdout
```

Setup the user and group and the appropriate ownership and permissions.

```bash
sudo groupadd kryvon
sudo useradd \
  -g kryvon --no-user-group \
  --home-dir /var/lib/kryvon --no-create-home \
  --shell /usr/sbin/nologin \
  --system kryvon

sudo chown -R kryvon:kryvon /var/lib/kryvon
sudo chmod 755 /var/lib/kryvon
sudo chmod 644 /var/lib/kryvon/kryvon.toml /var/lib/kryvon/kryvon-miner.toml
```

From the directory containing this README, install the bundled systemd service
unit, reload the systemd daemon, and start the node.

```bash
sudo cp kryvon.service /etc/systemd/system/
sudo chown root:root /etc/systemd/system/kryvon.service
sudo chmod 644 /etc/systemd/system/kryvon.service
sudo systemctl daemon-reload
sudo systemctl start kryvon.service
```

Start the node automatically on boot if you like:

```bash
sudo systemctl enable kryvon.service
```

Check kryvon's status:

```bash
sudo systemctl status kryvon.service
```

If kryvon doesn't seem to start properly you can view the logs to figure out the problem:

```bash
sudo journalctl --boot -u kryvon.service
```

Following the similar instructions to start a miner:

```bash
sudo cp kryvon-miner.service /etc/systemd/system/
sudo chown root:root /etc/systemd/system/kryvon-miner.service
sudo chmod 644 /etc/systemd/system/kryvon-miner.service
sudo systemctl daemon-reload
sudo systemctl start kryvon-miner.service
```

Let the miner starts automatically on boot:

```bash
sudo systemctl enable kryvon-miner.service
```
