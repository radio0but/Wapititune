#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Validate English Qt Linguist coverage and invariant placeholders/filters."""
from pathlib import Path
import re
import xml.etree.ElementTree as ET

catalog=Path(__file__).resolve().parent.parent/"qt-desktop/translations/wapititune_en.ts"
root=ET.parse(catalog).getroot()
assert root.attrib["language"]=="en"
seen=set()
for ctx in root.findall("context"):
    for message in ctx.findall("message"):
        source=message.findtext("source")
        translation=message.find("translation")
        assert (ctx.findtext("name"),source) not in seen,source
        seen.add((ctx.findtext("name"),source))
        assert translation is not None and translation.get("type") not in {"unfinished","vanished","obsolete"} and translation.text is not None,source
        text=translation.text
        assert sorted(re.findall(r"%[1-9]",source))==sorted(re.findall(r"%[1-9]",text)),source
        assert re.findall(r"\*\.\w+",source)==re.findall(r"\*\.\w+",text),source
assert ("WapitituneStatus","%1 morceau(x) · sources protégées") in seen
assert ("WapitituneUI","Fichier") in seen
print(f"{len(seen)} finished English messages; placeholders and file filters preserved.")
