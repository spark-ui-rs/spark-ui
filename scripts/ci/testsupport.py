"""Shared test doubles for the repository's script tests (T-000009): a fake `gh` and temporary git repositories.

Test code only: no script imports this module. The tests in `scripts/ci` and `scripts/agent` load it.
"""

from __future__ import annotations

import json
import os
import stat
import subprocess
import tempfile
from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import gitiso


@dataclass(frozen=True)
class Failure:
    """A FakeGh answer that fails with this HTTP status."""

    status: int


class FakeGh:
    """Stands in for `subprocess.run` when `gh_get` runs `gh api`: records each argv, answers by path."""

    def __init__(self, responses: dict[str, Any]) -> None:
        self.responses = responses
        self.calls: list[list[str]] = []

    def __call__(self, argv: list[str], **kwargs: Any) -> subprocess.CompletedProcess:
        assert argv[:4] == ["gh", "api", "-X", "GET"], f"not a GET through gh api: {argv}"
        self.calls.append(list(argv))
        answer = self.responses.get(argv[-1], Failure(404))
        if isinstance(answer, Failure):
            return subprocess.CompletedProcess(argv, 1, "", f"gh: error (HTTP {answer.status})\n")
        return subprocess.CompletedProcess(argv, 0, json.dumps(answer), "")


@dataclass(frozen=True)
class ApiCall:
    """One `gh api` call a FakeGhApi saw: the HTTP method, the path (the last argument) and the stdin text, if any."""

    method: str
    path: str
    stdin: str | None


class FakeGhApi:
    """Stands in for `subprocess.run` when `gh_write` or `gh_get` runs `gh api`: any method, answers by (method, path).

    An answer is JSON, `None` (an empty body), a `Failure`, or a function of the stdin text. An unknown call is a 404.
    """

    def __init__(self, responses: dict[tuple[str, str], Any]) -> None:
        self.responses = responses
        self.calls: list[ApiCall] = []

    def writes(self) -> list[ApiCall]:
        return [call for call in self.calls if call.method != "GET"]

    def __call__(self, argv: list[str], **kwargs: Any) -> subprocess.CompletedProcess:
        assert argv[:2] == ["gh", "api"], f"not gh api: {argv}"
        call = ApiCall(argv[argv.index("-X") + 1], argv[-1], kwargs.get("input"))
        self.calls.append(call)
        answer = self.responses.get((call.method, call.path), Failure(404))
        if callable(answer):
            answer = answer(call.stdin)
        if isinstance(answer, Failure):
            return subprocess.CompletedProcess(argv, 1, "", f"gh: error (HTTP {answer.status})\n")
        return subprocess.CompletedProcess(argv, 0, "" if answer is None else json.dumps(answer), "")


CURL_SCRIPT = (
    '#!/bin/sh\necho "$@" >> "$FAKE_CURL_LOG"\n'
    'while [ $# -gt 0 ]; do [ "$1" = "-o" ] && out="$2"; shift; done\n'
    '[ -n "$FAKE_CURL_FAIL" ] && exit "${FAKE_CURL_EXIT:-22}"\n'
    'if [ -n "$FAKE_CURL_FILE" ]; then cp "$FAKE_CURL_FILE" "$out"; else printf %s "$FAKE_CURL_BODY" > "$out"; fi\n')


class FakeCurl:
    """A `curl` first on PATH: logs each argv, writes the body (a string, or a file to copy) to its `-o` file.

    It fails, with `FAKE_CURL_EXIT` (default 22), while `FAKE_CURL_FAIL` is set in the environment.
    """

    def __init__(self, directory: Path, body: str | Path = "") -> None:
        self.bin = directory / "bin"
        self.bin.mkdir()
        self.log = directory / "curl.log"
        self.body = body
        script = self.bin / "curl"
        script.write_text(CURL_SCRIPT)
        script.chmod(script.stat().st_mode | stat.S_IEXEC)

    def environ(self) -> dict[str, str]:
        body = {"FAKE_CURL_FILE": str(self.body)} if isinstance(self.body, Path) else {"FAKE_CURL_BODY": self.body}
        return {"PATH": f"{self.bin}:{os.environ['PATH']}", "FAKE_CURL_LOG": str(self.log), **body}

    def downloads(self) -> int:
        return len(self.log.read_text().splitlines()) if self.log.exists() else 0

    def argv(self) -> list[str]:
        return self.log.read_text().split()


class Repo:
    """A working repository whose `origin` (and optionally `sync`) is a bare repository beside it.

    Its git runs under `gitiso`: only this repository, an empty HOME beside it, never the caller's repository.
    """

    def __init__(self, directory: Path, home: Path | None = None) -> None:
        self.dir = directory
        self.home = home or directory.parent / "home"

    def git(self, *args: str) -> str:
        done = gitiso.run(self.dir, list(args), self.home, check=True, capture_output=True, text=True)
        return done.stdout.strip()

    def commit(self, files: dict[str, str], message: str) -> str:
        for name, text in files.items():
            target = self.dir / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD")


def bare_repo(path: Path, home: Path) -> Path:
    path.mkdir()
    gitiso.run(path, ["init", "-q", "--bare", "-b", "main"], home, bare=True, check=True, capture_output=True)
    return path


@contextmanager
def temp_git_repo(files: dict[str, str], *, with_sync: bool = False) -> Iterator[Repo]:
    with tempfile.TemporaryDirectory() as root:
        base = Path(root).resolve()
        home = base / "home"
        work = base / "work"
        work.mkdir()
        repo = Repo(work, home)
        repo.git("init", "-q", "-b", "main")
        for key, value in (("user.email", "t@example.invalid"), ("user.name", "t"), ("commit.gpgsign", "false")):
            repo.git("config", key, value)
        repo.commit(files, "seed")
        for name in ("origin", *(("sync",) if with_sync else ())):
            repo.git("remote", "add", name, str(bare_repo(base / f"{name}.git", home)))
            repo.git("push", "-q", name, "main")
        repo.git("fetch", "-q", "origin")
        with gitiso.clean_environ(home):
            yield repo
