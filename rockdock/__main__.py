# SPDX-License-Identifier: AGPL-3.0-only
"""Read-only command-line interface."""
import argparse
import json
from pathlib import Path
import sys

from .library import LibraryError, parse_mapping, read_library


def main(argv=None):
    parser = argparse.ArgumentParser(prog="rockdock", description="Inspect an exported iTunes library without writing to it.")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("gui", help="Open the native desktop prototype.")
    cmd = sub.add_parser("import-xml", help="Parse an exported XML or binary property list (not an ITL file).")
    cmd.add_argument("library", type=Path)
    cmd.add_argument("--map", action="append", default=[], metavar="SOURCE=DESTINATION",
                     help="Explicit mapping from a source media path prefix to an absolute Linux path.")
    cmd.add_argument("--json", action="store_true", help="Report complete normalized metadata as JSON.")
    args = parser.parse_args(argv)
    if args.command == "gui":
        try:
            from .gui import run_gui
        except ImportError as exc:
            print(f"rockdock: GUI requires PyQt5: {exc}", file=sys.stderr)
            return 2
        return run_gui()
    try:
        library = read_library(args.library, [parse_mapping(m) for m in args.map])
    except LibraryError as e:
        print(f"rockdock: {e}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(library, ensure_ascii=False, indent=2))
    else:
        print(f"Tracks: {len(library['tracks'])}")
        print(f"Playlists: {len(library['playlists'])}")
        print(f"Mapped logical paths: {sum(t['linux_path'] is not None for t in library['tracks'])}")
        print(f"Warnings: {len(library['warnings'])}")
        for p in library["playlists"]:
            print(f"  {'[folder] ' if p['folder'] else ''}{p['name']!s} ({len(p['items'])} items)")
        for warning in library["warnings"]:
            print(f"  ! {warning}")
        print("Read-only: no media or device access. Mapped paths have not been checked for existence.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
