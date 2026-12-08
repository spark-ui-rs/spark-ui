"""Tests of gh_write.py, the closed set of four GitHub writes a release makes (T-000028 SC7, SC8, SC14)."""

from __future__ import annotations

import json
import subprocess
import unittest

import gh_read
import gh_write
import testsupport

REPO = "spark-ui-rs/spark-ui"
SHA = "a" * 40
TAG = "v0.6.0-preview.1"
RELEASES = f"repos/{REPO}/releases"


def ok():
    return testsupport.FakeGhApi({("POST", RELEASES): {"id": 7}, ("PATCH", f"{RELEASES}/7"): {}, ("DELETE", f"{RELEASES}/7"): None,
                                  ("DELETE", f"repos/{REPO}/git/refs/tags/{TAG}"): None})


def create(fake, body="the notes"):
    return gh_write.create_draft_release(REPO, tag=TAG, sha=SHA, body=body, runner=fake)


class ClosedWriteSetTest(unittest.TestCase):
    def test_sc7_exactly_four_writes_and_other_paths_refused(self):
        fake = ok()
        self.assertEqual(create(fake), 7)
        gh_write.publish_release(REPO, 7, runner=fake)
        gh_write.delete_release(REPO, 7, runner=fake)
        gh_write.delete_tag_ref(REPO, TAG, runner=fake)
        self.assertEqual(
            [(call.method, call.path) for call in fake.calls],
            [("POST", RELEASES), ("PATCH", f"{RELEASES}/7"), ("DELETE", f"{RELEASES}/7"), ("DELETE", f"repos/{REPO}/git/refs/tags/{TAG}")],
        )
        for method, path in (
            ("POST", f"repos/{REPO}/pulls"), ("PUT", f"repos/{REPO}/pulls/1/merge"), ("POST", f"repos/{REPO}/merges"),
            ("POST", f"repos/{REPO}/git/refs"), ("DELETE", f"repos/{REPO}/git/refs/heads/main"), ("PATCH", f"repos/{REPO}/git/refs/heads/main"),
            ("PATCH", RELEASES), ("DELETE", RELEASES), ("POST", f"{RELEASES}/7"), ("GET", RELEASES), ("DELETE", f"repos/{REPO}/git/refs/tags/main"),
            ("DELETE", f"{RELEASES}/7/assets"), ("DELETE", f"{RELEASES}/x"), ("DELETE", f"repos/{REPO}"), ("POST", "user/repos"),
        ):
            with self.subTest(method=method, path=path), self.assertRaises(gh_read.GhError):
                gh_write.checked(method, path)

    def test_sc7_a_crafted_repo_release_id_tag_or_sha_is_refused_before_any_call(self):
        fake = ok()
        calls = (
            lambda: gh_write.delete_release("a/b/../pulls", 7, runner=fake),
            lambda: gh_write.delete_release("../x", 7, runner=fake),
            lambda: gh_write.delete_release("a/..", 7, runner=fake),
            lambda: gh_write.delete_release("a b/c", 7, runner=fake),
            lambda: gh_write.delete_release(REPO, "7/../../git/refs/heads/main", runner=fake),
            lambda: gh_write.delete_release(REPO, "7", runner=fake),
            lambda: gh_write.delete_release(REPO, True, runner=fake),
            lambda: gh_write.delete_release(REPO, 0, runner=fake),
            lambda: gh_write.delete_release(REPO, -1, runner=fake),
            lambda: gh_write.publish_release(REPO, 7.0, runner=fake),
            lambda: gh_write.delete_tag_ref(REPO, "v1/../../heads/main", runner=fake),
            lambda: gh_write.delete_tag_ref(REPO, "main", runner=fake),
            lambda: gh_write.delete_tag_ref(REPO, "v..", runner=fake),
            lambda: gh_write.delete_tag_ref(REPO, "v1\nx", runner=fake),
            lambda: gh_write.delete_tag_ref(REPO, "", runner=fake),
            lambda: gh_write.create_draft_release(REPO, tag="main", sha=SHA, body="x", runner=fake),
            lambda: gh_write.create_draft_release(REPO, tag=TAG, sha="main", body="x", runner=fake),
            lambda: gh_write.create_draft_release(REPO, tag=TAG, sha="A" * 40, body="x", runner=fake),
            lambda: gh_write.create_draft_release(REPO, tag=TAG, sha="a" * 39, body="x", runner=fake),
            lambda: gh_write.create_draft_release(REPO, tag=TAG, sha=SHA, body=None, runner=fake),
        )
        for index, attempt in enumerate(calls):
            with self.subTest(index), self.assertRaises(gh_read.GhError):
                attempt()
        self.assertEqual(fake.calls, [])


class PayloadTest(unittest.TestCase):
    def test_sc8_body_goes_on_stdin_verbatim_never_field(self):
        bodies = ("the notes", "@/etc/passwd", "@/proc/self/environ", "$(id) `id` ${HOME}", '{"a": "b"}\n"quoted"\n\n# heading\n', "-F x=y", "é 😀")
        for body in bodies:
            with self.subTest(body):
                seen = []

                def runner(argv, **kwargs):
                    seen.append((argv, kwargs))
                    return subprocess.CompletedProcess(argv, 0, '{"id": 7}', "")

                create(runner, body)
                argv, kwargs = seen[0]
                self.assertEqual(argv[:4], ["gh", "api", "-X", "POST"])
                self.assertEqual(argv[-3:], ["--input", "-", RELEASES])
                self.assertTrue(set(argv).isdisjoint({"-F", "--field", "-f", "--raw-field"}))
                self.assertFalse(any(body in part for part in argv if part != "-"))
                self.assertEqual(
                    json.loads(kwargs["input"]),
                    {"tag_name": TAG, "target_commitish": SHA, "name": TAG, "body": body, "prerelease": True, "draft": True, "make_latest": "false"},
                )

    def test_sc7_publish_clears_only_the_draft_flag_and_it_goes_on_stdin(self):
        fake = ok()
        gh_write.publish_release(REPO, 7, runner=fake)
        self.assertEqual(json.loads(fake.calls[0].stdin), {"draft": False})

    def test_sc7_the_deletes_send_no_body(self):
        fake = ok()
        gh_write.delete_release(REPO, 7, runner=fake)
        gh_write.delete_tag_ref(REPO, TAG, runner=fake)
        self.assertEqual([call.stdin for call in fake.calls], [None, None])

    def test_sc7_create_returns_the_release_id_and_an_answer_without_one_is_an_error(self):
        for answer in ({}, {"id": "7"}, {"id": True}, {"id": 0}, [], None):
            with self.subTest(answer):
                with self.assertRaises(gh_read.GhError):
                    create(testsupport.FakeGhApi({("POST", RELEASES): answer}))


class FailureTest(unittest.TestCase):
    def test_sc14_a_failed_write_is_one_error_with_the_status_and_the_first_line_only(self):
        def runner(argv, **kwargs):
            return subprocess.CompletedProcess(argv, 1, "", "gh: Validation Failed (HTTP 422)\nGH_TOKEN=ghs_secretvalue\nmore\n")

        for attempt in (lambda: create(runner), lambda: gh_write.publish_release(REPO, 7, runner=runner),
                        lambda: gh_write.delete_release(REPO, 7, runner=runner), lambda: gh_write.delete_tag_ref(REPO, TAG, runner=runner)):
            with self.assertRaises(gh_read.GhError) as caught:
                attempt()
            self.assertEqual((caught.exception.status, str(caught.exception)), (422, "gh: Validation Failed (HTTP 422)"))

    def test_sc14_gh_not_running_or_answering_with_text_is_an_error_with_no_status(self):
        def missing(argv, **kwargs):
            raise FileNotFoundError("gh")

        def timeout(argv, **kwargs):
            raise subprocess.TimeoutExpired(argv, 60)

        def text(argv, **kwargs):
            return subprocess.CompletedProcess(argv, 0, "<html>", "")

        for runner in (missing, timeout):
            with self.subTest(runner.__name__), self.assertRaises(gh_read.GhError) as caught:
                gh_write.delete_release(REPO, 7, runner=runner)
            self.assertEqual(caught.exception.status, 0)
        with self.assertRaises(gh_read.GhError):
            create(text)

    def test_sc7_every_call_has_a_timeout(self):
        seen = []

        def runner(argv, **kwargs):
            seen.append(kwargs)
            return subprocess.CompletedProcess(argv, 0, '{"id": 7}', "")

        create(runner)
        gh_write.delete_tag_ref(REPO, TAG, runner=runner)
        self.assertTrue(all(kwargs["timeout"] == gh_write.TIMEOUT_SECONDS and kwargs["check"] is False for kwargs in seen))


if __name__ == "__main__":
    unittest.main()
