"""The Release button: the checks, the draft-publish-verify of a release and the next-preview branch (T-000028)."""

from __future__ import annotations

import sys
from collections.abc import Callable, Mapping
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))

import crates
import gh_write
import maintainers

MAIN_REF = "refs/heads/main"


class ReleaseError(Exception):
    """A release step that failed; the message is the one line printed after `error:`."""


def valid_version(version: str) -> str:
    """`version` itself when it is a preview (`X.Y.Z-preview.N`); the version of every name this run forms."""
    if isinstance(version, str) and crates.PREVIEW.fullmatch(version):
        return version
    stable = isinstance(version, str) and crates.VERSION.fullmatch(version) and "-" not in version
    raise ReleaseError("stable releases are out of scope (T-000028)" if stable else f"{str(version)[:60]!r} is not a preview version (X.Y.Z-preview.N)")


def valid_sha(sha: str) -> str:
    if isinstance(sha, str) and gh_write.SHA_RE.fullmatch(sha):
        return sha
    raise ReleaseError(f"{str(sha)[:60]!r} is not a full lowercase commit id")


def check_ref(ref: str) -> None:
    if ref != MAIN_REF:
        raise ReleaseError(f"the release runs only from {MAIN_REF}")


def guard(ref: str, actor: str, owner: str) -> None:
    check_ref(ref)
    if not (isinstance(actor, str) and isinstance(owner, str) and actor and actor.casefold() == owner.casefold()):
        raise ReleaseError("the triggering actor is not the owner of .github/maintainers.toml")


def run_guard(environ: Mapping[str, str], load_owner: Callable[[str], str]) -> None:
    """The ref first (no record is read for another ref), then the owner of the record at the commit."""
    check_ref(environ.get("GITHUB_REF"))
    sha = valid_sha(environ.get("GITHUB_SHA"))
    try:
        owner = load_owner(sha)
    except maintainers.MaintainersError as error:
        raise ReleaseError(f"cannot read the owner: {str(error).splitlines()[0]}") from error
    guard(environ.get("GITHUB_REF"), environ.get("GITHUB_TRIGGERING_ACTOR"), owner)


BASELINE_LEGS = ("Measure (ubuntu-24.04)", "Measure (macos-15)", "Measure (windows-2025)", "Skia (windows-2025)")


def newest_run(runs: list[dict]) -> dict | None:
    return max(runs, key=lambda candidate: candidate["id"], default=None)


def baseline_state(runs: list[dict], jobs: list[dict]) -> str | None:
    """Why Baseline is not green on the commit (ADR-0039 D1), or None: the newest run and each of its legs succeeded.

    `jobs` are the jobs of the newest run. A skipped leg is not green, though the run may conclude `success`.
    """
    run = newest_run(runs)
    if run is None:
        return "no Baseline run on this commit"
    if run["status"] != "completed":
        return f"Baseline run is {run['status']}"
    if run["conclusion"] != "success":
        return f"Baseline run concluded {run['conclusion']}"
    conclusions = {job["name"]: job["conclusion"] for job in jobs}
    for leg in BASELINE_LEGS:
        if conclusions.get(leg) != "success":
            return f"Baseline job {leg} is {conclusions.get(leg) or 'missing'}"
    return None


class Failure:
    def __init__(self, check: str, state: str) -> None:
        self.check = check
        self.state = state


def failure_line(version: str, sha: str, failure: Failure) -> str:
    return ""


def check(repo, sha, version, *, changelog_text, run=None, gh=None) -> list[Failure]:
    return []
