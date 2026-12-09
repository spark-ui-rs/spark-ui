"""The section of CHANGELOG.md that is the body of a release (ADR-0039 D5, T-000028)."""

from __future__ import annotations

import re

MAX_BODY = 125_000  # the longest body GitHub accepts for a release
SECTION_START = "## ["
DATE_SUFFIX = re.compile(r" - \d{4}-\d{2}-\d{2}")


class ChangelogError(Exception):
    """The section of a version is missing, empty or too long for a release body."""


def is_heading_of(line: str, version: str) -> bool:
    heading = f"## [{version}]"
    return line == heading or (line.startswith(heading) and DATE_SUFFIX.fullmatch(line, len(heading)) is not None)


def section(text: str, version: str) -> str:
    """The body under the heading `## [version]` (optionally ` - YYYY-MM-DD`), up to the next `## [`."""
    lines = text.splitlines()
    start = next((index for index, line in enumerate(lines) if is_heading_of(line, version)), None)
    if start is None:
        raise ChangelogError(f"CHANGELOG.md has no section headed `## [{version}]`")
    end = next((index for index in range(start + 1, len(lines)) if lines[index].startswith(SECTION_START)), len(lines))
    body = "\n".join(lines[start + 1 : end]).strip()
    if not body:
        raise ChangelogError(f"the section `## [{version}]` of CHANGELOG.md is empty")
    if len(body) > MAX_BODY:
        raise ChangelogError(f"the section `## [{version}]` of CHANGELOG.md is {len(body)} characters, over the {MAX_BODY} of a release body")
    return body
