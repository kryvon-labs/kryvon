"""Independent V2 compact/Molecule/SHA3 vector, using bundled SQIsign round-3 public keys."""
import hashlib
from pathlib import Path
import struct

root = Path(__file__).resolve().parent.parent
vectors = (root / "src/pqisgin/KAT/PQCsignKAT_270_SQIsign_p324_3.rsp").read_text()
public_keys = [bytes.fromhex(line[5:]) for line in vectors.splitlines() if line.startswith("pk = ")][:2]


def uint32(value):
    return struct.pack("<I", value)


def table(fields):
    offset = 4 * (len(fields) + 1)
    offsets = []
    for field in fields:
        offsets.append(uint32(offset))
        offset += len(field)
    return uint32(offset) + b"".join(offsets) + b"".join(fields)


def byte_string(value):
    return uint32(len(value)) + value


def dynamic_vector(values):
    return table(values) if values else uint32(4)


def fixed_vector(values):
    return uint32(len(values)) + b"".join(values)


code = hashlib.sha3_256(b"KRYVON-NATIVE-SQISIGN-V1").digest()
locks = [table([code, b"\x00", byte_string(hashlib.sha3_256(pk).digest())]) for pk in public_keys]
outputs = [table([struct.pack("<Q", 10_000 + index), locks[owner], b""]) for index, owner in enumerate([0, 1, 0])]
resolved = dynamic_vector([table([output, byte_string(b"")]) for output in outputs])
raw = bytes([1, 3, 1]) + b"".join(bytes([index + 1]) * 32 + bytes([index]) for index in range(3))
raw += struct.pack("<Q", 10_000) + hashlib.sha3_256(public_keys[0]).digest()
witnesses = [table([byte_string(pk + bytes(200)), b"", b""]) for pk in public_keys]
witness_vector = dynamic_vector([byte_string(witness) for witness in witnesses])
transaction = raw + b"".join(pk + bytes(200) for pk in public_keys)
context = table([
    byte_string(b"KRYVON-TX-SQISIGN-V2"), bytes([0x11]) * 32, byte_string(raw), resolved, witness_vector,
    fixed_vector([uint32(0), uint32(2)]),
])
fields = {"transaction": transaction, "resolved_inputs": resolved, "signing_context": context, "digest": hashlib.sha3_256(context).digest(), "txid": hashlib.blake2b(raw, digest_size=32, person=b"ckb-default-hash").digest(), "witness_hash": hashlib.blake2b(transaction, digest_size=32, person=b"ckb-default-hash").digest()}
(root / "testdata/sqisign-signing-context.txt").write_text("".join(f"{key} = {value.hex()}\n" for key, value in fields.items()))
