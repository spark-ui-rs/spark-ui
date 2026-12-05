"""Tests of gh_read.py, the one GET-only reader of the GitHub API (T-000009 SC-3)."""

from __future__ import annotations

import inspect
import subprocess
import unittest

import gh_read
import testsupport

HEAD = ["gh", "api", "-X", "GET", "-H", "Accept: application/vnd.github+json"]


class GhGetTest(unittest.TestCase):
    """SC-3: GET only, a closed path alphabet, three API roots, failures as one error type."""

    def test_sc3_argv_is_a_get_with_the_accept_header_and_the_path_last(self):
        fake = testsupport.FakeGh({"user": {"login": "octo-owner"}})
        self.assertEqual(gh_read.gh_get("user", runner=fake), {"login": "octo-owner"})
        self.assertEqual(fake.calls, [[*HEAD, "user"]])

    def test_sc3_paginate_adds_paginate_and_slurp_before_the_path(self):
        fake = testsupport.FakeGh({"repos/a/b/pulls?per_page=100": [[1], [2]]})
        self.assertEqual(gh_read.gh_get("repos/a/b/pulls?per_page=100", paginate=True, runner=fake), [[1], [2]])
        self.assertEqual(fake.calls, [[*HEAD, "--paginate", "--slurp", "repos/a/b/pulls?per_page=100"]])

    def test_sc3_the_api_roots_user_repos_orgs_are_allowed(self):
        for path in ("user", "repos/a/b/commits/abc/check-runs?per_page=100&filter=latest", "orgs/o/members"):
            with self.subTest(path):
                fake = testsupport.FakeGh({path: {}})
                gh_read.gh_get(path, runner=fake)

    def test_sc3_a_path_outside_the_roots_or_alphabet_is_refused_before_any_call(self):
        refused = (
            "", "/user", "http://example.invalid/user", "https://x/user", "-X", "--method=POST", "-XPOST",
            "gists/1", "users/a", "graphql", "user with space", "repos/a/b;ls", "repos/a/b\nuser",
            "repos/a/b$(x)", "repos/a/b|x", "repos/a/b`x`", "repos/a/b'x", 'repos/a/b"x',
        )
        for path in refused:
            with self.subTest(path):
                fake = testsupport.FakeGh({})
                with self.assertRaises(gh_read.GhError):
                    gh_read.gh_get(path, runner=fake)
                self.assertEqual(fake.calls, [])

    def test_sc3_a_failing_call_raises_with_the_http_status_and_first_stderr_line(self):
        fake = testsupport.FakeGh({"user": testsupport.Failure(403)})
        with self.assertRaises(gh_read.GhError) as caught:
            gh_read.gh_get("user", runner=fake)
        self.assertEqual(caught.exception.status, 403)
        self.assertNotIn("\n", str(caught.exception))

    def test_sc3_a_failure_without_a_status_has_status_zero(self):
        def runner(argv, **kwargs):
            return subprocess.CompletedProcess(argv, 4, "", "gh: not logged in\nrun gh auth login\n")

        with self.assertRaises(gh_read.GhError) as caught:
            gh_read.gh_get("user", runner=runner)
        self.assertEqual((caught.exception.status, str(caught.exception)), (0, "gh: not logged in"))

    def test_sc3_an_answer_that_is_not_json_is_an_error(self):
        def runner(argv, **kwargs):
            return subprocess.CompletedProcess(argv, 0, "not json", "")

        with self.assertRaises(gh_read.GhError):
            gh_read.gh_get("user", runner=runner)

    def test_sc3_a_missing_or_hung_gh_is_an_error(self):
        def missing(argv, **kwargs):
            raise FileNotFoundError("gh")

        def hung(argv, **kwargs):
            raise subprocess.TimeoutExpired(argv, 60)

        for runner in (missing, hung):
            with self.subTest(runner.__name__):
                with self.assertRaises(gh_read.GhError):
                    gh_read.gh_get("user", runner=runner)

    def test_sc3_the_signature_has_no_method_and_no_header_parameter(self):
        names = set(inspect.signature(gh_read.gh_get).parameters)
        self.assertEqual(names, {"path", "paginate", "runner"})

    def test_sc3_the_argv_never_asks_gh_to_print_headers_or_the_request(self):
        fake = testsupport.FakeGh({"user": {}})
        gh_read.gh_get("user", paginate=False, runner=fake)
        for flag in ("--verbose", "-i", "--include", "--method", "-F", "-f", "--input"):
            self.assertNotIn(flag, fake.calls[0])


class GhDownloadTest(unittest.TestCase):
    """T-000014 SD-4: a body read as bytes (a run log or artifact zip) through the same closed path and GET argv."""

    @staticmethod
    def runner(body, code=0, calls=None):
        def run(argv, **kwargs):
            if calls is not None:
                calls.append((argv, kwargs))
            return subprocess.CompletedProcess(argv, code, body, b"gh: error (HTTP 410)\n" if code else b"")

        return run

    def test_download_returns_the_bytes_of_a_get_without_text_mode(self):
        calls = []
        path = "repos/a/b/actions/runs/1/logs"
        body = gh_read.gh_download(path, limit=10, runner=self.runner(b"PK\x03\x04", calls=calls))
        self.assertEqual(body, b"PK\x03\x04")
        self.assertEqual(calls[0][0], [*HEAD, path])
        self.assertFalse(calls[0][1].get("text"))

    def test_download_over_the_limit_is_an_error_at_limit_plus_one(self):
        self.assertEqual(gh_read.gh_download("user", limit=4, runner=self.runner(b"1234")), b"1234")
        with self.assertRaises(gh_read.GhError):
            gh_read.gh_download("user", limit=4, runner=self.runner(b"12345"))

    def test_download_refuses_a_path_outside_the_roots_and_reports_a_failed_call(self):
        calls = []
        with self.assertRaises(gh_read.GhError):
            gh_read.gh_download("gists/1", limit=4, runner=self.runner(b"", calls=calls))
        self.assertEqual(calls, [])
        with self.assertRaises(gh_read.GhError) as caught:
            gh_read.gh_download("user", limit=4, runner=self.runner(b"", code=1))
        self.assertEqual(caught.exception.status, 410)


if __name__ == "__main__":
    unittest.main()
