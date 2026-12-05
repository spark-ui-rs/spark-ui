# SPDX-License-Identifier: MIT OR Apache-2.0
"""Throw-away git repositories for the licence tool's tests (test support, not part of the tool).

Trees are written with `git update-index --index-info -z`, so no file with a hostile name is ever
created on disk. Commits are built from plain dictionaries: path -> bytes | Exec | Link | Gitlink.
"""
from __future__ import annotations

import contextlib
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Iterable, Optional, Union


CI = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), os.pardir, "ci"))
if CI not in sys.path:
    sys.path.append(CI)
import gitiso

IDENTITY = {
    "GIT_AUTHOR_NAME": "Test",
    "GIT_AUTHOR_EMAIL": "test@example.invalid",
    "GIT_COMMITTER_NAME": "Test",
    "GIT_COMMITTER_EMAIL": "test@example.invalid",
    "GIT_AUTHOR_DATE": "2026-11-22T00:00:00+0000",
    "GIT_COMMITTER_DATE": "2026-11-22T00:00:00+0000",
}


def as_bytes(value: Union[bytes, str]) -> bytes:
    return value if isinstance(value, bytes) else value.encode("utf-8", "surrogateescape")


class Exec:
    def __init__(self, data: Union[bytes, str]) -> None:
        self.data = as_bytes(data)


class Link:
    def __init__(self, target: Union[bytes, str]) -> None:
        self.target = as_bytes(target)


class Gitlink:
    def __init__(self, oid: str) -> None:
        self.oid = oid


Spec = Union[bytes, str, Exec, Link, Gitlink]


class TestRepo:
    __test__ = False

    def __init__(self, root: str, name: str = "repo") -> None:
        self.path = os.path.join(root, name)
        self._tmp = os.path.join(root, name + ".tmp")
        self._home = os.path.join(root, name + ".home")
        os.makedirs(self.path)
        os.makedirs(self._tmp)
        self.git(["init", "--bare", "-q"])
        self.trees: dict[str, dict[bytes, Spec]] = {}
        self.head: Optional[str] = None
        self._counter = 0

    def git(self, args: list[str], input: Optional[bytes] = None,
            env: Optional[dict[str, str]] = None) -> bytes:
        full = gitiso.isolated_env(Path(self.path), Path(self._home), bare=True)
        full.update(IDENTITY)
        full.update(env or {})
        done = subprocess.run(["git", "-C", self.path] + args, input=input, env=full,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if done.returncode:
            raise RuntimeError("git %s: %s" % (" ".join(args), done.stderr.decode("utf-8", "replace")))
        return done.stdout

    def blob(self, data: Union[bytes, str]) -> str:
        return self.git(["hash-object", "-w", "--stdin"], input=as_bytes(data)).decode().strip()

    def _line(self, path: bytes, spec: Spec) -> bytes:
        if isinstance(spec, Gitlink):
            mode, oid = b"160000", spec.oid.encode()
        elif isinstance(spec, Link):
            mode, oid = b"120000", self.blob(spec.target).encode()
        elif isinstance(spec, Exec):
            mode, oid = b"100755", self.blob(spec.data).encode()
        else:
            mode, oid = b"100644", self.blob(spec).encode()
        return mode + b" " + oid + b"\t" + path + b"\0"

    def write_tree(self, tree: dict[bytes, Spec]) -> str:
        self._counter += 1
        index = os.path.join(self._tmp, "index-%d" % self._counter)
        lines = b"".join(self._line(p, s) for p, s in sorted(tree.items()))
        env = {"GIT_INDEX_FILE": index}
        if lines:
            self.git(["update-index", "-z", "--add", "--index-info"], input=lines, env=env)
        return self.git(["write-tree"], env=env).decode().strip()

    def commit(self, message: str, files: Optional[dict[Union[bytes, str], Spec]] = None,
               remove: Iterable[Union[bytes, str]] = (), parents: Optional[list[str]] = None,
               ref: Optional[str] = None, replace: bool = False) -> str:
        if parents is None:
            parents = [self.head] if self.head else []
        tree: dict[bytes, Spec] = dict(self.trees[parents[0]]) if parents and not replace else {}
        for path in remove:
            tree.pop(as_bytes(path), None)
        for path, spec in (files or {}).items():
            tree[as_bytes(path)] = spec
        args = ["commit-tree", self.write_tree(tree), "-m", message]
        for parent in parents:
            args += ["-p", parent]
        oid = self.git(args).decode().strip()
        self.trees[oid] = tree
        self.head = oid
        if ref:
            self.git(["update-ref", ref, oid])
        return oid

    def tree_oid(self, commit: str) -> str:
        return self.git(["rev-parse", commit + "^{tree}"]).decode().strip()


class RepoTestCase(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.mkdtemp(prefix="licence-test-")
        self.addCleanup(shutil.rmtree, self.tmp, True)
        environ = contextlib.ExitStack()
        self.addCleanup(environ.close)
        environ.enter_context(gitiso.clean_environ(Path(self.tmp, "home")))
        self._names = 0

    def new_repo(self, name: Optional[str] = None) -> TestRepo:
        self._names += 1
        return TestRepo(self.tmp, name or "repo%d" % self._names)
