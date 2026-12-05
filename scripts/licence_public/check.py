# SPDX-License-Identifier: MIT OR Apache-2.0
"""The reduced public licence check: four rules over the records the checked tree carries.

Reads: the tree, blobs and history of one revision through gitview.Repo, and RECORDS from that tree.
Writes: annotation lines on stdout, only through rules.emit. Exit codes: 0 clean, 1 findings, 2 usage,
invalid input or malformed record. Needs Python 3.9 and the standard library only.

    check.py [--rev REV | --base BASE --head HEAD] [--all-history]
"""
from __future__ import annotations

import hashlib
import json
import posixpath
import sys
from dataclasses import dataclass
from functools import cached_property
from typing import Any, Callable, Optional, Sequence, TextIO

import gitview
from rules import (NOTICE_NAME, REGULAR, SCAN_CHUNK, Finding, contains, emit, is_font, marker_in,
                   submodule_findings)

RECORDS = "scripts/licence_public/records.json"
MAX_RECORDS_BYTES = 1 << 22
KEYS = ("font_licences", "fonts", "notices", "ms_pl_mentions")
FONT_KEYS = ("path", "sha256", "licence", "notice", "attribution")
MAX_ATTRIBUTION_BYTES = 512
HEX = frozenset("0123456789abcdef")
CC_BY = "CC-BY-4.0"
MAX_NOTICE_BYTES = 1 << 20


class RecordError(Exception):
    """The records are missing or malformed (exit 2)."""


class UsageError(Exception):
    """The command line is not one of the accepted forms (exit 2)."""


@dataclass(frozen=True)
class FontRecord:
    path: str
    sha256: str
    licence: str
    notice: str
    attribution: str


@dataclass(frozen=True)
class Records:
    font_licences: frozenset[str]
    fonts: dict[str, FontRecord]
    notices: dict[str, str]
    mentions: frozenset[str]


def _no_duplicate_keys(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    keys = [key for key, _ in pairs]
    if len(set(keys)) != len(keys):
        raise RecordError("duplicate key in JSON object")
    return dict(pairs)


def _string(value: Any, what: str) -> str:
    if not isinstance(value, str) or not value or any(ord(char) < 32 or ord(char) == 127 for char in value):
        raise RecordError("%s: not a non-empty clean string" % what)
    return value


def _path(value: Any, what: str) -> str:
    text = _string(value, what)
    if text.startswith("/") or posixpath.normpath(text) != text or text.startswith("../"):
        raise RecordError("%s: not a relative normalised path" % what)
    return text


def _digest(value: Any, what: str) -> str:
    if not isinstance(value, str) or len(value) != 64 or not set(value) <= HEX:
        raise RecordError("%s: not a 64-digit lower-case sha256" % what)
    return value


def _rows(data: dict[str, Any], key: str, fields: Sequence[str]) -> list[dict[str, Any]]:
    rows = data[key]
    if not isinstance(rows, list) or not all(isinstance(row, dict) and tuple(sorted(row)) == tuple(sorted(fields))
                                             for row in rows):
        raise RecordError("%s: rows are not objects with exactly %s" % (key, ", ".join(fields)))
    return rows


def _unique(paths: list[str], what: str) -> None:
    if len(set(paths)) != len(paths):
        raise RecordError("%s: duplicate path" % what)


def parse_records(raw: bytes) -> Records:
    try:
        data = json.loads(raw.decode("utf-8"), object_pairs_hook=_no_duplicate_keys)
    except (UnicodeDecodeError, ValueError) as error:
        raise RecordError("%s: %s" % (RECORDS, error)) from error
    if not isinstance(data, dict) or tuple(sorted(data)) != tuple(sorted(KEYS)):
        raise RecordError("%s: keys are not exactly %s" % (RECORDS, ", ".join(KEYS)))
    if not isinstance(data["font_licences"], list):
        raise RecordError("font_licences: not a list")
    licences = frozenset(_string(item, "font_licences") for item in data["font_licences"])
    fonts = [FontRecord(_path(row["path"], "fonts.path"), _digest(row["sha256"], "fonts.sha256"),
                        _string(row["licence"], "fonts.licence"), _path(row["notice"], "fonts.notice"),
                        _attribution(row["attribution"], row["licence"]))
             for row in _rows(data, "fonts", FONT_KEYS)]
    notices = [(_path(row["path"], "notices.path"), _digest(row["sha256"], "notices.sha256"))
               for row in _rows(data, "notices", ("path", "sha256"))]
    mentions = [_path(row["path"], "ms_pl_mentions.path") for row in _rows(data, "ms_pl_mentions", ("path", "reason"))]
    for row in data["ms_pl_mentions"]:
        _string(row["reason"], "ms_pl_mentions.reason")
    _unique([font.path for font in fonts], "fonts")
    _unique([path for path, _ in notices], "notices")
    _unique(mentions, "ms_pl_mentions")
    return Records(licences, {font.path: font for font in fonts}, dict(notices), frozenset(mentions))


def _attribution(value: Any, licence: Any) -> str:
    if not isinstance(value, str) or bool(value) != (licence == CC_BY) or len(value.encode()) > MAX_ATTRIBUTION_BYTES:
        raise RecordError("fonts.attribution: required for %s, allowed only there, at most %d bytes"
                          % (CC_BY, MAX_ATTRIBUTION_BYTES))
    return value


@dataclass
class Ctx:
    """One revision under check: its tree, records and the changes of the commits in scope."""
    repo: gitview.Repo
    head: str
    entries: list[gitview.TreeEntry]
    records: Records
    scope: list[gitview.CommitInfo]

    @cached_property
    def by_path(self) -> dict[str, gitview.TreeEntry]:
        return {entry.path: entry for entry in self.entries}

    @cached_property
    def changes(self) -> list[gitview.DiffEntry]:
        found: list[gitview.DiffEntry] = []
        for commit in self.scope:
            found.extend(self.repo.diff_tree(commit.parents[0] if commit.parents else None, commit.oid))
        return found


def sha256_of(batch: gitview.Batch, oid: str) -> str:
    digest = hashlib.sha256()
    for chunk in batch.chunks(oid, SCAN_CHUNK):
        digest.update(chunk)
    return digest.hexdigest()


def _regular(ctx: Ctx, path: str) -> Optional[gitview.TreeEntry]:
    entry = ctx.by_path.get(path)
    return entry if entry is not None and entry.mode in REGULAR else None


def rule_submodule_link(ctx: Ctx) -> list[Finding]:
    seen = [(entry.mode, entry.path) for entry in ctx.entries]
    seen += [(change.new_mode, change.path) for change in ctx.changes if change.status[0] in "AMRCT"]
    return submodule_findings(seen)


def rule_ms_pl_marker(ctx: Ctx) -> list[Finding]:
    paths: dict[str, list[str]] = {}
    for entry in ctx.entries:
        if entry.mode in REGULAR:
            paths.setdefault(entry.oid, []).append(entry.path)
    for change in ctx.changes:
        if change.new_mode in REGULAR and change.status[0] in "AMRCT":
            paths.setdefault(change.new_oid, []).append(change.path)
    carried = set(ctx.records.notices.values())
    found = []
    with ctx.repo.batch() as batch:
        for oid, where in paths.items():
            open_paths = [path for path in where if path not in ctx.records.mentions]
            if open_paths and marker_in(batch, oid) and sha256_of(batch, oid) not in carried:
                found.append(Finding("ms-pl-marker", open_paths[0], "licence marker found in blob %s" % oid))
    return sorted(found, key=lambda finding: finding.path)


def _font_problem(ctx: Ctx, batch: gitview.Batch, entry: gitview.TreeEntry) -> Optional[str]:
    record = ctx.records.fonts.get(entry.path)
    if record is None:
        return "the font has no record in %s" % RECORDS
    if record.licence not in ctx.records.font_licences:
        return "licence %s not accepted" % record.licence
    if sha256_of(batch, entry.oid) != record.sha256:
        return "the font's bytes differ from its record"
    notice = _regular(ctx, record.notice)
    if notice is None or not NOTICE_NAME.match(posixpath.basename(notice.path)):
        return "its notice file is not in the tree"
    if record.attribution and not contains(batch, notice.oid, record.attribution.encode()):
        return "its attribution is not in the notice file"
    return None


def rule_font_licence(ctx: Ctx) -> list[Finding]:
    sniffed: dict[str, bool] = {}
    found = []
    with ctx.repo.batch() as batch:
        for entry in sorted((e for e in ctx.entries if e.mode in REGULAR), key=lambda item: item.path):
            if is_font(batch, entry, sniffed):
                problem = _font_problem(ctx, batch, entry)
                if problem is not None:
                    found.append(Finding("font-licence", entry.path, problem))
    return found


def rule_notice_present(ctx: Ctx) -> list[Finding]:
    found = []
    with ctx.repo.batch() as batch:
        for path, digest in sorted(ctx.records.notices.items()):
            entry = _regular(ctx, path)
            if entry is None:
                found.append(Finding("notice-present", path, "the carried notice is missing"))
            elif sha256_of(batch, entry.oid) != digest:
                found.append(Finding("notice-present", path, "the carried notice's bytes differ from its record"))
    return found


RULES: tuple[Callable[[Ctx], list[Finding]], ...] = (
    rule_ms_pl_marker, rule_submodule_link, rule_font_licence, rule_notice_present)


def _parse_scope(argv: Sequence[str]) -> tuple[dict[str, str], bool]:
    values: dict[str, str] = {}
    all_history, index = False, 0
    while index < len(argv):
        option = argv[index]
        if option == "--all-history":
            all_history, index = True, index + 1
        elif option in ("--rev", "--base", "--head") and option not in values and index + 1 < len(argv):
            values[option], index = argv[index + 1], index + 2
        else:
            raise UsageError("unusable argument %r" % option)
    if "--rev" in values and ("--head" in values or "--base" in values):
        raise UsageError("--rev cannot be combined with --base or --head")
    if ("--base" in values) != ("--head" in values):
        raise UsageError("--base and --head must be given together")
    if all_history and "--base" in values:
        raise UsageError("--all-history cannot be combined with --base or --head")
    return values, all_history


def _records(repo: gitview.Repo, entries: Sequence[gitview.TreeEntry]) -> Records:
    entry = next((item for item in entries if item.path == RECORDS and item.mode in REGULAR), None)
    if entry is None:
        raise RecordError("%s: missing" % RECORDS)
    with repo.batch() as batch:
        data = b"".join(batch.chunks(entry.oid, SCAN_CHUNK))
    if len(data) > MAX_RECORDS_BYTES:
        raise RecordError("%s: larger than %d bytes" % (RECORDS, MAX_RECORDS_BYTES))
    return parse_records(data)


def _context(repo: gitview.Repo, argv: Sequence[str]) -> Ctx:
    values, all_history = _parse_scope(argv)
    head = repo.rev(values.get("--head", values.get("--rev", "HEAD")))
    base = repo.rev(values["--base"]) if "--base" in values else None
    if base is not None and repo.merge_base(base, head) is None:
        raise gitview.InvalidInput("--base and --head share no history")
    history = repo.log(head)
    wanted = set(repo.commits(head, base)) if base is not None or all_history else {head}
    scope = [commit for commit in history if commit.oid in wanted]
    if not scope:
        raise gitview.InvalidInput("the range is empty")
    entries = repo.ls_tree(head)
    return Ctx(repo, head, entries, _records(repo, entries), scope)


def main(argv: Sequence[str], repo: Optional[gitview.Repo] = None, out: Optional[TextIO] = None) -> int:
    stream = out if out is not None else sys.stdout
    try:
        ctx = _context(repo if repo is not None else gitview.Repo("."), argv)
        findings = [finding for rule in RULES for finding in rule(ctx)]
    except (UsageError, gitview.InvalidInput) as error:
        emit(Finding("usage", "", str(error)), stream)
        return 2
    except RecordError as error:
        emit(Finding("records", "", str(error)), stream)
        return 2
    except gitview.GitError as error:
        emit(Finding("git", "", str(error)), stream)
        return 2
    for finding in findings:
        emit(finding, stream)
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
