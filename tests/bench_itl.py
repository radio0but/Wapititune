#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Lightweight synthetic, unencrypted 40k ITL import/index benchmark."""
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import time
import resource
from synthetic_itl import make_fixture

BIN = Path(__file__).resolve().parents[1] / "target/debug/rockdock"
with tempfile.TemporaryDirectory(prefix="rockdock-synthetic-itl-40k-") as td:
    td = Path(td)
    source = td / "fictional.itl"
    db = td / "catalog.sqlite"
    tracks = [(i, f"Fictional title {i}", f"Artist {i % 500}", f"Album {i % 5000}",
               f"C:\\Music\\Fictional-{i}.wav") for i in range(1, 40001)]
    source.write_bytes(make_fixture(tracks, list(range(1, 40001))))
    before = hashlib.sha256(source.read_bytes()).hexdigest()
    st = time.perf_counter()
    subprocess.run([str(BIN), "import-itl-experimental", str(source), str(db)], check=True, capture_output=True)
    first = time.perf_counter() - st
    rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    st = time.perf_counter()
    data = json.loads(subprocess.run([str(BIN), "cache-page", str(db)], check=True,
                                     capture_output=True).stdout)
    cached = (time.perf_counter() - st) * 1000
    assert data["library_count"] == 40000 and len(data["rows"]) == 100
    assert hashlib.sha256(source.read_bytes()).hexdigest() == before
    print(f"Synthetic unencrypted ITL {source.stat().st_size:,} bytes; 40k tracks + playlist.")
    print(f"Debug import/index: {first:.3f} s; max child RSS {rss} KiB; cached first page {cached:.2f} ms")
    print("Source SHA unchanged. Not a benchmark on a real Apple-generated populated ITL.")
