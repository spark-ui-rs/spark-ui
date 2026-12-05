"""Tests of test_gaps.read_project against a repository that stands for the caller's own."""

import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
for directory in (HERE, HERE.parent / "ci"):
    if str(directory) not in sys.path:
        sys.path.append(str(directory))

import gitiso
import test_gaps


class ReadProjectTest(unittest.TestCase):
    def test_bug1_read_project_leaves_a_decoy_unchanged(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        base = Path(tmp.name).resolve()
        decoy = gitiso.make_decoy(base)
        (decoy.work / "proj").mkdir()
        (decoy.work / "proj" / "A.cs").write_text("class A {}\n")
        gitiso.run(decoy.work, ["add", "-A"], base / "home", check=True)
        identity = ["-c", "user.name=decoy", "-c", "user.email=decoy@example.invalid"]
        gitiso.run(decoy.work, identity + ["commit", "-q", "-m", "cs"], base / "home", check=True)
        before = gitiso.fingerprint(decoy.work, decoy.linked)
        with mock.patch.dict(os.environ, {"GIT_DIR": str(decoy.git_dir)}):
            files = test_gaps.read_project(str(decoy.work), "proj", "HEAD")
        self.assertEqual(files, {"A.cs": "class A {}\n"})
        self.assertEqual(gitiso.fingerprint(decoy.work, decoy.linked), before)


if __name__ == "__main__":
    unittest.main()
