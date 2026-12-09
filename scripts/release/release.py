"""The Release button: the checks, the draft-publish-verify of a release and the next-preview branch (T-000028)."""

from __future__ import annotations

import os
import re
import subprocess
import sys
from collections.abc import Callable, Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))

import changelog
import crates
import gh_read
import gh_write
import maintainers

MAIN_REF = "refs/heads/main"
CRATES = ROOT / "scripts" / "release" / "crates.py"
API_GATE = ROOT / "scripts" / "api-gate" / "semver_checks.py"
TOKEN_NAMES = ("GH_TOKEN", "GITHUB_TOKEN")
SET_VERSION = ROOT / "scripts" / "release" / "set-version.sh"
BUMPED_FILES = frozenset({"Cargo.toml", "Cargo.lock"})
BOT = ["-c", "user.name=github-actions[bot]", "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com"]
SCRIPT_TIMEOUT_SECONDS = 3000
COMMANDS = ("guard", "check", "publish", "bump")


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


@dataclass(frozen=True)
class Failure:
    """One rule the release does not meet: the check that failed and its state, each one line."""

    check: str
    state: str


def failure_line(version: str, sha: str, failure: Failure) -> str:
    return f"release {version} of {sha}: {failure.check} \u2014 {failure.state}"


def first_line(text: str, fallback: str) -> str:
    return (text.strip().splitlines() or [fallback])[0]


def local_env() -> dict[str, str]:
    """The environment of a local script: the run's tokens stay out of it (SC3, SC14)."""
    return {name: value for name, value in os.environ.items() if name not in TOKEN_NAMES}


def run_script(run: Callable[..., Any], script: Path, *arguments: str) -> tuple[int, str, str]:
    argv = [sys.executable, str(script), *arguments]
    try:
        done = run(argv, capture_output=True, text=True, check=False, cwd=ROOT, env=local_env(), timeout=SCRIPT_TIMEOUT_SECONDS)
    except (OSError, subprocess.TimeoutExpired) as error:
        return -1, "", f"{script.name} did not run ({error.__class__.__name__})"
    return done.returncode, done.stdout, done.stderr


def tag_ref(repo: str, tag: str, gh: Callable[..., Any]) -> dict | None:
    """The ref `refs/tags/<tag>`, or None when it is absent (404); any other error fails closed."""
    try:
        return gh_read.gh_get(f"repos/{repo}/git/ref/tags/{tag}", runner=gh)
    except gh_read.GhError as error:
        if error.status == 404:
            return None
        raise


def releases_named(repo: str, tag: str, gh: Callable[..., Any]) -> list[dict]:
    pages = gh_read.gh_get(f"repos/{repo}/releases?per_page=100", paginate=True, runner=gh)
    return [release for page in pages for release in page if release.get("tag_name") == tag]


def baseline_failure(repo: str, sha: str, gh: Callable[..., Any]) -> Failure | None:
    try:
        runs = gh_read.gh_get(f"repos/{repo}/actions/workflows/baseline.yml/runs?head_sha={sha}&per_page=100", runner=gh)
        runs = [run for run in runs["workflow_runs"] if run.get("head_sha") == sha]
        newest = newest_run(runs)
        jobs = []
        if newest is not None and newest["status"] == "completed" and newest["conclusion"] == "success":
            jobs = gh_read.gh_get(f"repos/{repo}/actions/runs/{newest['id']}/jobs?per_page=100", runner=gh)["jobs"]
    except (gh_read.GhError, KeyError, TypeError) as error:
        return Failure("Baseline", first_line(str(error), "unreadable"))
    state = baseline_state(runs, jobs)
    return Failure("Baseline", state) if state else None


def script_failure(run: Callable[..., Any], script: Path, *arguments: str) -> Failure | None:
    code, _, err = run_script(run, script, *arguments)
    if code == 0:
        return None
    return Failure(f"{script.name} {' '.join(arguments)}".strip(), first_line(err, f"exit {code}"))


def api_gate_failure(run: Callable[..., Any]) -> Failure | None:
    """`semver_checks.py` with no `--baseline-rev`: it compares nothing for a preview (ADR-0039 D4), and says so."""
    code, out, _ = run_script(run, API_GATE)
    if out.strip():
        print(out.strip())
    if code == 0:
        return None
    return Failure("API gate: breaking change" if code == 1 else "API gate: error", f"{API_GATE.name} exit {code}")


def check(repo: str, sha: str, version: str, *, changelog_text: str, run: Callable[..., Any] = subprocess.run, gh: Callable[..., Any] = subprocess.run) -> list[Failure]:
    """Every rule of the release that is not met, in a fixed order; the check writes nothing."""
    valid_sha(sha)
    failures: list[Failure | None] = []
    try:
        tag = f"v{valid_version(version)}"
    except ReleaseError as error:
        tag = None
        failures.append(Failure("version", str(error)))
    failures += [
        baseline_failure(repo, sha, gh),
        script_failure(run, CRATES, "check"),
        script_failure(run, CRATES, "readme", "--check"),
        api_gate_failure(run),
    ]
    if tag is not None:
        failures += changelog_and_name_failures(repo, version, tag, changelog_text, gh)
    return [failure for failure in failures if failure is not None]


def changelog_and_name_failures(repo: str, version: str, tag: str, changelog_text: str, gh: Callable[..., Any]) -> list[Failure | None]:
    failures: list[Failure | None] = []
    try:
        changelog.section(changelog_text, version)
    except changelog.ChangelogError as error:
        failures.append(Failure("CHANGELOG", str(error)))
    try:
        if tag_ref(repo, tag, gh) is not None:
            failures.append(Failure("tag", f"{tag} already exists"))
    except gh_read.GhError as error:
        failures.append(Failure("tag", first_line(str(error), "unreadable")))
    try:
        for existing in releases_named(repo, tag, gh):
            failures.append(Failure("release", f"a {'draft ' if existing.get('draft') else ''}release {tag} already exists"))
    except (gh_read.GhError, TypeError) as error:
        failures.append(Failure("release", first_line(str(error), "unreadable")))
    return failures


def publish(repo: str, sha: str, version: str, *, changelog_text: str, gh: Callable[..., Any] = subprocess.run) -> None:
    """Draft, publish and verify the release of `version` on `sha`; on a failure, undo what this run made (SC10).

    The token of this job can write, so it sees the drafts the `check` job could not: absence is read again first.
    """
    valid_sha(sha)
    tag = f"v{valid_version(version)}"
    try:
        body = changelog.section(changelog_text, version)
    except changelog.ChangelogError as error:
        raise ReleaseError(f"publish: {error}") from error
    try:
        taken = tag_ref(repo, tag, gh) is not None or bool(releases_named(repo, tag, gh))
    except gh_read.GhError as error:
        raise ReleaseError(f"publish: absence of {tag}: {first_line(str(error), 'unreadable')}") from error
    if taken:
        raise ReleaseError(f"publish: the tag or a release {tag} already exists")
    release_id = None
    step = "draft"
    try:
        release_id = gh_write.create_draft_release(repo, tag=tag, sha=sha, body=body, runner=gh)
        step = "publish"
        gh_write.publish_release(repo, release_id, runner=gh)
        step = "verify"
        ref = tag_ref(repo, tag, gh)
        if ref is None or ref.get("object", {}).get("sha") != sha or ref["object"].get("type") != "commit":
            raise ReleaseError(f"publish: verify: {tag} is not a lightweight tag on {sha}")
    except (gh_read.GhError, ReleaseError) as error:
        reason = str(error) if isinstance(error, ReleaseError) else f"publish: {step}: {first_line(str(error), 'failed')}"
        raise ReleaseError("; ".join([reason, *undo(repo, sha, tag, release_id, gh)])) from error


def undo(repo: str, sha: str, tag: str, release_id: int | None, gh: Callable[..., Any]) -> list[str]:
    """Delete the release this run drafted (by id), and the tag only if it is on `sha` now; what could not be undone.

    The tag was absent at the re-read, so one on `sha` now was made by this run's publish. Without a draft
    nothing of this run exists, and nothing is read or deleted.
    """
    if release_id is None:
        return []
    left = []
    try:
        gh_write.delete_release(repo, release_id, runner=gh)
    except gh_read.GhError as error:
        left.append(f"undo the release {release_id}: {first_line(str(error), 'failed')}")
    try:
        ref = tag_ref(repo, tag, gh)
        if ref is not None and ref.get("object", {}).get("sha") == sha:
            gh_write.delete_tag_ref(repo, tag, runner=gh)
    except gh_read.GhError as error:
        left.append(f"undo the tag {tag}: {first_line(str(error), 'failed')}")
    return left


def bump(sha: str, version: str, *, environ: Mapping[str, str], run: Callable[..., Any] = subprocess.run, summary: Path | None = None, cwd: Path = ROOT) -> None:
    """Commit the next preview on `sha` and push it to `release/bump-<next>`; no pull request, never main (SC11).

    Only the push gets the token, through the `gh` credential helper of one command: nothing reaches `.git/config`.
    """
    valid_sha(sha)
    following = crates.next_preview(valid_version(version))
    branch = f"release/bump-{following}"
    plain = {name: value for name, value in environ.items() if name not in TOKEN_NAMES}

    def step(name: str, argv: list[str], env: Mapping[str, str] = plain) -> str:
        try:
            done = run(argv, capture_output=True, text=True, check=False, cwd=cwd, env=dict(env), timeout=SCRIPT_TIMEOUT_SECONDS)
        except (OSError, subprocess.TimeoutExpired) as error:
            raise ReleaseError(f"bump: {name}: did not run ({error.__class__.__name__})") from error
        if done.returncode != 0:
            raise ReleaseError(f"bump: {name}: {first_line(done.stderr, f'exit {done.returncode}')}")
        return done.stdout

    if step("head", ["git", "rev-parse", "HEAD"]).strip() != sha:
        raise ReleaseError(f"bump: head: the checkout is not {sha}")
    step("set-version", [str(SET_VERSION), following])
    changed = [line for line in step("changed files", ["git", "status", "--porcelain"]).splitlines() if line]
    if not changed or any(line[:2].strip() != "M" or line[3:] not in BUMPED_FILES for line in changed):
        raise ReleaseError(f"bump: changed files: expected only {' and '.join(sorted(BUMPED_FILES))}, found {len(changed)} change(s)")
    unchanged = sorted(BUMPED_FILES - {line[3:] for line in changed})
    if unchanged:
        raise ReleaseError(f"bump: changed files: {' and '.join(unchanged)} did not change; the bump commits {' and '.join(sorted(BUMPED_FILES))} together")
    step("add", ["git", "add", "-u"])
    message = f"chore(release): raise the workspace to {following}"
    step("commit", ["git", *BOT, "commit", "-m", message])
    bumped = step("commit id", ["git", "rev-parse", "HEAD"]).strip()
    if "GH_TOKEN" not in environ:
        raise ReleaseError("bump: push: no GH_TOKEN")
    push = ["git", "-c", "credential.helper=", "-c", "credential.helper=!gh auth git-credential", "push", "origin", f"HEAD:refs/heads/{branch}"]
    step("push", push, {**plain, "GH_TOKEN": environ["GH_TOKEN"], "GIT_TERMINAL_PROMPT": "0"})
    if summary is not None:
        with summary.open("a", encoding="utf-8") as file:
            file.write(f"Pushed `{branch}` at `{bumped}`. Open its pull request:\n\n    gh pr create --head {branch} --base main --title \"{message}\"\n")


CHANGELOG = ROOT / "CHANGELOG.md"
REPO_RE = re.compile(r"(?!\.+/)[A-Za-z0-9._-]+/(?!\.+$)[A-Za-z0-9._-]+")
USAGE = "usage: release.py guard | check | publish | bump"


def repository(environ: Mapping[str, str]) -> str:
    repo = environ.get("GITHUB_REPOSITORY")
    if not (isinstance(repo, str) and REPO_RE.fullmatch(repo)):
        raise ReleaseError("GITHUB_REPOSITORY is not owner/name")
    return repo


def workspace_version(run: Callable[..., Any]) -> str:
    code, out, err = run_script(run, CRATES, "version")
    if code != 0 or not out.strip():
        raise ReleaseError(f"check: version: {first_line(err, f'exit {code}')}")
    return out.strip()


def run_check(environ: Mapping[str, str], run: Callable[..., Any], gh: Callable[..., Any]) -> int:
    repo, sha = repository(environ), valid_sha(environ.get("GITHUB_SHA"))
    version = workspace_version(run)
    failures = check(repo, sha, version, changelog_text=CHANGELOG.read_text(encoding="utf-8"), run=run, gh=gh)
    for failure in failures:
        print(failure_line(version, sha, failure))
    if failures:
        return 1
    output = environ.get("GITHUB_OUTPUT")
    if not output:
        raise ReleaseError("check: GITHUB_OUTPUT is not set")
    with open(output, "a", encoding="utf-8") as handle:
        handle.write(f"version={version}\n")
    return 0


def main(argv: list[str], environ: Mapping[str, str] | None = None, *, run: Callable[..., Any] = subprocess.run, gh: Callable[..., Any] = subprocess.run, load_owner: Callable[[str], str] | None = None) -> int:
    environ = os.environ if environ is None else environ
    if len(argv) != 1 or argv[0] not in COMMANDS:
        print(USAGE, file=sys.stderr)
        return 2
    command = argv[0]
    try:
        if command == "guard":
            run_guard(environ, load_owner or (lambda sha: maintainers.load_rev(sha, ROOT).owner))
        elif command == "check":
            return run_check(environ, run, gh)
        elif command == "publish":
            version = valid_version(environ.get("RELEASE_VERSION"))
            publish(repository(environ), valid_sha(environ.get("GITHUB_SHA")), version, changelog_text=CHANGELOG.read_text(encoding="utf-8"), gh=gh)
        else:
            summary = environ.get("GITHUB_STEP_SUMMARY")
            bump(valid_sha(environ.get("GITHUB_SHA")), valid_version(environ.get("RELEASE_VERSION")), environ=environ, run=run, summary=Path(summary) if summary else None)
    except ReleaseError as error:
        print(f"error: {first_line(str(error), 'failed')}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
