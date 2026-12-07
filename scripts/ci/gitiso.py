"""Isolation for every test that runs git (BUG-1): a fixture's git reaches its own repository and nothing else.

Each call builds the environment from scratch: no inherited GIT_* variable, an empty HOME, no global or system config,
and an explicit GIT_DIR and GIT_WORK_TREE. It refuses a repository that is, or shares a common directory with, the
caller's own (the repository GIT_DIR or GIT_WORK_TREE names, the one the process stands in, or the one holding this
module), so a fixture can never write there.

Test code, and `clippy_gate.py` for its read-only git (`read`): no other script imports this module.
Python 3.9 or later.
"""

from __future__ import annotations

import contextlib
import hashlib
import os
import subprocess
from collections.abc import Iterable, Iterator
from pathlib import Path
from typing import Any, NamedTuple
from unittest import mock

GIT_FILE_PREFIX = "gitdir:"
TOOLCHAIN_HOMES = {"RUSTUP_HOME": ".rustup", "CARGO_HOME": ".cargo"}


class UnsafeRepo(RuntimeError):
    """A fixture was pointed at the caller's own repository."""


class NotReadOnly(RuntimeError):
    """`read` was given a git invocation that could write."""


READ_ONLY_COMMANDS = frozenset(
    {"archive", "cat-file", "diff-tree", "log", "ls-files", "ls-tree", "merge-base", "rev-list", "rev-parse", "show"}
)
CONFIG_OPTION = "-c"
WRITING_LONG_OPTIONS = ("--output", "--remote", "--exec")
MIN_OPTION_ABBREVIATION = 3  # "--o": git takes any unambiguous prefix of a long option, dashes included


def _common_dir(git_dir: Path) -> Path:
    pointer = git_dir / "commondir"
    return (git_dir / pointer.read_text().strip()).resolve() if pointer.is_file() else git_dir


def _git_dir(directory: Path) -> Path:
    """The git directory of a working directory or of a bare repository, resolved without starting git."""
    dot_git = directory / ".git"
    if dot_git.is_file():
        return (directory / dot_git.read_text().strip().removeprefix(GIT_FILE_PREFIX).strip()).resolve()
    if dot_git.is_dir() or not ((directory / "HEAD").is_file() and (directory / "objects").is_dir()):
        return dot_git.resolve()
    return directory.resolve()


def _enclosing_root(start: Path) -> Path | None:
    """The working directory of the repository `start` stands in, or None outside every repository."""
    return next((directory for directory in (start, *start.parents) if (directory / ".git").exists()), None)


def _caller_work_trees() -> set[Path]:
    """The working directories of the repositories the caller stands in or names: the current directory's, the one
    holding this module and GIT_WORK_TREE."""
    found = {root for start in (Path.cwd(), Path(__file__).parent) if (root := _enclosing_root(start.resolve()))}
    if work_tree := os.environ.get("GIT_WORK_TREE"):
        found.add(Path(work_tree).resolve())
    return found


def caller_dirs() -> set[Path]:
    """The git directories and common directories of every repository the caller stands in or names.

    That is the repository of the current directory, the one holding this module, and the ones GIT_DIR,
    GIT_COMMON_DIR and GIT_WORK_TREE name.
    """
    named = [os.environ.get("GIT_DIR"), os.environ.get("GIT_COMMON_DIR")]
    found = {Path(value).resolve() for value in named if value}
    found.update(_git_dir(root) for root in _caller_work_trees())
    return found | {_common_dir(path) for path in found}


def _reached(path: Path, roots: Iterable[Path]) -> Path | None:
    """The first of `roots` that `path` or one of its parents is.

    Directories are compared by device and inode, so neither letter case nor a symlink hides a root.
    """
    for candidate in (path, *path.parents):
        try:
            found = candidate.stat()
        except OSError:
            continue
        for root in roots:
            with contextlib.suppress(OSError):
                if os.path.samestat(found, root.stat()):
                    return root
    return None


def _scrubbed_env(home: Path) -> dict[str, str]:
    """The process environment without GIT_*, with an empty HOME and no global or system git config."""
    home.mkdir(parents=True, exist_ok=True)
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    env.update(HOME=str(home), XDG_CONFIG_HOME=str(home), GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
    return env


def isolated_env(directory: Path, home: Path, *, bare: bool = False) -> dict[str, str]:
    """The environment for git on `directory` (a working directory, or a bare repository with `bare`)."""
    git_dir = directory.resolve() if bare else _git_dir(directory)
    callers = caller_dirs()
    if reached := _reached(git_dir, callers) or _reached(_common_dir(git_dir), callers):
        raise UnsafeRepo(f"{directory} is the caller's repository ({reached}): a fixture must not run git there")
    if root := _reached(directory.resolve(), _caller_work_trees()):
        raise UnsafeRepo(f"{directory} is inside the caller's work tree ({root}): a fixture must not run git there")
    env = _scrubbed_env(home)
    env["GIT_DIR"] = str(git_dir)
    if not bare:
        env["GIT_WORK_TREE"] = str(directory.resolve())
    return env


def run(directory: Path, args: list[str], home: Path, *, bare: bool = False, **kwargs: Any) -> subprocess.CompletedProcess:
    """`git -C directory args` under isolated_env; keyword arguments go to subprocess.run."""
    return subprocess.run(["git", "-C", str(directory), *args], env=isolated_env(directory, home, bare=bare), **kwargs)


def _can_write(argument: str) -> bool:
    """Whether a git argument after the subcommand can name a file or a program to write or run."""
    if argument.startswith("--"):
        name = argument.partition("=")[0]
        return len(name) >= MIN_OPTION_ABBREVIATION and any(option.startswith(name) for option in WRITING_LONG_OPTIONS)
    return argument.startswith("-") and "o" in argument


def _check_read_args(args: list[str]) -> None:
    """Raise NotReadOnly unless `args` are `-c key=value` pairs, a read-only subcommand and arguments that cannot write.

    Every argument after the subcommand is checked, the ones after a bare `--` and a value that follows an option too.
    """
    position = 0
    while position < len(args) and args[position].startswith("-"):
        pair = args[position : position + 2]
        if pair[0] != CONFIG_OPTION or len(pair) < 2 or "=" not in pair[1]:
            raise NotReadOnly(f"{' '.join(pair)!r} before the subcommand: only `-c key=value` is allowed")
        position += 2
    command = args[position] if position < len(args) else ""
    if command not in READ_ONLY_COMMANDS:
        raise NotReadOnly(f"{command!r} is not a read-only git command")
    for argument in args[position + 1 :]:
        if _can_write(argument):
            raise NotReadOnly(f"{argument!r} could write: refused")


def read(directory: Path, args: list[str], home: Path, **kwargs: Any) -> subprocess.CompletedProcess:
    """`git -C directory args` for a repository that may be the caller's own: read-only git only, else NotReadOnly."""
    _check_read_args(args)
    git_dir = _git_dir(directory)
    env = _scrubbed_env(home)
    env.update(GIT_DIR=str(git_dir), GIT_OPTIONAL_LOCKS="0", GIT_PAGER="cat")
    if git_dir != directory.resolve():
        env["GIT_WORK_TREE"] = str(directory.resolve())
    return subprocess.run(["git", "-C", str(directory), *args], env=env, **kwargs)


def _toolchain_env() -> dict[str, str]:
    """RUSTUP_HOME and CARGO_HOME as the real HOME resolves them, so the empty HOME does not hide the toolchain."""
    found = {}
    for name, default in TOOLCHAIN_HOMES.items():
        if not os.environ.get(name) and (directory := Path.home() / default).is_dir():
            found[name] = str(directory)
    return found


@contextlib.contextmanager
def clean_environ(home: Path, *, read_only: bool = False) -> Iterator[None]:
    """The process's own environment without GIT_* and with an empty HOME, for code under test that starts git itself.

    The real rustup and cargo homes stay reachable. With `read_only`, git also takes no optional lock, so it does not
    refresh the index of a repository it only reads.
    """
    env = {**_toolchain_env(), **_scrubbed_env(home)}
    if read_only:
        env["GIT_OPTIONAL_LOCKS"] = "0"
    with mock.patch.dict(os.environ, env, clear=True):
        yield


class Decoy(NamedTuple):
    work: Path
    git_dir: Path
    linked: Path


def make_decoy(root: Path) -> Decoy:
    """A repository with one commit and a linked worktree, standing for the caller's own repository."""
    home = root / "decoy-home"
    work = root / "decoy"
    linked = root / "decoy-linked"
    work.mkdir()

    def git(*args: str) -> None:
        run(work, list(args), home, check=True, capture_output=True)

    git("init", "-q", "-b", "main")
    (work / "keep.txt").write_text("keep\n")
    git("add", "-A")
    git("-c", "user.name=decoy", "-c", "user.email=decoy@example.invalid", "commit", "-q", "-m", "decoy")
    git("worktree", "add", "-q", "-b", "linked", str(linked))
    return Decoy(work, work / ".git", linked)


def fingerprint(*roots: Path) -> dict[str, str]:
    """Every file under each root with its digest, keyed `<root index>/<relative path>`.

    A decoy's proof passes its working tree and linked worktree: a write of any kind (file, config, index, ref,
    object) shows.
    """
    return {
        f"{index}/{path.relative_to(root)}": hashlib.sha256(path.read_bytes()).hexdigest()
        for index, root in enumerate(roots)
        for path in sorted(root.rglob("*"))
        if path.is_file()
    }
