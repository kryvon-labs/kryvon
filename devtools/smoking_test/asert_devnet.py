"""Verify an ASERT activation on a disposable, loopback-only Dummy PoW chain.

Run with the pre-fork and ASERT-enabled kryvon binaries as positional arguments.
"""

import argparse
import json
import re
import socket
import subprocess
import tempfile
import time
import urllib.request
from contextlib import ExitStack, contextmanager
from pathlib import Path


ANCHOR_HEIGHT = 13
ANCHOR_DIFFICULTY = 5_000_000_000_000
HALF_LIFE = 1_800
POW_LIMIT = 0x20010000
BA_ARG = "0xfc6a14efa21dda983e863549c2c6015132147a1e30433db78e0226bfeb4f9908"
HTTP = urllib.request.build_opener(urllib.request.ProxyHandler({}))


class RpcError(Exception):
    pass


def available_ports(count):
    with ExitStack() as stack:
        sockets = [stack.enter_context(socket.socket()) for _ in range(count)]
        for sock in sockets:
            sock.bind(("127.0.0.1", 0))
        return [sock.getsockname()[1] for sock in sockets]


def wait_for(description, get_result, timeout=30):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            if result := get_result():
                return result
        except OSError:
            pass
        time.sleep(0.1)
    raise AssertionError(f"timed out waiting for {description}")


@contextmanager
def run(binary, directory, command, *options):
    log = directory / f"{command}.log"
    with log.open("w") as output:
        process = subprocess.Popen(
            [binary, "-C", directory, command, *options],
            stdout=output,
            stderr=subprocess.STDOUT,
        )
        try:
            yield process
        except BaseException:
            print(log.read_text()[-5000:], flush=True)
            raise
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()


class Node:
    def __init__(self, old, directory, rpc_port, p2p_port, peer=None):
        self.directory = directory
        self.rpc_port = rpc_port
        self.address = f"/ip4/127.0.0.1/tcp/{p2p_port}"
        subprocess.run(
            [old, "-C", directory, "init", "--chain", "dev", "--rpc-port", str(rpc_port),
             "--p2p-port", str(p2p_port), "--genesis-message", "ASERT smoke test", "--ba-arg", BA_ARG,
             "--log-to", "stdout"], check=True, capture_output=True,
        )
        config = directory / "kryvon.toml"
        content = config.read_text().replace(f"/ip4/0.0.0.0/tcp/{p2p_port}", self.address)
        assert self.address in content and f"127.0.0.1:{rpc_port}" in content
        content = re.sub(r"^bootnodes = .*", f"bootnodes = {json.dumps([peer] if peer else [])}", content, flags=re.M)
        content = re.sub(r"^modules = .*", 'modules = ["Net", "Miner", "Chain", "IntegrationTest"]', content, flags=re.M)
        config.write_text(content)

    def activate(self, anchor_timestamp):
        spec = self.directory / "specs" / "dev.toml"
        with spec.open("a") as output:
            output.write(f"\n[params.asert]\nanchor_height = {ANCHOR_HEIGHT}\n"
                         f"anchor_timestamp = {anchor_timestamp}\nanchor_difficulty = {ANCHOR_DIFFICULTY}\n"
                         f"half_life = {HALF_LIFE}\n")

    def rpc(self, method, *params):
        message = dict(jsonrpc="2.0", id=1, method=method, params=params)
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.rpc_port}", data=json.dumps(message).encode(),
            headers={"Content-Type": "application/json"},
        )
        with HTTP.open(request, timeout=3) as response:
            result = json.load(response)
        if "error" in result:
            raise RpcError(result["error"])
        return result["result"]

    def tip(self):
        return self.rpc("get_tip_header")

    def hash_at(self, height):
        return self.rpc("get_block_hash", hex(height))

    def template(self, height):
        return wait_for(f"template at height {height}", lambda: self.template_at(height))

    def template_at(self, height):
        template = self.rpc("get_block_template")
        return template if int(template["number"], 16) == height else None


def expected_bits(timestamp, anchor_timestamp, height=ANCHOR_HEIGHT):
    """Reference target using Python's unbounded integers."""
    delay = timestamp - anchor_timestamp - 60_000 * (height - ANCHOR_HEIGHT)
    integral, remainder = divmod(delay, 1000 * HALF_LIFE)
    fraction = remainder * 65_536 // (1000 * HALF_LIFE)
    polynomial = 195_766_423_245_049 * fraction + 971_821_376 * fraction ** 2 + 5_127 * fraction ** 3
    factor = 65_536 + (polynomial + (1 << 47)) // (1 << 48)
    scaled = ((1 << 256) // ANCHOR_DIFFICULTY) * factor
    shift = integral - 16
    scaled = scaled << shift if shift >= 0 else scaled >> -shift
    target = min(max(scaled, 1 << 128), 1 << 248)
    exponent = (target.bit_length() + 7) // 8
    return hex((exponent << 24) | (target >> (8 * (exponent - 3))))


def rejects(call, expected):
    try:
        call()
    except RpcError as error:
        assert expected in str(error), error
        print(f"rejected {expected} {error}", flush=True)
    else:
        raise AssertionError(f"expected rejection {expected}")


def verify(old, new, folder, stack):
    ports = iter(available_ports(6))
    source = Node(old, folder / "upgraded", next(ports), next(ports))
    legacy = Node(old, folder / "legacy", next(ports), next(ports), source.address)
    fresh = Node(old, folder / "fresh", next(ports), next(ports), source.address)
    with run(old, source.directory, "run"):
        wait_for("legacy source RPC", source.tip)
        for height in range(1, ANCHOR_HEIGHT):
            source.template(height)
            source.rpc("generate_block")
        original = [source.hash_at(height) for height in range(ANCHOR_HEIGHT)]
        stack.enter_context(run(old, legacy.directory, "run"))
        wait_for("legacy prefix sync", lambda: legacy.tip()["hash"] == original[-1])
        legacy.rpc("set_network_active", False)

    anchor_time = time.time_ns() // 1_000_000
    source.activate(anchor_time)
    fresh.activate(anchor_time)
    stack.enter_context(run(new, source.directory, "run", "--overwrite-spec"))
    wait_for("upgraded source RPC", source.tip)
    assert original == [source.hash_at(height) for height in range(ANCHOR_HEIGHT)]
    print(f"legacy prefix preserved heights=0..{ANCHOR_HEIGHT - 1} tip={original[-1]}", flush=True)
    initial = source.template(ANCHOR_HEIGHT)
    time.sleep(1.2)
    template = source.template(ANCHOR_HEIGHT)
    assert template["parent_hash"] == initial["parent_hash"]
    assert template["work_id"] != initial["work_id"]
    for candidate in (initial, template):
        timestamp = int(candidate["current_time"], 16)
        expected = expected_bits(timestamp, anchor_time)
        assert candidate["compact_target"] == expected, (
            f"timestamp={timestamp}, anchor={anchor_time}, expected={expected}, got={candidate['compact_target']}"
        )
    assert int(template["compact_target"], 16) > int(initial["compact_target"], 16)
    assert int(initial["compact_target"], 16) != POW_LIMIT
    print(f"same-tip template refresh {initial['current_time']} {initial['compact_target']} -> "
          f"{template['current_time']} {template['compact_target']}", flush=True)

    def candidate_at(timestamp):
        return dict(template, current_time=hex(timestamp), compact_target=expected_bits(timestamp, anchor_time))

    ancestor_times = sorted(int(source.rpc("get_header_by_number", hex(height))["timestamp"], 16)
                            for height in range(ANCHOR_HEIGHT - 11, ANCHOR_HEIGHT))
    rejects(lambda: source.rpc("generate_block_with_template", candidate_at(ancestor_times[5])), "BlockTimeTooOld")
    rejects(lambda: source.rpc("generate_block_with_template", candidate_at(time.time_ns() // 1_000_000 + 125_000)), "BlockTimeTooNew")
    moved_timestamp = int(template["current_time"], 16) + 60_000
    rejects(lambda: source.rpc("generate_block_with_template", dict(template, current_time=hex(moved_timestamp))), "TargetMismatch")

    miner_config = source.directory / "kryvon-miner.toml"
    miner_config.write_text(miner_config.read_text().replace("value = 60000", "value = 750")
                            .replace("poll_interval = 1000", "poll_interval = 200"))
    with run(new, source.directory, "miner"):
        wait_for("fork block mined by the new binary", lambda: source.hash_at(ANCHOR_HEIGHT))
    fork_hash = source.hash_at(ANCHOR_HEIGHT)
    fork_block = source.rpc("get_block", fork_hash, "0x2")
    fork_block["header"].pop("hash", None)
    for transaction in fork_block["transactions"]:
        transaction.pop("hash", None)
    rejects(lambda: legacy.rpc("submit_block", template["work_id"], fork_block), "TargetMismatch")
    assert legacy.tip()["hash"] == original[-1]
    print(f"new miner produced height={ANCHOR_HEIGHT} hash={fork_hash} old_tip={ANCHOR_HEIGHT - 1}", flush=True)

    for height in range(int(source.tip()["number"], 16) + 1, 23):
        source.template(height)
        source.rpc("generate_block")
    source_tip = source.tip()
    stack.enter_context(run(new, fresh.directory, "run"))
    wait_for("fresh full sync across the fork and next epoch", lambda: fresh.tip()["hash"] == source_tip["hash"])
    assert [fresh.hash_at(height) for height in range(23)] == [source.hash_at(height) for height in range(23)]
    print(f"fresh full sync height={int(source_tip['number'], 16)} tip={source_tip['hash']}", flush=True)
    source.template(23)
    relayed = source.rpc("generate_block")
    wait_for("live post-fork block relay", lambda: fresh.tip()["hash"] == relayed)
    print(f"live relay height=23 tip={relayed}", flush=True)

    template = source.template(24)
    canonical = source.rpc("generate_block_with_template", template)
    uncle_time = int(template["current_time"], 16) + 1_000
    uncle_bits = expected_bits(uncle_time, anchor_time, 24)
    assert int(uncle_bits, 16) > int(template["compact_target"], 16)
    uncle = source.rpc("generate_block_with_template", dict(template, current_time=hex(uncle_time), compact_target=uncle_bits))
    assert source.tip()["hash"] == canonical

    def template_with_uncle():
        candidate = source.template_at(25)
        return candidate if candidate and any(item["hash"] == uncle for item in candidate["uncles"]) else None

    candidate = wait_for("variable difficulty uncle template", template_with_uncle)
    included = source.rpc("generate_block_with_template", candidate)
    assert source.rpc("get_block", included)["uncles"][0]["header"]["hash"] == uncle
    wait_for("relay of block with an ASERT uncle", lambda: fresh.tip()["hash"] == included)
    print(f"different-target uncle accepted in height=25 hash={uncle}", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("legacy_binary", type=Path)
    parser.add_argument("new_binary", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="kryvon-asert-") as folder, ExitStack() as stack:
        verify(args.legacy_binary.resolve(strict=True), args.new_binary.resolve(strict=True), Path(folder), stack)
