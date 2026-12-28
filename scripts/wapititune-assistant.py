#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""User-authorized local Wapititune assistant mailbox. No network or library IO."""
import argparse
import json
import os
from pathlib import Path
import re
import socket
import stat
import struct
import sys

MAX_REQUEST = 32 * 1024
MAX_REPLY = 512 * 1024 + 4096
PREFIX = re.compile(r"wapititune-ai-(?:remote-)?[a-f0-9]{24}\Z")
FLATPAK_PREFIX = re.compile(r"wapiti-[rl]-[a-f0-9]{24}\Z")
APP_ID = "io.github.radio0but.Wapititune"

def private_runtime():
    value = os.environ.get("XDG_RUNTIME_DIR")
    if not value:
        raise ValueError("No private XDG_RUNTIME_DIR")
    p = Path(value)
    m = p.lstat()
    if not p.is_absolute() or p.resolve(strict=True) != p or not stat.S_ISDIR(m.st_mode) or m.st_uid != os.geteuid() or stat.S_IMODE(m.st_mode) != 0o700:
        raise ValueError("Unsafe XDG_RUNTIME_DIR")
    return p

def private_roots():
    root = private_runtime()
    app = root / "app" / APP_ID
    roots = [root]
    try:
        m = app.lstat()
        if app.resolve(strict=True) == app and stat.S_ISDIR(m.st_mode) and m.st_uid == os.geteuid() and stat.S_IMODE(m.st_mode) == 0o700:
            roots.append(app)
    except OSError:
        pass
    return roots

def prefix_for(root):
    return FLATPAK_PREFIX if root.name == APP_ID and root.parent.name == "app" else PREFIX

def is_remote(name):
    return name.startswith(("wapititune-ai-remote-", "wapiti-r-"))

def session_path(root, name):
    p = Path(name)
    if not p.is_absolute():
        p = root / p
    if p.parent != root or not prefix_for(root).fullmatch(p.name):
        raise ValueError("Not a Wapititune session in this runtime")
    m = p.lstat()
    if not stat.S_ISDIR(m.st_mode) or m.st_uid != os.geteuid() or stat.S_IMODE(m.st_mode) != 0o700 or p.resolve(strict=True) != p:
        raise ValueError("Unsafe local session")
    return p

def capability(p):
    d = os.open(p, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        m = os.fstat(d)
        if m.st_uid != os.geteuid() or stat.S_IMODE(m.st_mode) != 0o700:
            raise ValueError("Unsafe local session")
        f = os.open("capability", os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=d)
        try:
            m = os.fstat(f)
            if not stat.S_ISREG(m.st_mode) or m.st_uid != os.geteuid() or stat.S_IMODE(m.st_mode) != 0o600 or m.st_size != 48:
                raise ValueError("Unsafe capability")
            token = os.read(f, 49).decode("ascii")
            if not re.fullmatch(r"[a-f0-9]{48}", token):
                raise ValueError("Invalid capability")
            return token
        finally:
            os.close(f)
    finally:
        os.close(d)

def request(p, payload):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(2)
        m = (p / "bridge.sock").lstat()
        if not stat.S_ISSOCK(m.st_mode) or m.st_uid != os.geteuid() or stat.S_IMODE(m.st_mode) != 0o600:
            raise ValueError("Unsafe server socket")
        s.connect(str(p / "bridge.sock"))
        _, uid, _ = struct.unpack("3i", s.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, struct.calcsize("3i")))
        if uid != os.geteuid():
            raise ValueError("Server belongs to another user")
        payload["token"] = capability(p)
        encoded = json.dumps(payload, ensure_ascii=False, separators=(",", ":")).encode()
        if len(encoded) > MAX_REQUEST:
            raise ValueError("Request too large")
        s.sendall(encoded + b"\n")
        with s.makefile("rb") as f:
            reply = f.readline(MAX_REPLY + 1)
        if len(reply) > MAX_REPLY or not reply.endswith(b"\n"):
            raise ValueError("Invalid bounded server reply")
        data = json.loads(reply)
        if not isinstance(data, dict):
            raise ValueError("Invalid server reply")
        # Explicit allowlist: never display an unexpected capability/token.
        if "error" in data:
            raise ValueError("Local server refused the request")
        if payload["operation"].startswith("remote_"):
            result = data.get("remote")
            allowed = {"status", "session", "review", "nonce", "review_hash", "receipt", "remaining_prompts", "expires_seconds", "deferred"}
            if not isinstance(result,dict) or not {"status","session"}.issubset(result) or not set(result).issubset(allowed) or result["status"] not in {"idle","search","pending_review","reviewed","pending_commit","created","queued","local_approval_in_progress","cancelled","verification_required"} or not isinstance(result["session"],str) or (result["session"] and not re.fullmatch(r"[a-f0-9]{48}",result["session"])):
                raise ValueError("Unexpected remote status")
            for key,size in (("nonce",48),("review_hash",64)):
                if result.get(key) is not None and (not isinstance(result[key],str) or not re.fullmatch(rf"[a-f0-9]{{{size}}}",result[key])):
                    raise ValueError("Unexpected remote confirmation")
            review=result.get("review")
            if review is not None and (not isinstance(review,dict) or set(review)!={"name","tracks"} or not isinstance(review["name"],str) or not isinstance(review["tracks"],list) or not 1<=len(review["tracks"])<=100 or any(not isinstance(row,dict) or set(row)!={"id","title","artist","album","genre","duration_ms","persistent_id","year","rating","play_count"} for row in review["tracks"])):
                raise ValueError("Unexpected remote review")
            receipt=result.get("receipt")
            if "deferred" in result and not isinstance(result["deferred"],bool):
                raise ValueError("Unexpected deferred mode")
            if receipt is not None:
                expected={"name","track_count","status"} if result.get("status")=="queued" else {"name","track_count","playlist_pid"}
                if not isinstance(receipt,dict) or set(receipt)!=expected or (result.get("status")=="queued" and (receipt.get("status")!="queued" or not result.get("deferred"))):
                    raise ValueError("Unexpected remote receipt")
            return result
        if payload["operation"] == "prompt":
            result = data.get("prompt")
            if not isinstance(result,dict) or set(result)!={"version","session","text","scope"} or result["version"]!=1 or result["scope"] not in ("catalog","selection") or not isinstance(result["session"],str) or not re.fullmatch(r"[a-f0-9]{48}",result["session"]) or not isinstance(result["text"],str) or not (0<len(result["text"].encode())<=8192):
                raise ValueError("Unexpected prompt")
            return result
        if payload["operation"] in ("metadata", "search"):
            is_search = payload["operation"] == "search"
            result = data.get("search" if is_search else "metadata")
            expected = {"version", "session", "tracks", "next_cursor" if is_search else "instruction"}
            if not isinstance(result, dict) or set(result) != expected:
                raise ValueError("Unexpected export")
            rows = result["tracks"]
            if not isinstance(rows, list) or not (0 if is_search else 1) <= len(rows) <= 100 or any(not isinstance(row, dict) or set(row) != ({"id", "title", "artist", "album", "genre", "duration_ms", "persistent_id", "year", "rating", "play_count"} if is_search else {"id", "title", "artist", "album", "genre", "duration_ms"}) for row in rows):
                raise ValueError("Unexpected metadata")
            return result
        if data.get("accepted") is not True:
            raise ValueError("Unexpected proposal acknowledgement")
        return {"accepted": True, "status": "pending_remote_review" if data.get("remote") is True else "pending_gui_confirmation"}

def main():
    p = argparse.ArgumentParser(description=__doc__)
    subs = p.add_subparsers(dest="op", required=True)
    subs.add_parser("list")
    subs.add_parser("remote-list")
    for op in ("prompt", "metadata", "search", "propose", "remote-begin", "remote-status", "remote-confirm", "remote-cancel"):
        sub = subs.add_parser(op)
        sub.add_argument("session", help="Exact private session directory displayed in Wapititune")
    a = p.parse_args()
    try:
        roots = private_roots()
        if a.op in ("list","remote-list"):
            sessions = []
            for root in roots:
                for x in root.iterdir():
                    if prefix_for(root).fullmatch(x.name) and (is_remote(x.name) == (a.op=="remote-list")):
                        try:
                            pth = session_path(root, x.name)
                            if (pth / "bridge.sock").is_socket() and (pth / "capability").is_file():
                                sessions.append(str(pth))
                        except (OSError, ValueError):
                            continue
            print(json.dumps({"sessions": sorted(sessions)}))
            return 0
        raw_path=Path(a.session)
        if raw_path.is_absolute():
            # The new Flatpak runtime resolves the same private app directory
            # to /run/flatpak/app/<ID> inside the sandbox. The host CLI maps
            # only that exact app alias back to the validated host root.
            if raw_path.parent == Path("/run/flatpak/app") / APP_ID:
                app_root=roots[0]/"app"/APP_ID
                if app_root not in roots or not FLATPAK_PREFIX.fullmatch(raw_path.name):
                    raise ValueError("Not a validated Wapititune Flatpak session")
                raw_path=app_root/raw_path.name
            if raw_path.parent not in roots:
                raise ValueError("Not a Wapititune session in this runtime")
            path=session_path(raw_path.parent,str(raw_path))
        else:
            candidates=[root for root in roots if prefix_for(root).fullmatch(raw_path.name)]
            if len(candidates)!=1:
                raise ValueError("Select an exact Wapititune session")
            path=session_path(candidates[0],a.session)
        payload = {"operation": a.op.replace("-","_")}
        if a.op in ("search","propose","remote-begin","remote-confirm","remote-cancel"):
            raw = sys.stdin.buffer.read(MAX_REQUEST + 1)
            if len(raw) > MAX_REQUEST:
                raise ValueError("Proposal too large")
            prop = json.loads(raw)
            if a.op == "search":
                if not isinstance(prop, dict) or not {"field","match","value","limit"}.issubset(prop) or not set(prop).issubset({"field","match","value","limit","cursor"}):
                    raise ValueError("Invalid search structure")
                payload["query"] = prop
            elif a.op.startswith("remote-"):
                expected={"remote-begin":{"prompt","confirmed"},"remote-confirm":{"session","review_hash","nonce","confirmed"},"remote-cancel":{"session"}}[a.op]
                if not isinstance(prop,dict) or set(prop)!=expected:
                    raise ValueError("Invalid remote request")
                payload.update(prop)
            else:
                if not isinstance(prop, dict) or set(prop) != {"session", "name", "tracks"}:
                    raise ValueError("Invalid proposal structure")
                payload["proposal"] = prop
        print(json.dumps(request(path, payload), ensure_ascii=False))
        return 0
    except (OSError, ValueError, TypeError):
        # Redact paths, capability, payload and arbitrary remote replies.
        print("Local Wapititune request refused or authorization unavailable.", file=sys.stderr)
        return 1

if __name__ == "__main__":
    sys.exit(main())
