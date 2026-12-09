"""The one GET-only reader of the GitHub API for the repository's scripts (T-000009, ADR-0025).

`gh_get` takes no method and no header: the argv always starts `gh api -X GET`, the path comes from a closed
alphabet and a closed set of API roots, and a failure is one error type. A script that needs a read calls this;
none builds its own `gh` command line.
"""

from __future__ import annotations

import json
import re
import subprocess
from collections.abc import Callable
from typing import Any

ROOTS = frozenset({"user", "repos", "orgs"})
PATH_RE = re.compile(r"[A-Za-z0-9._/{}?=&,-]+")
STATUS_RE = re.compile(r"HTTP (\d{3})")
TIMEOUT_SECONDS = 60
HEAD = ["gh", "api", "-X", "GET", "-H", "Accept: application/vnd.github+json"]


class GhError(Exception):
    """A read that did not return JSON; `status` is the HTTP status, or 0 when there was none."""

    def __init__(self, status: int, message: str) -> None:
        super().__init__(message)
        self.status = status


def _checked(path: str) -> str:
    root = path.split("/", 1)[0].split("?", 1)[0]
    if not PATH_RE.fullmatch(path) or path.startswith(("/", "-")) or root not in ROOTS:
        raise GhError(0, f"path refused: {path!r} is outside user, repos and orgs or the allowed characters")
    return path


def run_gh(argv: list[str], runner: Callable[..., Any], **options: Any) -> str:
    """Run `argv` with `runner`; stdout on exit 0, else a `GhError` carrying the first line of stderr and its HTTP status."""
    try:
        done = runner(argv, **options, capture_output=True, text=True, check=False, timeout=TIMEOUT_SECONDS)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise GhError(0, f"gh did not run ({error.__class__.__name__})") from error
    if done.returncode != 0:
        first = (done.stderr.strip().splitlines() or ["gh failed"])[0]
        status = STATUS_RE.search(first)
        raise GhError(int(status.group(1)) if status else 0, first)
    return done.stdout


def gh_get(path: str, *, paginate: bool = False, runner: Callable[..., Any] = subprocess.run) -> Any:
    argv = [*HEAD, *(["--paginate", "--slurp"] if paginate else []), _checked(path)]
    try:
        return json.loads(run_gh(argv, runner))
    except json.JSONDecodeError as error:
        raise GhError(0, "gh answered with something that is not JSON") from error


def gh_download(path: str, *, limit: int, runner: Callable[..., Any] = subprocess.run) -> bytes:
    """The body of a GET as bytes (a run log or an artifact zip), an error past `limit` bytes."""
    argv = [*HEAD, _checked(path)]
    try:
        done = runner(argv, capture_output=True, check=False, timeout=TIMEOUT_SECONDS)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise GhError(0, f"gh did not run ({error.__class__.__name__})") from error
    if done.returncode != 0:
        first = (done.stderr.decode("utf-8", "replace").strip().splitlines() or ["gh failed"])[0]
        status = STATUS_RE.search(first)
        raise GhError(int(status.group(1)) if status else 0, first)
    if len(done.stdout) > limit:
        raise GhError(0, f"the download is over {limit} bytes")
    return done.stdout
