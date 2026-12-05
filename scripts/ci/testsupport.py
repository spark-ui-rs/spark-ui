"""Shared test doubles for the repository's script tests (T-000009): a fake `gh` and temporary git repositories.

Test code only: no script imports this module. The tests in `scripts/ci` and `scripts/agent` load it.
"""

from __future__ import annotations

import json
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
