"""The Release button: the checks, the draft-publish-verify of a release and the next-preview branch (T-000028)."""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))

MAIN_REF = "refs/heads/main"


class ReleaseError(Exception):
    """A release step that failed; the message is the one line printed after `error:`."""


def valid_version(version: str) -> str:
    return version


def valid_sha(sha: str) -> str:
    return sha


def guard(ref: str, actor: str, owner: str) -> None:
    return None


def run_guard(environ, load_owner) -> None:
    return None
