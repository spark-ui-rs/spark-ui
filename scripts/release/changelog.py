"""The section of CHANGELOG.md that is the body of a release (ADR-0039 D5, T-000028)."""

from __future__ import annotations

MAX_BODY = 125_000


class ChangelogError(Exception):
    """The section of a version is missing, empty or too long for a release body."""


def section(text: str, version: str) -> str:
    return ""
