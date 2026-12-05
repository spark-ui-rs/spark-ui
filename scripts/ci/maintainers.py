"""Reader of `.github/maintainers.toml`, the one definition of a valid maintainer record.

ADR-0023 (closed key set, one parser) and ADR-0025 (agents act with the Owner's login); ACCESS-MODEL v16.
Standard library only, no `tomllib`: the record is a closed format the general TOML grammar would widen.
Every reader of the record calls `loads`, `load` or `load_rev`; none parses the file itself.

    python3 scripts/ci/maintainers.py check [--path P | --rev REV [--repo DIR]]
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

RECORD_PATH = ".github/maintainers.toml"
LOGIN_RE = re.compile(r"^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$")
REV_RE = re.compile(r"^[A-Za-z0-9._/-]+$")
KEYS = ("owner", "maintainers")

_ASSIGNMENT = re.compile(r"^([A-Za-z_][A-Za-z0-9_-]*)\s*=\s*(.*)$")
_STRING = r'"([^"\\]*)"'
_STRING_VALUE = re.compile(rf"^{_STRING}\s*(?:#.*)?$")
_ARRAY_VALUE = re.compile(rf"^\[\s*((?:{_STRING}\s*,\s*)*{_STRING})?\s*,?\s*\]\s*(?:#.*)?$")


class MaintainersError(Exception):
    """A finding: `<source>:<line> — <problem> → <expected>` (line 0 when no line applies)."""


@dataclass(frozen=True)
class Maintainers:
    owner: str
    maintainers: tuple[str, ...]


def finding(source: str, line: int, problem: str, expected: str) -> MaintainersError:
    return MaintainersError(f"{source}:{line} — {problem} → {expected}")


def _strings(text: str) -> list[str]:
    return re.findall(_STRING, text)


def _parse_value(raw: str, source: str, line: int) -> str | list[str]:
    string = _STRING_VALUE.match(raw)
    if string:
        return string.group(1)
    if raw.startswith("["):
        array = _ARRAY_VALUE.match(raw)
        if not array or re.search(r",\s*\]", raw):
            raise finding(source, line, "array is not one line of quoted strings", 'maintainers = ["login", ...]')
        return _strings(array.group(1) or "")
    raise finding(source, line, "value is not a quoted string", 'key = "value"')


def _check_login(login: str, source: str, line: int) -> None:
    if not LOGIN_RE.match(login):
        raise finding(source, line, f"login {login!r} is not a GitHub login", f"match {LOGIN_RE.pattern}")


def loads(text: str, source: str) -> Maintainers:
    values: dict[str, str | list[str]] = {}
    lines: dict[str, int] = {}
    for number, raw_line in enumerate(text.splitlines(), start=1):
        stripped = raw_line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if stripped.startswith("["):
            raise finding(source, number, "table header", "only `owner` and `maintainers` keys")
        assignment = _ASSIGNMENT.match(stripped)
        if not assignment:
            raise finding(source, number, "line is not `key = value`", 'key = "value"')
        key, raw_value = assignment.groups()
        if key not in KEYS:
            raise finding(source, number, f"unknown key {key!r}", f"only {' and '.join(KEYS)}")
        if key in values:
            raise finding(source, number, f"duplicate key {key!r}", "each key once")
        values[key] = _parse_value(raw_value.strip(), source, number)
        lines[key] = number
    return _build(values, lines, source)


def _build(values: dict[str, str | list[str]], lines: dict[str, int], source: str) -> Maintainers:
    for key in KEYS:
        if key not in values:
            raise finding(source, 1, f"missing key {key!r}", f"{key} present")
    owner, listed = values["owner"], values["maintainers"]
    if not isinstance(owner, str):
        raise finding(source, lines["owner"], "owner is not a string", 'owner = "login"')
    if not isinstance(listed, list):
        raise finding(source, lines["maintainers"], "maintainers is not an array", 'maintainers = ["login"]')
    if not listed:
        raise finding(source, lines["maintainers"], "maintainers is empty", "at least one login")
    _check_login(owner, source, lines["owner"])
    seen: set[str] = set()
    for login in listed:
        _check_login(login, source, lines["maintainers"])
        if login.casefold() in seen:
            raise finding(source, lines["maintainers"], f"duplicate login {login!r}", "each login once")
        seen.add(login.casefold())
    if owner.casefold() not in seen:
        raise finding(source, lines["owner"], "owner is not in maintainers", "owner listed in maintainers")
    return Maintainers(owner, tuple(listed))


def load(path: Path | str) -> Maintainers:
    try:
        text = Path(path).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        raise finding(str(path), 0, f"cannot read the record ({error.__class__.__name__})", "a readable UTF-8 file")
    return loads(text, str(path))


def rev_source(rev: str) -> str:
    """The `git cat-file` object name of the record at `rev`; a revision that could be an option is a finding."""
    source = f"{rev}:{RECORD_PATH}"
    if not REV_RE.match(rev) or rev.startswith("-"):
        raise finding(source, 0, "revision has characters outside [A-Za-z0-9._/-] or starts with -", "a plain ref or SHA")
    return source


def load_rev(rev: str, repo: Path | str = ".") -> Maintainers:
    source = rev_source(rev)
    result = subprocess.run(
        ["git", "-C", str(repo), "cat-file", "blob", source], capture_output=True, text=True, check=False
    )
    if result.returncode != 0:
        reason = (result.stderr.strip().splitlines() or ["git failed"])[0]
        raise finding(source, 0, f"cannot read the record ({reason})", "the record committed at that revision")
    return loads(result.stdout, source)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check the maintainer record.")
    commands = parser.add_subparsers(dest="command", required=True)
    check = commands.add_parser("check", help="parse the record and print owner and count")
    where = check.add_mutually_exclusive_group()
    where.add_argument("--path", default=RECORD_PATH)
    where.add_argument("--rev")
    check.add_argument("--repo", default=".")
    args = parser.parse_args(argv)
    try:
        record = load_rev(args.rev, args.repo) if args.rev else load(args.path)
    except MaintainersError as error:
        print(error)
        return 1
    print(f"owner={record.owner} maintainers={len(record.maintainers)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
