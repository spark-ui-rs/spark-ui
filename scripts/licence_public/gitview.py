# SPDX-License-Identifier: MIT OR Apache-2.0
"""Adapter over git: the only module of the licence tool that starts a process.

Reads git objects (never the working tree). Every listing is NUL-delimited (V1), revisions and
object ids are validated before use (V3) and processes get an argument list, never a shell (V7).
"""
from __future__ import annotations

import contextlib
import re
import subprocess
from dataclasses import dataclass
from typing import Iterator, Optional

CHUNK = 1 << 20
HEX40 = re.compile(r"^[0-9a-f]{40}\Z")
LOG_FORMAT = "--format=%H %T %P%x00%s%x00%b"


class GitError(Exception):
    """git failed; the message carries its stderr."""


class InvalidInput(Exception):
    """An argument or a revision the tool refuses to hand to git (exit 2)."""


def decode_path(raw: bytes) -> str:
    return raw.decode("utf-8", "surrogateescape")


def encode_path(text: str) -> bytes:
    return text.encode("utf-8", "surrogateescape")


def check_oid(value: str) -> str:
    if not HEX40.match(value):
        raise InvalidInput("not a 40-hex object id: %r" % value)
    return value


@dataclass(frozen=True)
class TreeEntry:
    mode: str
    type: str
    oid: str
    path: str


@dataclass(frozen=True)
class DiffEntry:
    status: str
    old_mode: str
    new_mode: str
    old_oid: str
    new_oid: str
    path: str
    old_path: Optional[str]
    commit: Optional[str] = None


@dataclass(frozen=True)
class CommitInfo:
    oid: str
    tree: str
    parents: tuple[str, ...]
    subject: str
    body: str


class Batch:
    """One `git cat-file --batch` process; a request is answered completely before the next."""

    def __init__(self, proc: "subprocess.Popen[bytes]") -> None:
        self._proc = proc

    def _request(self, oid: str) -> int:
        check_oid(oid)
        assert self._proc.stdin is not None and self._proc.stdout is not None
        self._proc.stdin.write(oid.encode("ascii") + b"\n")
        self._proc.stdin.flush()
        fields = self._proc.stdout.readline().split()
        if len(fields) != 3:
            raise GitError("object %s is missing" % oid)
        return int(fields[2])

    def chunks(self, oid: str, size: int = CHUNK) -> Iterator[bytes]:
        remaining = self._request(oid)
        out = self._proc.stdout
        assert out is not None
        try:
            while remaining:
                data = out.read(min(size, remaining))
                if not data:
                    raise GitError("object %s is truncated" % oid)
                remaining -= len(data)
                yield data
        finally:
            while remaining:
                data = out.read(min(CHUNK, remaining))
                if not data:
                    break
                remaining -= len(data)
            out.read(1)

    def read(self, oid: str) -> bytes:
        return b"".join(self.chunks(oid))

    def head(self, oid: str, count: int) -> bytes:
        """The first `count` bytes (fewer for a short blob); the rest is skipped."""
        pieces = self.chunks(oid, max(count, 1))
        try:
            return next(pieces, b"")[:count]
        finally:
            pieces.close()


class Repo:
    def __init__(self, path: str) -> None:
        self.path = str(path)

    def _popen(self, args: list[str], stdin: int = subprocess.DEVNULL) -> "subprocess.Popen[bytes]":
        return subprocess.Popen(["git", "-C", self.path] + args, stdin=stdin,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def _call(self, args: list[str], data: Optional[bytes] = None,
              ok: tuple[int, ...] = (0,)) -> tuple[int, bytes]:
        proc = self._popen(args, subprocess.PIPE if data is not None else subprocess.DEVNULL)
        out, err = proc.communicate(data)
        if proc.returncode not in ok:
            raise GitError("git %s: %s" % (args[0], err.decode("utf-8", "replace").strip()))
        return proc.returncode, out

    def output(self, args: list[str], data: Optional[bytes] = None) -> bytes:
        """Run one git command and return its stdout; every argument is the caller's to validate."""
        return self._call(args, data)[1]

    def rev(self, value: str) -> str:
        if value != "HEAD":
            check_oid(value)
        try:
            out = self.output(["rev-parse", "--verify", "--end-of-options", value + "^{commit}"])
        except GitError as error:
            raise InvalidInput("not a commit of this repository: %s" % value) from error
        return out.decode("ascii").strip()

    def is_ancestor(self, ancestor: str, descendant: str) -> bool:
        code, _ = self._call(["merge-base", "--is-ancestor", "--end-of-options",
                              check_oid(ancestor), check_oid(descendant)], ok=(0, 1))
        return code == 0

    def merge_base(self, first: str, second: str) -> Optional[str]:
        code, out = self._call(["merge-base", "--end-of-options", check_oid(first), check_oid(second)], ok=(0, 1))
        return out.decode("ascii").strip() if code == 0 else None

    def ls_tree(self, rev: str) -> list[TreeEntry]:
        out = self.output(["ls-tree", "-r", "-z", "--full-tree", "--end-of-options", check_oid(rev)])
        entries = []
        for record in out.split(b"\0"):
            if not record:
                continue
            meta, _, raw = record.partition(b"\t")
            mode, kind, oid = meta.decode("ascii").split(" ")
            entries.append(TreeEntry(mode, kind, oid, decode_path(raw)))
        return entries

    def read_blob(self, oid: str) -> bytes:
        return self.output(["cat-file", "blob", check_oid(oid)])

    @contextlib.contextmanager
    def batch(self) -> Iterator[Batch]:
        proc = self._popen(["cat-file", "--batch"], subprocess.PIPE)
        try:
            yield Batch(proc)
        finally:
            for stream in (proc.stdin, proc.stdout, proc.stderr):
                if stream is not None:
                    stream.close()
            proc.wait()

    def _walk(self, head: str, exclude: Optional[str], extra: list[str]) -> list[str]:
        args = ["rev-list"] + extra + ["--end-of-options", check_oid(head)]
        if exclude is not None:
            args.append("^" + check_oid(exclude))
        return self.output(args).decode("ascii").split()

    def commits(self, head: str, exclude: Optional[str] = None) -> list[str]:
        """Oldest first."""
        return self._walk(head, exclude, ["--reverse"])

    def objects(self, head: str, exclude: Optional[str] = None) -> list[str]:
        return self._walk(head, exclude, ["--objects", "--no-object-names"])

    def diff_tree(self, old: Optional[str], new: str) -> list[DiffEntry]:
        args = ["diff-tree", "-r", "-M", "-z", "--no-commit-id"]
        args += ["--root", "--end-of-options", check_oid(new)] if old is None else \
            ["--end-of-options", check_oid(old), check_oid(new)]
        tokens = self.output(args).split(b"\0")
        entries, index = [], 0
        while index < len(tokens) and tokens[index].startswith(b":"):
            old_mode, new_mode, old_oid, new_oid, status = tokens[index][1:].decode("ascii").split(" ")
            if status[0] in "RC":
                old_path, path = decode_path(tokens[index + 1]), decode_path(tokens[index + 2])
                index += 3
            else:
                old_path, path = None, decode_path(tokens[index + 1])
                index += 2
            entries.append(DiffEntry(status, old_mode, new_mode, old_oid, new_oid, path, old_path))
        return entries

    def log(self, rev: str) -> list[CommitInfo]:
        tokens = self.output(["log", "-z", LOG_FORMAT, "--end-of-options", check_oid(rev)]).split(b"\0")
        commits = []
        for start in range(0, len(tokens) - 2, 3):
            oid, tree, *parents = tokens[start].decode("ascii").split(" ")
            commits.append(CommitInfo(oid, tree, tuple(p for p in parents if p),
                                      tokens[start + 1].decode("utf-8", "replace"),
                                      tokens[start + 2].decode("utf-8", "replace")))
        return commits
