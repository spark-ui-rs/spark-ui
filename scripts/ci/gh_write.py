"""The closed set of GitHub writes a release makes (T-000028, ADR-0038), the write twin of `gh_read`.

Four calls exist: create a draft release, publish it, delete it, delete a tag ref. Each builds its own argv
(`gh api -X <METHOD> [--input -] <path>`) and the path must fit one of four fixed shapes, so no other endpoint
can be reached: no pull request, merge, branch or ref other than a `v` tag. A request body goes on stdin as
JSON, never as a `-F` field (a field value starting with `@` would make `gh` read that file into the release).
"""

from __future__ import annotations

import json
import re
import subprocess
from collections.abc import Callable
from typing import Any

from gh_read import STATUS_RE, GhError

TIMEOUT_SECONDS = 60
SHA_RE = re.compile(r"[0-9a-f]{40}")
TAG_RE = re.compile(r"v[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*")
_SEGMENT = r"(?!\.+(?:/|$))[A-Za-z0-9._-]+"
_RELEASES = rf"repos/{_SEGMENT}/{_SEGMENT}/releases"
WRITES = (
    ("POST", re.compile(_RELEASES)),
    ("PATCH", re.compile(rf"{_RELEASES}/[1-9][0-9]*")),
    ("DELETE", re.compile(rf"{_RELEASES}/[1-9][0-9]*")),
    ("DELETE", re.compile(rf"repos/{_SEGMENT}/{_SEGMENT}/git/refs/tags/{TAG_RE.pattern}")),
)


def checked(method: str, path: str) -> str:
    if not any(method == allowed and shape.fullmatch(path) for allowed, shape in WRITES):
        raise GhError(0, f"write refused: {method} {path!r} is not one of the four release writes")
    return path


def _send(method: str, path: str, payload: dict[str, Any] | None, runner: Callable[..., Any]) -> str:
    argv = ["gh", "api", "-X", method, *(["--input", "-"] if payload is not None else []), checked(method, path)]
    stdin = {"stdin": subprocess.DEVNULL} if payload is None else {"input": json.dumps(payload)}
    try:
        done = runner(argv, **stdin, capture_output=True, text=True, check=False, timeout=TIMEOUT_SECONDS)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise GhError(0, f"gh did not run ({error.__class__.__name__})") from error
    if done.returncode != 0:
        first = (done.stderr.strip().splitlines() or ["gh failed"])[0]
        status = STATUS_RE.search(first)
        raise GhError(int(status.group(1)) if status else 0, first)
    return done.stdout


def _release_path(repo: str, release_id: int) -> str:
    if type(release_id) is not int:
        raise GhError(0, f"write refused: release id {release_id!r} is not an integer")
    return f"repos/{repo}/releases/{release_id}"


def create_draft_release(repo: str, *, tag: str, sha: str, body: str, runner: Callable[..., Any] = subprocess.run) -> int:
    """POST a draft prerelease of `tag` on `sha` with `body`; returns the release id."""
    if not (TAG_RE.fullmatch(tag) and SHA_RE.fullmatch(sha) and isinstance(body, str)):
        raise GhError(0, "write refused: the tag, the commit or the body is malformed")
    payload = {"tag_name": tag, "target_commitish": sha, "name": tag, "body": body, "prerelease": True, "draft": True, "make_latest": "false"}
    try:
        release_id = json.loads(_send("POST", f"repos/{repo}/releases", payload, runner)).get("id")
    except (json.JSONDecodeError, AttributeError) as error:
        raise GhError(0, "gh answered with something that is not a release") from error
    if type(release_id) is not int or release_id < 1:
        raise GhError(0, "gh answered with a release that has no id")
    return release_id


def publish_release(repo: str, release_id: int, *, runner: Callable[..., Any] = subprocess.run) -> None:
    _send("PATCH", _release_path(repo, release_id), {"draft": False}, runner)


def delete_release(repo: str, release_id: int, *, runner: Callable[..., Any] = subprocess.run) -> None:
    _send("DELETE", _release_path(repo, release_id), None, runner)


def delete_tag_ref(repo: str, tag: str, *, runner: Callable[..., Any] = subprocess.run) -> None:
    _send("DELETE", f"repos/{repo}/git/refs/tags/{tag}", None, runner)
