# SPDX-License-Identifier: MIT OR Apache-2.0
"""A small public repository shaped like the published tree, for the public check's tests (test support)."""
from __future__ import annotations

import hashlib
import io
import json
from dataclasses import dataclass, field
from typing import Any, Optional, Sequence, Union

import check
import gitview
import rules
from testrepo import RepoTestCase, TestRepo

Bytes = Union[bytes, str]
MS_PL = "Ms" + "-PL"
MARKER = ("// This source is subject to the Microsoft" " Public License (" + MS_PL + ")\n").encode()
LICENCES = ("OFL-1.1", "Apache-2.0", "MIT", "CC-BY-4.0", "Bitstream-Vera")
FILES: dict[str, Bytes] = {"LICENSE": b"MIT licence text\n", "NOTICE.md": b"Third-party notices\n",
                           "src/lib.rs": b"pub fn a() {}\n", "README.md": b"readme\n"}


@dataclass
class Font:
    path: str
    data: bytes
    licence: str = "MIT"
    notice: str = "NOTICE.md"
    attribution: str = ""


@dataclass
class Public:
    case: RepoTestCase
    repo: TestRepo
    root: str
    records: dict[str, Any] = field(default_factory=dict)

    @property
    def git(self) -> gitview.Repo:
        return gitview.Repo(self.repo.path)

    def commit(self, message: str, files: Optional[dict[Bytes, Any]] = None, remove: Sequence[Bytes] = (),
               parents: Optional[list[str]] = None) -> str:
        return self.repo.commit(message, files, remove, parents)

    def with_records(self, change: Any, parent: Optional[str] = None) -> str:
        """A commit on `parent` (default the root) with the records edited by `change(dict)`."""
        parent = parent or self.root
        data = json.loads(self.repo.trees[parent][check.RECORDS.encode()])
        change(data)
        return self.commit("edit records", {check.RECORDS: json.dumps(data, indent=1).encode()}, parents=[parent])

    def check(self, *argv: str) -> tuple[int, str]:
        out = io.StringIO()
        return check.main(list(argv), self.git, out), out.getvalue()


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def records_for(files: dict[str, Bytes], fonts: Sequence[Font] = (), mentions: Sequence[str] = ()) -> dict[str, Any]:
    notices = [{"path": path, "sha256": sha256(data if isinstance(data, bytes) else data.encode())}
               for path, data in sorted(files.items()) if rules.NOTICE_NAME.match(path.rsplit("/", 1)[-1])]
    return {"font_licences": list(LICENCES),
            "fonts": [{"path": f.path, "sha256": sha256(f.data), "licence": f.licence, "notice": f.notice,
                       "attribution": f.attribution} for f in fonts],
            "notices": notices,
            "ms_pl_mentions": [{"path": path, "reason": "test data names the licence marker"} for path in mentions]}


def build_public(case: RepoTestCase, files: Optional[dict[str, Bytes]] = None, fonts: Sequence[Font] = (),
                 mentions: Sequence[str] = (), records: Optional[Bytes] = None) -> Public:
    tree: dict[str, Bytes] = dict(FILES if files is None else files)
    for font in fonts:
        tree[font.path] = font.data
    data = records if records is not None else json.dumps(records_for(tree, fonts, mentions), indent=1)
    tree[check.RECORDS] = data
    repo = case.new_repo()
    root = repo.commit("public root", dict(tree))
    return Public(case, repo, root)
