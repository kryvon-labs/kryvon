#!/usr/bin/env python3
"""Split generated schema types; retain the native transaction codec."""
import re
import sys
from pathlib import Path

source = sys.stdin.read()
starts = [match.start() for match in re.finditer(r"#\[derive\(Clone\)\]\npub struct ", source)]
schema = sys.argv[1] if len(sys.argv) > 1 else "blockchain"
assert schema in {"blockchain", "extensions", "protocols"}
directory = Path("util/gen-types/src/generated") / schema
directory.mkdir(exist_ok=True)
includes = [source[:starts[0]]]
for start, end in zip(starts, starts[1:] + [len(source)]):
    section = source[start:end]
    name = re.search(r"pub struct (\w+)", section)[1]
    if schema == "blockchain" and name == "Transaction":
        includes.append('include!("blockchain/native_transaction.rs");\n')
    else:
        filename = name.lower() + ".rs"
        assert section.count("\n") < 1000, name
        (directory / filename).write_text(section)
        includes.append(f'include!("{schema}/{filename}");\n')
(directory.parent / (schema + ".rs")).write_text("".join(includes))
