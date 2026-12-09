"""Tests of testsupport.py, the fake `gh` and the temporary git repositories the guard tests share (T-000009 SC-3)."""

from __future__ import annotations

import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import testsupport

BASE = ["gh", "api", "-X", "GET", "-H", "Accept: application/vnd.github+json"]


def call(fake, path, *extra):
    return fake([*BASE[:4], *extra, path], capture_output=True, text=True, check=False)


class FakeGhTest(unittest.TestCase):
    def test_sc3_answers_a_known_path_with_its_json(self):
        fake = testsupport.FakeGh({"user": {"login": "octo-owner"}})
        done = call(fake, "user")
        self.assertEqual((done.returncode, json.loads(done.stdout)), (0, {"login": "octo-owner"}))

    def test_sc3_an_unknown_path_is_a_404(self):
        done = call(testsupport.FakeGh({}), "repos/a/b")
        self.assertEqual(done.returncode, 1)
        self.assertIn("HTTP 404", done.stderr)

    def test_sc3_a_failure_value_answers_with_its_status(self):
        fake = testsupport.FakeGh({"user": testsupport.Failure(403)})
        done = call(fake, "user")
        self.assertEqual(done.returncode, 1)
        self.assertIn("HTTP 403", done.stderr)

    def test_sc3_records_every_argv(self):
        fake = testsupport.FakeGh({"user": {}})
        call(fake, "user")
        call(fake, "repos/a/b")
        self.assertEqual([argv[-1] for argv in fake.calls], ["user", "repos/a/b"])

    def test_sc3_refuses_a_call_that_is_not_a_get(self):
        fake = testsupport.FakeGh({"user": {}})
        for argv in (["gh", "api", "user"], ["gh", "api", "-X", "POST", "user"], ["git", "status"]):
            with self.subTest(argv):
                with self.assertRaises(AssertionError):
                    fake(argv, capture_output=True, text=True, check=False)


class FakeGhApiTest(unittest.TestCase):
    def test_t28_answers_by_method_and_path_and_records_the_stdin_of_a_write(self):
        fake = testsupport.FakeGhApi({("GET", "repos/a/b/x"): {"n": 1}, ("POST", "repos/a/b/releases"): {"id": 7}, ("DELETE", "repos/a/b/releases/7"): None})
        read = fake([*BASE, "repos/a/b/x"], capture_output=True, text=True, check=False)
        write = fake(["gh", "api", "-X", "POST", "--input", "-", "repos/a/b/releases"], input='{"k": 1}', capture_output=True, text=True, check=False)
        delete = fake(["gh", "api", "-X", "DELETE", "repos/a/b/releases/7"], capture_output=True, text=True, check=False)
        self.assertEqual((read.returncode, json.loads(read.stdout)), (0, {"n": 1}))
        self.assertEqual((write.returncode, json.loads(write.stdout)), (0, {"id": 7}))
        self.assertEqual((delete.returncode, delete.stdout), (0, ""))
        self.assertEqual([(c.method, c.path, c.stdin) for c in fake.calls], [("GET", "repos/a/b/x", None), ("POST", "repos/a/b/releases", '{"k": 1}'), ("DELETE", "repos/a/b/releases/7", None)])
        self.assertEqual([c.path for c in fake.writes()], ["repos/a/b/releases", "repos/a/b/releases/7"])

    def test_t28_an_unknown_call_is_a_404_and_a_failure_value_its_status(self):
        fake = testsupport.FakeGhApi({("PATCH", "repos/a/b/releases/7"): testsupport.Failure(422)})
        unknown = fake(["gh", "api", "-X", "GET", "repos/a/b/none"], capture_output=True, text=True, check=False)
        refused = fake(["gh", "api", "-X", "PATCH", "repos/a/b/releases/7"], capture_output=True, text=True, check=False)
        self.assertEqual((unknown.returncode, "HTTP 404" in unknown.stderr), (1, True))
        self.assertEqual((refused.returncode, "HTTP 422" in refused.stderr), (1, True))

    def test_t28_a_callable_answer_sees_the_stdin(self):
        fake = testsupport.FakeGhApi({("POST", "repos/a/b/releases"): lambda stdin: {"echo": json.loads(stdin)}})
        done = fake(["gh", "api", "-X", "POST", "--input", "-", "repos/a/b/releases"], input='{"k": 2}', capture_output=True, text=True, check=False)
        self.assertEqual(json.loads(done.stdout), {"echo": {"k": 2}})

    def test_t28_refuses_a_call_that_is_not_gh_api(self):
        with self.assertRaises(AssertionError):
            testsupport.FakeGhApi({})(["git", "push"], capture_output=True, text=True, check=False)


class FakeCurlTest(unittest.TestCase):
    def run_curl(self, fake, *argv):
        with mock.patch.dict(os.environ, fake.environ()):
            return subprocess.run(["curl", *argv], capture_output=True, text=True, check=False)

    def test_u12_logs_each_argv_and_writes_the_body_to_the_output_file(self):
        with tempfile.TemporaryDirectory() as root:
            fake = testsupport.FakeCurl(Path(root), "the body")
            out = Path(root) / "out"
            self.assertEqual(self.run_curl(fake, "-fsSL", "-o", str(out), "https://x.invalid/a").returncode, 0)
            self.assertEqual(out.read_text(), "the body")
            self.assertEqual(fake.downloads(), 1)
            self.assertEqual(fake.argv()[-1], "https://x.invalid/a")

    def test_u12_copies_a_file_body_and_fails_with_the_requested_exit_code(self):
        with tempfile.TemporaryDirectory() as root:
            source = Path(root) / "source"
            source.write_bytes(b"\x00\xfd binary")
            fake = testsupport.FakeCurl(Path(root), source)
            out = Path(root) / "out"
            self.run_curl(fake, "-o", str(out), "https://x.invalid/a")
            self.assertEqual(out.read_bytes(), b"\x00\xfd binary")
            with mock.patch.dict(os.environ, {"FAKE_CURL_FAIL": "1", "FAKE_CURL_EXIT": "63"}):
                self.assertEqual(self.run_curl(fake, "-o", str(Path(root) / "x"), "https://x.invalid/b").returncode, 63)


class TempGitRepoTest(unittest.TestCase):
    def test_sc3_holds_the_files_on_main_and_a_bare_origin(self):
        with testsupport.temp_git_repo({"a.txt": "one\n", "d/b.txt": "two\n"}) as repo:
            self.assertEqual((repo.dir / "d/b.txt").read_text(), "two\n")
            self.assertEqual(repo.git("rev-parse", "origin/main"), repo.git("rev-parse", "main"))
            self.assertEqual(repo.git("ls-remote", "origin", "refs/heads/main").split()[0], repo.git("rev-parse", "main"))
            self.assertEqual(repo.git("remote"), "origin")

    def test_sc3_can_add_a_bare_sync_remote_holding_the_same_main(self):
        with testsupport.temp_git_repo({"a.txt": "one\n"}, with_sync=True) as repo:
            self.assertEqual(repo.git("remote").split(), ["origin", "sync"])
            self.assertEqual(repo.git("ls-remote", "sync", "refs/heads/main").split()[0], repo.git("rev-parse", "main"))
            self.assertNotEqual(repo.git("remote", "get-url", "sync"), repo.git("remote", "get-url", "origin"))

    def test_sc3_commit_adds_a_commit_and_returns_its_sha(self):
        with testsupport.temp_git_repo({"a.txt": "one\n"}) as repo:
            sha = repo.commit({"c.txt": "x\n"}, "add c")
            self.assertEqual(repo.git("rev-parse", "HEAD"), sha)
            self.assertEqual(len(sha), 40)

    def test_sc3_removes_the_directories_on_exit(self):
        with testsupport.temp_git_repo({"a.txt": "one\n"}, with_sync=True) as repo:
            paths = [repo.dir, Path(repo.git("remote", "get-url", "origin"))]
        for path in paths:
            self.assertFalse(path.exists())

    def test_sc3_git_raises_on_a_failing_command(self):
        with testsupport.temp_git_repo({"a.txt": "one\n"}) as repo:
            with self.assertRaises(subprocess.CalledProcessError):
                repo.git("rev-parse", "no-such-ref")


if __name__ == "__main__":
    unittest.main()
