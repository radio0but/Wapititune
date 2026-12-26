# SPDX-License-Identifier: AGPL-3.0-only
"""Read-only normalization of exported iTunes property lists."""
from __future__ import annotations

import base64
import datetime
import plistlib
import re
from pathlib import Path
from urllib.parse import unquote, urlsplit
from xml.parsers.expat import ExpatError


class LibraryError(ValueError):
    """The export cannot be safely interpreted."""


_DRIVE = re.compile(r"^/?[a-zA-Z]:[/\\]")


def file_uri_path(uri: str) -> str | None:
    """Decode file URI to a logical path without touching the filesystem."""
    try:
        u = urlsplit(uri)
        if u.scheme.lower() != "file" or u.query or u.fragment:
            return None
        p = unquote(u.path, errors="strict")
        if "\x00" in p:
            return None
        if u.netloc and u.netloc.lower() != "localhost":
            # Preserve the source host; never initiate a network connection.
            return "//" + u.netloc + p
        if _DRIVE.match(p):
            return p.lstrip("/").replace("\\", "/")
        return p if p.startswith("/") else None
    except (ValueError, UnicodeError):
        return None


def _windows_path(path: str) -> bool:
    return bool(_DRIVE.match(path)) or path.startswith("//")


def map_path(path: str | None, mappings: list[tuple[str, str]]) -> str | None:
    """Map explicitly configured absolute prefixes, longest matching first.

    Match Windows drives/UNC without case sensitivity, preserving case in
    the suffix. Reject traversal in suffixes rather than guessing.
    """
    if path is None:
        return None
    if _windows_path(path):
        path = path.replace("\\", "/")
    for prefix, destination in sorted(mappings, key=lambda m: len(m[0]), reverse=True):
        src = prefix.replace("\\", "/") if _windows_path(prefix) else prefix
        src = src.rstrip("/") or "/"
        comparable, needle = (path.casefold(), src.casefold()) if _windows_path(prefix) else (path, src)
        if comparable == needle:
            suffix = ""
        elif comparable.startswith(needle.rstrip("/") + "/"):
            suffix = path[len(src):].lstrip("/")
        else:
            continue
        if any(part == ".." for part in suffix.split("/")):
            return None
        return destination.rstrip("/") + "/" + suffix if suffix else destination
    # POSIX paths can be reported directly. Unmapped Windows/UNC paths need a mapping.
    if not _windows_path(path) and ".." not in path.split("/"):
        return path
    return None


def parse_mapping(value: str) -> tuple[str, str]:
    src, sep, dst = value.partition("=")
    if not sep or not src or not dst.startswith("/") or ".." in dst.split("/"):
        raise LibraryError("Mapping must be ABSOLUTE_SOURCE=/absolute/linux/destination")
    if not (src.startswith("/") or _DRIVE.match(src)):
        raise LibraryError("Mapping source must be absolute")
    if _DRIVE.match(src):
        src = src.lstrip("/").replace("\\", "/")
    return src, dst


def _require_dict(value, where):
    if not isinstance(value, dict):
        raise LibraryError(f"{where} must be a dictionary")
    return value


def _id(value, where):
    if type(value) is not int or value < 0:
        raise LibraryError(f"{where} must be a nonnegative integer")
    return value


def _json_safe(value):
    if isinstance(value, datetime.datetime):
        return {"$type": "date", "value": value.isoformat() + ("Z" if value.tzinfo is None else "")}
    if isinstance(value, bytes):
        return {"$type": "data", "base64": base64.b64encode(value).decode("ascii")}
    if isinstance(value, plistlib.UID):
        return {"$type": "uid", "value": value.data}
    if isinstance(value, dict):
        return {str(key): _json_safe(v) for key, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [_json_safe(v) for v in value]
    return value


def read_library(source: Path, mappings=()) -> dict:
    """Read an export and return metadata, tracks, playlists and diagnostics.

    No tracks, original libraries, device or network locations are opened or changed.
    """
    try:
        with source.open("rb") as f:
            data = plistlib.load(f)
    except (OSError, ValueError, TypeError, plistlib.InvalidFileException, ExpatError, OverflowError) as exc:
        raise LibraryError(f"Cannot read iTunes plist: {exc}") from exc
    data = _require_dict(data, "Library")
    tracks_in = _require_dict(data.get("Tracks"), "Tracks")
    playlists_in = data.get("Playlists", [])
    if not isinstance(playlists_in, list):
        raise LibraryError("Playlists must be an array")

    tracks, playlists, warnings = [], [], []
    ids = set()
    for key, record in tracks_in.items():
        record = _require_dict(record, f"Track {key}")
        tid = _id(record.get("Track ID"), f"Track {key} ID")
        if tid in ids:
            raise LibraryError(f"Duplicate Track ID: {tid}")
        ids.add(tid)
        if str(tid) != key:
            warnings.append(f"Track ID {tid}: dictionary key differs from Track ID")
        raw_uri = record.get("Location")
        source_path = file_uri_path(raw_uri) if isinstance(raw_uri, str) else None
        linux_path = map_path(source_path, list(mappings))
        if raw_uri is not None and linux_path is None:
            warnings.append(f"Track ID {tid}: location cannot be mapped")
        tracks.append({
            "track_id": tid, "source_key": key, "persistent_id": record.get("Persistent ID"),
            "source_uri": raw_uri, "source_path": source_path, "linux_path": linux_path,
            "metadata": _json_safe(record),
        })

    pids = set()
    for index, record in enumerate(playlists_in):
        record = _require_dict(record, f"Playlist {index}")
        pid = record.get("Playlist Persistent ID")
        if pid is not None:
            if not isinstance(pid, str) or pid in pids:
                raise LibraryError(f"Invalid or duplicate playlist persistent ID at index {index}")
            pids.add(pid)
        entries = record.get("Playlist Items", [])
        if not isinstance(entries, list):
            raise LibraryError(f"Playlist {index}: Playlist Items must be an array")
        items = []
        for entry in entries:
            entry = _require_dict(entry, f"Playlist {index} item")
            tid = _id(entry.get("Track ID"), f"Playlist {index} item Track ID")
            if tid not in ids:
                warnings.append(f"Playlist {index}: unresolved Track ID {tid}")
            items.append({"track_id": tid, "resolved": tid in ids, "metadata": _json_safe(entry)})
        playlists.append({
            "name": record.get("Name"), "playlist_id": record.get("Playlist ID"),
            "persistent_id": pid, "parent_persistent_id": record.get("Parent Persistent ID"),
            "folder": bool(record.get("Folder", False)),
            "smart": "Smart Info" in record or "Smart Criteria" in record,
            "items": items,
            "metadata": _json_safe({k: v for k, v in record.items() if k != "Playlist Items"}),
        })
    for index, playlist in enumerate(playlists):
        parent = playlist["parent_persistent_id"]
        if parent is not None and (not isinstance(parent, str) or parent not in pids):
            warnings.append(f"Playlist {index}: unresolved parent playlist")
    return {
        "format_version": 1,
        "library_metadata": _json_safe({k: v for k, v in data.items() if k not in ("Tracks", "Playlists")}),
        "tracks": tracks, "playlists": playlists, "warnings": warnings,
    }
