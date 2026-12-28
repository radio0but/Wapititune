#!/usr/bin/env python3
"""Refresh Qt Linguist catalogs from QML and constant Rust display statuses."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent
TRANSLATIONS = ROOT / "translations"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--add", metavar="LOCALE", help="create an additional catalog, e.g. es or pt_BR")
parser.add_argument("--lupdate", help="path to Qt 6 lupdate")
args = parser.parse_args()
if args.add and not re.fullmatch(r"[a-z]{2,3}(?:_[A-Z]{2,3})?", args.add):
    parser.error("expected a language or language_TERRITORY, e.g. es or pt_BR")
if args.add == "fr":
    parser.error("French is the source language and needs no catalog")
lupdate = args.lupdate or shutil.which("lupdate6") or shutil.which("lupdate-qt6")
if not lupdate:
    qmake = shutil.which("qmake6") or shutil.which("qmake")
    if qmake:
        host_bin = subprocess.check_output([qmake, "-query", "QT_HOST_BINS"], text=True).strip()
        lupdate = str(Path(host_bin) / "lupdate")
if not lupdate:
    parser.error("Qt 6 lupdate is required")
catalogs = sorted(TRANSLATIONS.glob("wapititune_*.ts"))
if args.add:
    new = TRANSLATIONS / f"wapititune_{args.add}.ts"
    if new not in catalogs:
        catalogs.append(new)
# Generate static translation markers for known raw backend status strings.
# The actual status stays untranslated for application control flow.
statuses = set()
for source in (ROOT / "src").glob("*backend.rs"):
    for raw in re.findall(r'(?:\.set_(?:local_status|status|import_preview_ui)\(q\(|(?:status_template|status_fragment)\()"((?:[^"\\]|\\.)*)"', source.read_text()):
        statuses.add(json.loads('"' + raw + '"'))
with tempfile.TemporaryDirectory(prefix="wapititune-i18n-") as directory:
    generated = Path(directory) / "status_sources.cpp"
    generated.write_text("static const char * const statuses[] = {\n" + "".join(
        f'QT_TRANSLATE_NOOP("WapitituneStatus", {json.dumps(status, ensure_ascii=False)}),\n'
        for status in sorted(statuses)) + "};\n")
    for catalog in catalogs:
        cmd = [lupdate, str(ROOT / "qml"), str(ROOT / "src" / "desktop.h"),
               str(generated), "-locations", "none", "-source-language", "fr", "-no-obsolete",
               "-ts", str(catalog)]
        if not catalog.exists():
            cmd += ["-target-language", catalog.stem.removeprefix("wapititune_")]
        subprocess.run(cmd, check=True)
