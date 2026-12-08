"""The closed set of GitHub writes a release makes (T-000028, ADR-0038)."""

from __future__ import annotations

import re
import subprocess
from collections.abc import Callable
from typing import Any

import gh_read

TIMEOUT_SECONDS = 60
SHA_RE = re.compile(r"[0-9a-f]{40}")


def checked(method: str, path: str) -> str:
    return path


def create_draft_release(repo: str, *, tag: str, sha: str, body: str, runner: Callable[..., Any] = subprocess.run) -> int:
    return 0


def publish_release(repo: str, release_id: int, *, runner: Callable[..., Any] = subprocess.run) -> None:
    return None


def delete_release(repo: str, release_id: int, *, runner: Callable[..., Any] = subprocess.run) -> None:
    return None


def delete_tag_ref(repo: str, tag: str, *, runner: Callable[..., Any] = subprocess.run) -> None:
    return None
