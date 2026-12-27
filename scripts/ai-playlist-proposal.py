#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Local stdio adapter: transform a user-supplied scoped export into a proposal.
No library, path discovery, socket, subprocess, credential or network access.
"""
import argparse
import json
import re
import sys

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("name")
    p.add_argument("ids", nargs="+")
    a = p.parse_args()
    data_bytes = sys.stdin.buffer.read(262145)
    if len(data_bytes) > 262144:
        p.error("export too large")
    try:
        data = json.loads(data_bytes)
        token = data["session"]
        rows = data["tracks"]
        if not isinstance(token, str) or not re.fullmatch(r"[a-f0-9]{48}", token):
            raise ValueError()
        if data["version"] != 1 or not isinstance(rows, list) or not 1 <= len(rows) <= 100:
            raise ValueError()
        ids = {row["id"] for row in rows}
        if any(not isinstance(i, str) or not re.fullmatch(r"t[1-9][0-9]{0,2}", i) for i in ids):
            raise ValueError()
        if not 1 <= len(a.ids) <= 100 or not all(i in ids for i in a.ids):
            raise ValueError()
        if not a.name.strip() or len(a.name.encode()) > 512 or any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in a.name):
            raise ValueError()
    except (ValueError, KeyError, TypeError):
        p.error("invalid scoped export or proposal")
    print(json.dumps({"session": token, "name": a.name.strip(), "tracks": a.ids}, ensure_ascii=False))

if __name__ == "__main__":
    main()
