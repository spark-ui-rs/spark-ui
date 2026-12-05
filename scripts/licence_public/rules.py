# SPDX-License-Identifier: MIT OR Apache-2.0
"""Rules both licence checks share: the finding, its one printer and the three content rules.

Reads: git objects through a `gitview.Batch`. Writes: annotation lines through `emit` only.
"""
from __future__ import annotations

import contextlib
import posixpath
import re
import sys
from dataclasses import dataclass
from typing import Iterable, Optional, TextIO

import gitview

SCAN_CHUNK = 1 << 20
PROBE_BYTES = 8192
MARKER = re.compile(rb"Microsoft[ ]Public[ ]License|\bM[sS]-PL\b")
MARKER_OVERLAP = 32
REGULAR = ("100644", "100755")
GITLINK = "160000"
GITMODULES = ".gitmodules"
LINK_TEXT = "a submodule link (mode 160000)"
GITMODULES_TEXT = "a .gitmodules file"
REFUSED = " is not allowed, the fork is plain files"
NOTICE_NAME = re.compile(
    r"^(licen[cs]e|notice|copying|third[-_]party[-_]notices|ofl)([-._].*)?$|^.*[-._]notice([-._].*)?$", re.IGNORECASE)
FONT_EXTENSIONS = (".ttf", ".otf", ".ttc", ".woff", ".woff2")
FONT_MAGIC = (b"\x00\x01\x00\x00", b"OTTO", b"ttcf", b"wOFF", b"wOF2")


@dataclass(frozen=True)
class Finding:
    rule: str
    path: str
    text: str
    level: str = "error"
    commit: Optional[str] = None
    blob: Optional[str] = None


def _escape(text: str, in_property: bool) -> str:
    text = text.encode("utf-8", "surrogateescape").decode("utf-8", "replace")
    text = text.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
    return text.replace(":", "%3A").replace(",", "%2C") if in_property else text


def emit(finding: Finding, out: Optional[TextIO] = None) -> None:
    """The only printer: one workflow-command line, every datum escaped (V2)."""
    stream = out if out is not None else sys.stdout
    where = " file=" + _escape(finding.path, True) if finding.path else ""
    stream.write("::%s%s::%s: %s\n" % (finding.level, where, _escape(finding.rule, False),
                                       _escape(finding.text, False)))


def is_submodule_entry(mode: str, path: str) -> bool:
    return mode == GITLINK or posixpath.basename(path).lower() == GITMODULES


def submodule_findings(seen: Iterable[tuple[str, str]]) -> list[Finding]:
    """One finding per path that is a submodule link or a `.gitmodules` file, from (mode, path) pairs."""
    found: dict[str, str] = {}
    for mode, path in seen:
        if is_submodule_entry(mode, path) and found.get(path) != LINK_TEXT:
            found[path] = (LINK_TEXT if mode == GITLINK else GITMODULES_TEXT) + REFUSED
    return [Finding("submodule-link", path, what) for path, what in sorted(found.items())]


def marker_in(batch: gitview.Batch, oid: str, skip: int = 0) -> bool:
    if b"\0" in batch.head(oid, PROBE_BYTES):
        return False
    tail = b""
    for chunk in batch.chunks(oid, SCAN_CHUNK):
        cut = min(skip, len(chunk))
        chunk, skip = chunk[cut:], skip - cut
        buffer = tail + chunk
        if MARKER.search(buffer, 1 if tail else 0):
            return True
        tail = buffer[-MARKER_OVERLAP:]
    return False


def contains(batch: gitview.Batch, oid: str, needle: bytes) -> bool:
    tail = b""
    with contextlib.closing(batch.chunks(oid, SCAN_CHUNK)) as pieces:
        for chunk in pieces:
            buffer = tail + chunk
            if needle in buffer:
                return True
            tail = buffer[-(len(needle) - 1):] if len(needle) > 1 else b""
    return False


def is_font(batch: gitview.Batch, entry: gitview.TreeEntry, sniffed: dict[str, bool]) -> bool:
    if entry.path.lower().endswith(FONT_EXTENSIONS):
        return True
    if entry.oid not in sniffed:
        sniffed[entry.oid] = batch.head(entry.oid, 4) in FONT_MAGIC
    return sniffed[entry.oid]
