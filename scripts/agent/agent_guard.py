"""Local guard for agents that act with the Owner's GitHub login (T-000009, ADR-0025, ACCESS-MODEL).

The guard only reads: GitHub through `gh_read.gh_get` (GET) and git only in the repository of the directory it runs
in (local reads, a fetch of `main`, writing its own pre-push hook); inherited `GIT_*` variables other than the SSH /
askpass / TLS-CA ones are ignored. It reads no board, sets nothing and prints no environment value or header.
What the code cannot see (the board's gates, the go-ahead) stays a written rule: docs/governance/agent-rules.md.

Exit codes: 0 proceed, 1 refuse (the reason goes to stderr), 2 wait (`merge-ready` only).
"""

from __future__ import annotations

import argparse
import importlib.util
import os
import re
import subprocess
import sys
from collections.abc import Callable, Mapping
from pathlib import Path
from typing import Any

CI_DIR = Path(__file__).resolve().parents[1] / "ci"
FORK_TRIGGERS = ("pull_request_target", "workflow_run", "issue_comment", "issues")
GOVERNANCE_CHECK = "governance"
GOVERNANCE_FILE = "scripts/ci/governance_check.py"
DEFAULT_REPO = "spark-ui-rs/spark-ui"
SHA_RE = re.compile(r"[0-9A-Fa-f]{40}")
PR_RE = re.compile(r"[0-9]+")
REPO_RE = re.compile(r"[A-Za-z0-9._-]+/[A-Za-z0-9._-]+")
REMOTE_RE = re.compile(r"[A-Za-z0-9._][A-Za-z0-9._-]*")
ADDRESS_RE = re.compile(
    r"(?:https://github\.com/|git@github\.com:|ssh://git@github\.com/)"
    r"(?P<slug>[A-Za-z0-9._-]+/[A-Za-z0-9._-]+?)(?:\.git)?"
)
GIT_KEEP = frozenset({
    "GIT_SSH", "GIT_SSH_COMMAND", "GIT_SSH_VARIANT", "GIT_ASKPASS", "GIT_TERMINAL_PROMPT", "GIT_SSL_CAINFO", "GIT_SSL_CAPATH",
})
FAIL_LINE_MAX = 500
ELLIPSIS = "…"
CONTROL_RE = re.compile(r"[\x00-\x1f\x7f-\x9f\u2028\u2029]")
_URL_SCHEME = r"([A-Za-z][A-Za-z0-9+.-]*://)"
URL_USERINFO_RE = re.compile(_URL_SCHEME + r"""[^\s"]*@""", re.ASCII)
TRAILING_URL_RE = re.compile(_URL_SCHEME + r"""[^\s"]*$""", re.ASCII)
_TRIGGER_LINE = re.compile(r"\b(" + "|".join(FORK_TRIGGERS) + r")\b")
_WORKFLOW_DIRS = (".github/workflows/", ".github/actions/")


def load_ci_module(name: str) -> Any:
    """Load `scripts/ci/<name>.py` by path: the two directories are not packages and never import each other."""
    loaded = sys.modules.get(name)
    if loaded is not None:
        return loaded
    spec = importlib.util.spec_from_file_location(name, CI_DIR / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


maintainers = load_ci_module("maintainers")
gh_read = load_ci_module("gh_read")
GhRunner = Callable[..., Any]


class Refusal(Exception):
    """Exit 1: the message says which read or rule is off."""


class Waiting(Exception):
    """Exit 2: everything else holds and a check run is still running."""


def _fail_line(stderr: str) -> str:
    """The first line of git's stderr, bounded, without control bytes and with every URL's userinfo as `***`."""
    line = stderr.strip().split("\n", 1)[0] or "git failed"
    cut = len(line) > FAIL_LINE_MAX
    line = CONTROL_RE.sub("", line[:FAIL_LINE_MAX])
    line = URL_USERINFO_RE.sub(r"\1***@", line)
    if cut:
        line = TRAILING_URL_RE.sub(r"\1***", line) + ELLIPSIS
    return line


def _git_env(environ: Mapping[str, str] = os.environ) -> dict[str, str]:
    """`environ` without the GIT_* variables outside GIT_KEEP, so git reads the repository of its directory."""
    return {key: value for key, value in environ.items() if not key.startswith("GIT_") or key in GIT_KEEP}


def _run(cwd: str, *args: str) -> subprocess.CompletedProcess[str]:
    """The one place the guard starts git."""
    return subprocess.run(["git", "-C", cwd, *args], capture_output=True, text=True, check=False, env=_git_env())


def _git(cwd: str, *args: str) -> str:
    done = _run(cwd, *args)
    if done.returncode != 0:
        raise Refusal(f"git {args[0]} failed in {cwd}: {_fail_line(done.stderr)}")
    return done.stdout.strip()


def _config(cwd: str, key: str) -> str:
    done = _run(cwd, "config", "--get", key)
    value = done.stdout.strip()
    if not value:
        raise Refusal(f"git config {key} is not set")
    return value


def _slug(url: str, key: str) -> str:
    found = ADDRESS_RE.fullmatch(url)
    if not found:
        raise Refusal(f"git config {key} is not a plain github.com address (no username, token or other host)")
    return found.group("slug")


def _read(gh: GhRunner, path: str, *, paginate: bool = False) -> Any:
    try:
        return gh_read.gh_get(path, paginate=paginate, runner=gh)
    except gh_read.GhError as error:
        raise Refusal(f"read of {path} failed (HTTP {error.status}): {error}") from error


def _owner(cwd: str, remote: str) -> str:
    _git(cwd, "fetch", "--quiet", "--no-tags", remote, "main")
    try:
        source = maintainers.rev_source(f"{remote}/main")
        done = _run(cwd, "cat-file", "blob", source)
        if done.returncode != 0:
            raise Refusal(f"{source}: cannot read the record in {cwd} ({_fail_line(done.stderr)})")
        return maintainers.loads(done.stdout, source).owner
    except maintainers.MaintainersError as error:
        raise Refusal(str(error)) from error


def check_identity(gh: GhRunner, cwd: str) -> str:
    owner = _owner(cwd, "origin")
    login = _field(_read(gh, "user"), "login")
    if login.casefold() != owner.casefold():
        raise Refusal(f"signed in as {login}, but the record names {owner}")
    return f"identity ok: {owner}"


def _field(data: Any, *keys: str) -> Any:
    try:
        for key in keys:
            data = data[key]
    except (KeyError, TypeError, IndexError) as error:
        raise Refusal(f"unexpected answer: no {'.'.join(keys)}") from error
    return data


def checks_state(runs: list[dict[str, Any]]) -> str:
    if not runs:
        return "refused"
    done = [run for run in runs if run.get("status") == "completed"]
    if any(run.get("conclusion") not in ("success", "skipped") for run in done):
        return "refused"
    if len(done) < len(runs):
        return "running"
    return "green" if any(run.get("conclusion") == "success" for run in done) else "refused"


def adds_fork_trigger(files: list[dict[str, Any]]) -> list[str]:
    found = []
    for item in files:
        name = item.get("filename", "")
        if not name.startswith(".github/"):
            continue
        if "patch" not in item:
            if name.startswith(_WORKFLOW_DIRS) and item.get("status") != "removed":
                found.append(f"{name}: no patch to read")
            continue
        for line in item["patch"].splitlines():
            word = _TRIGGER_LINE.search(line) if line.startswith("+") and not line.startswith("+++") else None
            if word:
                found.append(f"{name}: {word.group(1)}")
    return found


def _governance_succeeded(runs: list[dict[str, Any]]) -> bool:
    return any(
        run.get("name") == GOVERNANCE_CHECK and run.get("status") == "completed" and run.get("conclusion") == "success"
        for run in runs
    )


def allow_list_live(repo: str, runs: list[dict[str, Any]], *, cwd: str, gh: GhRunner) -> list[str]:
    """The false ones of L1 - L3 (empty = live); `runs` are the check runs of the PR head."""
    false = []
    if _run(cwd, "cat-file", "-e", f"origin/main:{GOVERNANCE_FILE}").returncode != 0:
        false.append(f"L1: origin/main holds no {GOVERNANCE_FILE}")
    try:
        tip = _git(cwd, "rev-parse", "origin/main")
        tip_runs = _runs(_read(gh, _runs_path(repo, tip), paginate=True))
    except Refusal:
        tip_runs = []
    if not _governance_succeeded(tip_runs):
        false.append(f"L2: the tip of origin/main has no successful {GOVERNANCE_CHECK} check run")
    if not _governance_succeeded(runs):
        false.append(f"L3: the PR head has no successful {GOVERNANCE_CHECK} check run")
    return false


def _runs_path(repo: str, sha: str) -> str:
    return f"repos/{repo}/commits/{sha}/check-runs?per_page=100&filter=latest"


def _runs(pages: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [run for page in pages for run in _field(page, "check_runs")]


def merge_ready(pr: str, head: str, repo: str, gh: GhRunner, cwd: str) -> str:
    if not PR_RE.fullmatch(pr):
        raise Refusal(f"--pr {pr!r} is not a number")
    if not SHA_RE.fullmatch(head):
        raise Refusal("--head is not 40 hexadecimal digits")
    if not REPO_RE.fullmatch(repo):
        raise Refusal(f"--repo {repo!r} is not owner/name")
    head = head.lower()
    public = _slug(_config(cwd, "sparkui.publicUrl"), "sparkui.publicUrl")
    private = _slug(_config(cwd, "sparkui.privateUrl"), "sparkui.privateUrl")
    if repo.casefold() == private.casefold():
        raise Refusal("no PR landing in the private repository: use land-ready")
    if repo.casefold() != public.casefold():
        raise Refusal(f"{repo} is not the recorded public repository")
    owner = _owner(cwd, "origin")
    data = _read(gh, f"repos/{repo}/pulls/{pr}")
    author = _field(data, "user", "login")
    if _field(data, "state") != "open":
        raise Refusal(f"PR {pr} is not open")
    if _field(data, "base", "ref") != "main":
        raise Refusal(f"PR {pr} does not target main")
    if _field(data, "head", "sha").lower() != head:
        raise Refusal(f"PR {pr} head is not {head}")
    if author.casefold() != owner.casefold():
        raise Refusal(f"PR {pr} was opened by {author}, not by the owner {owner}")
    runs = _runs(_read(gh, _runs_path(repo, head), paginate=True))
    state = checks_state(runs)
    if state == "refused":
        raise Refusal(f"GitHub CI on {head} is not green: no run, a run that did not succeed, or only skipped runs")
    triggers = adds_fork_trigger([item for page in _read(gh, f"repos/{repo}/pulls/{pr}/files?per_page=100", paginate=True)
                                  for item in page])
    if triggers:
        false = allow_list_live(repo, runs, cwd=cwd, gh=gh)
        if false:
            raise Refusal("; ".join([*triggers, *false]))
    if state == "running":
        raise Waiting(f"a check run on {head} is still running")
    return head


def _push_address(cwd: str, remote: str) -> tuple[str, str]:
    """The remote's push URL and the recorded private URL; both recorded addresses must be set."""
    if not REMOTE_RE.fullmatch(remote):
        raise Refusal(f"--remote {remote!r} is not a remote name")
    public = _config(cwd, "sparkui.publicUrl")
    private = _config(cwd, "sparkui.privateUrl")
    _slug(public, "sparkui.publicUrl")
    _slug(private, "sparkui.privateUrl")
    url = _git(cwd, "remote", "get-url", "--push", remote)
    if url not in (public, private):
        raise Refusal(f"the push URL of {remote} is neither recorded address")
    return url, private


def access_reads(repo: str, owner: str, gh: GhRunner) -> list[str]:
    """A1 - A7 of ACCESS-MODEL v24: the findings (empty = all pass); an unreadable read is a finding."""
    org, query, findings = repo.split("/")[0], "per_page=100", []

    def check(code: str, path: str, passes: Callable[[Any], bool], expected: str) -> None:
        try:
            data = gh_read.gh_get(path, runner=gh)
        except gh_read.GhError as error:
            findings.append(f"{code}: unreadable (HTTP {error.status}) {path} → a readable answer")
            return
        try:
            ok = passes(data)
        except (KeyError, TypeError, AttributeError):
            ok = False
        if not ok:
            findings.append(f"{code}: {path} is off → {expected}")

    def only_owner(items: list[dict[str, Any]]) -> bool:
        return [item["login"].casefold() for item in items] == [owner.casefold()]

    check("A1", f"repos/{repo}",
          lambda d: d["private"] is True and d["visibility"] == "private" and d["allow_forking"] is False and d["fork"] is False,
          "private, visibility private, forking off, not a fork")
    check("A2", f"repos/{repo}/collaborators?affiliation=all&{query}", only_owner, "the owner only")
    check("A2", f"repos/{repo}/invitations?{query}", lambda d: d == [], "no invitation")
    check("A3", f"repos/{repo}/teams?{query}", lambda d: d == [], "no team")
    check("A4", f"repos/{repo}/keys?{query}", lambda d: d == [], "no deploy key")
    check("A5", f"orgs/{org}", lambda d: isinstance(d, dict), "readable")
    check("A5", f"orgs/{org}/members?{query}", only_owner, "the owner is the only member")
    check("A5", f"orgs/{org}/outside_collaborators?{query}", lambda d: d == [], "no outside collaborator")
    check("A6", f"orgs/{org}/installations?{query}", lambda d: d["total_count"] == 0, "no installation")
    check("A7", f"repos/{repo}/hooks?{query}", lambda d: d == [], "no webhook")
    return findings


def _require_access(cwd: str, remote: str, private_url: str, gh: GhRunner) -> None:
    owner = _owner(cwd, remote)
    findings = access_reads(_slug(private_url, "sparkui.privateUrl"), owner, gh)
    if findings:
        raise Refusal("\n".join(findings))


def target(remote: str, gh: GhRunner, cwd: str) -> str:
    url, private = _push_address(cwd, remote)
    if url == private:
        _require_access(cwd, remote, private, gh)
    return url


def land_ready(remote: str, head: str, merge: str, gh: GhRunner, cwd: str) -> str:
    for name, sha in (("--head", head), ("--merge", merge)):
        if not SHA_RE.fullmatch(sha):
            raise Refusal(f"{name} is not 40 hexadecimal digits")
    head, merge = head.lower(), merge.lower()
    url, private = _push_address(cwd, remote)
    if url != private:
        raise Refusal(f"the push URL of {remote} is not the recorded private address: use merge-ready for a PR")
    _require_access(cwd, remote, private, gh)
    tip = _git(cwd, "ls-remote", remote, "refs/heads/main").split("\t")[0]
    if not SHA_RE.fullmatch(tip):
        raise Refusal(f"{remote} has no main to land on")
    tip = tip.lower()
    if _git(cwd, "rev-list", "--parents", "-n", "1", merge) != f"{merge} {tip} {head}":
        raise Refusal(f"{merge} is not a merge of {head} onto the remote tip {tip}")
    if _git(cwd, "rev-parse", f"{merge}^{{tree}}") != _git(cwd, "rev-parse", f"{head}^{{tree}}"):
        raise Refusal(f"the tree of {merge} differs from the tree of {head}")
    if not _git(cwd, "log", "-1", "--format=%s", merge).endswith(" [skip ci]"):
        raise Refusal(f"the subject of {merge} does not end with ' [skip ci]'")
    return merge


PRE_PUSH_HOOK = """#!/bin/sh
# pre-push guard (T-000009 SC-6, ADR-0025): decides by the address and the ref, runs no repository code.
refuse() {
    echo "pre-push: $*" >&2
    exit 1
}
key() {
    git config --get "$1" || refuse "git config $1 is not set"
}
url=$2
public=$(key sparkui.publicUrl) || exit 1
private=$(key sparkui.privateUrl) || exit 1
seed=$(key sparkui.publicSeed) || exit 1
zeros=0000000000000000000000000000000000000000
case $url in
    "$public") where=public ;;
    "$private") where=private ;;
    *) refuse "$url is neither the public nor the private address" ;;
esac
while read -r lref lsha rref rsha; do
    case $rref in
        refs/tags/*) refuse "tags are not pushed ($rref)" ;;
    esac
    [ "$lsha" != "$zeros" ] || refuse "deleting $rref is not allowed"
    if [ "$where" = public ]; then
        [ "$rref" != refs/heads/main ] || refuse "main of the public repository is not pushed from here"
        [ "$(git rev-list --max-parents=0 "$lsha")" = "$seed" ] \\
            || refuse "$lref is not rooted in sparkui.publicSeed"
        [ "$(git cat-file -t "$lsha:private-only.txt" 2>/dev/null)" != blob ] \\
            || refuse "$lref holds private-only.txt"
    elif [ "$rref" = refs/heads/main ]; then
        [ "$rsha" != "$zeros" ] || refuse "the private repository has no main to land on"
        set -- $(git rev-list --parents -n 1 "$lsha")
        [ $# -eq 3 ] && [ "$2" = "$rsha" ] || refuse "$lref is not a merge of the remote main"
        case $(git log -1 --format=%s "$lsha") in
            *" [skip ci]") ;;
            *) refuse "the merge subject does not end with ' [skip ci]'" ;;
        esac
    fi
done
exit 0
"""


def install_hook(cwd: str) -> str:
    path = Path(cwd) / _git(cwd, "rev-parse", "--git-path", "hooks") / "pre-push"
    if path.exists() and path.read_text() != PRE_PUSH_HOOK:
        raise Refusal(f"{path} is a different pre-push hook: not replaced")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(PRE_PUSH_HOOK)
    path.chmod(0o755)
    return "hook installed"


class _Parser(argparse.ArgumentParser):
    def error(self, message: str) -> None:
        print(f"error: {message}", file=sys.stderr)
        raise SystemExit(1)


def _parser() -> argparse.ArgumentParser:
    parser = _Parser(description="Guard for agents acting with the Owner's login.")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("identity", help="the signed-in login is the record's owner")
    merge = commands.add_parser("merge-ready", help="a public-repository PR may be merged")
    merge.add_argument("--repo", default=DEFAULT_REPO)
    merge.add_argument("--pr", required=True)
    merge.add_argument("--head", required=True)
    land = commands.add_parser("land-ready", help="a local merge may be pushed to main of the private remote")
    land.add_argument("--remote", required=True)
    land.add_argument("--head", required=True)
    land.add_argument("--merge", required=True)
    resolve = commands.add_parser("target", help="print a remote's push URL; the private one passes A1 - A7 first")
    resolve.add_argument("--remote", required=True)
    commands.add_parser("install-hook", help="write the pre-push hook of this repository")
    return parser


def main(argv: list[str] | None = None, *, gh_runner: GhRunner = subprocess.run, cwd: str = ".") -> int:
    try:
        args = _parser().parse_args(argv)
    except SystemExit as stop:
        return int(stop.code or 0)
    try:
        if args.command == "identity":
            print(check_identity(gh_runner, cwd))
        elif args.command == "merge-ready":
            print(merge_ready(args.pr, args.head, args.repo, gh_runner, cwd))
        elif args.command == "land-ready":
            print(land_ready(args.remote, args.head, args.merge, gh_runner, cwd))
        elif args.command == "install-hook":
            print(install_hook(cwd))
        else:
            print(target(args.remote, gh_runner, cwd))
    except Refusal as error:
        print(error, file=sys.stderr)
        return 1
    except Waiting as error:
        print(f"wait: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
