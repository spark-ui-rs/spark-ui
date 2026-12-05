"""Tests of weekly_failure.py: the one issue a failed weekly run opens or updates (ADR-0005 § 12, T-000002 § 2a).

`gh` is a fake callable that records its argument lists; nothing here touches the network.
"""

from __future__ import annotations

import contextlib
import io
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import weekly_failure

REPO = "octo/repo"
OWNER = "octo-owner"
URL = "https://github.com/octo/repo/actions/runs/42"


def job(name: str, conclusion: str, failed_step: str | None = None) -> dict:
    steps = [{"name": "Set up job", "conclusion": "success"}]
    if failed_step:
        steps.append({"name": failed_step, "conclusion": "failure"})
    return {"name": name, "conclusion": conclusion, "steps": steps}


def run_json(*jobs: dict) -> str:
    return json.dumps({"jobs": list(jobs), "url": URL, "workflowName": "Baseline", "createdAt": "2026-11-23T03:00:00Z"})


class FakeGh:
    def __init__(self, run: str, open_issues: str = "[]"):
        self.run, self.open_issues, self.calls = run, open_issues, []

    def __call__(self, args: list[str]) -> str:
        self.calls.append(args)
        if args[:2] == ["run", "view"]:
            return self.run
        if args[:2] == ["issue", "list"]:
            return self.open_issues
        return ""

    def writes(self) -> list[list[str]]:
        return [call for call in self.calls if call[:2] in (["issue", "create"], ["issue", "comment"], ["label", "create"])]


class Fixture(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.summary = self.root / "summary.md"
        patcher = mock.patch.dict(os.environ, {"GITHUB_STEP_SUMMARY": str(self.summary)})
        patcher.start()
        self.addCleanup(patcher.stop)
        self.write_maintainers(f'owner = "{OWNER}"\nmaintainers = ["{OWNER}"]\n')

    def write_maintainers(self, text: str) -> None:
        path = self.root / ".github/maintainers.toml"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def report(self, gh: FakeGh) -> int:
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            return weekly_failure.report("42", REPO, self.root, gh)


class IssueTests(Fixture):
    FAILED = run_json(job("measure (ubuntu-24.04)", "failure", "Build"), job("skia-windows", "cancelled"),
                      job("report-failure", "in_progress"), job("measure (macos-15)", "success"),
                      job("measure (windows-2025)", "skipped"), job("late", "timed_out"))

    def create_args(self, gh: FakeGh) -> list[str]:
        return next(call for call in gh.calls if call[:2] == ["issue", "create"])

    def test_non_success_run_opens_one_issue_for_the_owner_naming_run_job_and_failed_step_or_job_conclusion_or_comments_on_the_open_one(self):
        gh = FakeGh(self.FAILED)
        self.assertEqual(self.report(gh), 0)
        create = self.create_args(gh)
        title, body = create[create.index("--title") + 1], create[create.index("--body") + 1]
        self.assertEqual(title, "Weekly CI failed: Baseline 2026-11-23")
        self.assertEqual(create[create.index("--assignee") + 1], OWNER)
        self.assertIn(URL, body)
        for line in ("measure (ubuntu-24.04) — Build", "skia-windows — cancelled", "late — timed_out"):
            self.assertIn(line, body.splitlines())
        for absent in ("measure (macos-15)", "measure (windows-2025)", "report-failure"):
            self.assertNotIn(absent, body)
        self.assertEqual(len([call for call in gh.calls if call[:2] == ["issue", "create"]]), 1)

        open_gh = FakeGh(self.FAILED, open_issues='[{"number": 7}]')
        self.assertEqual(self.report(open_gh), 0)
        comment = next(call for call in open_gh.calls if call[:2] == ["issue", "comment"])
        self.assertEqual(comment[2], "7")
        self.assertEqual(comment[comment.index("--body") + 1], body)
        self.assertFalse([call for call in open_gh.calls if call[:2] == ["issue", "create"]])

    def test_a_closed_issue_does_not_count_so_the_next_failure_opens_a_new_one(self):
        gh = FakeGh(self.FAILED, open_issues="[]")
        self.report(gh)
        listing = next(call for call in gh.calls if call[:2] == ["issue", "list"])
        self.assertEqual(listing[listing.index("--state") + 1], "open")
        self.assertTrue(self.create_args(gh))

    def test_a_run_without_a_failed_job_writes_nothing(self):
        gh = FakeGh(run_json(job("measure", "success"), job("skia-windows", "skipped")))
        self.assertEqual(self.report(gh), 0)
        self.assertEqual(gh.writes(), [])


class SafetyTests(Fixture):
    def test_only_allowed_gh_writes_args_not_shell_and_assignee_from_maintainers_load(self):
        gh = FakeGh(run_json(job("measure", "failure", "Build; rm -rf /")))
        self.report(gh)
        allowed = (["label", "create", "weekly-ci-failure"], ["issue", "create"], ["issue", "comment"])
        for call in gh.writes():
            self.assertTrue(any(call[:len(prefix)] == prefix for prefix in allowed), call)
            self.assertTrue(all(isinstance(argument, str) for argument in call))
        label = next(call for call in gh.calls if call[:2] == ["label", "create"])
        self.assertIn("--force", label)
        create = next(call for call in gh.calls if call[:2] == ["issue", "create"])
        self.assertIn("Build; rm -rf /", create[create.index("--body") + 1])
        self.assertEqual(create[create.index("--label") + 1], "weekly-ci-failure")

        self.write_maintainers('owner = "not a login!"\nmaintainers = ["not a login!"]\n')
        gh = FakeGh(run_json(job("measure", "failure", "Build")))
        self.report(gh)
        create = next(call for call in gh.calls if call[:2] == ["issue", "create"])
        self.assertNotIn("--assignee", create)
        self.assertIn("assignee", self.summary.read_text())

    def test_the_script_runs_no_shell_and_names_no_other_write(self):
        source = Path(weekly_failure.__file__).read_text()
        for needle in ("shell=True", "os.system", "issue close", "issue edit", "issue delete", "api "):
            self.assertNotIn(needle, source)

    def test_main_reads_run_id_and_repo_from_arguments_only(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            weekly_failure.main(["--run-id", "x; id", "--repo", REPO])
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            weekly_failure.main(["--run-id", "42", "--repo", "no slash"])


if __name__ == "__main__":
    unittest.main()
