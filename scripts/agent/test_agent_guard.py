"""Tests of agent_guard.py, the local guard for agents acting with the Owner's login (T-000009 SC-4 to SC-10, GWT-8)."""

from __future__ import annotations

import ast
import contextlib
import io
import os
import re
import stat
import subprocess
import sys
import tempfile
import time
import types
import unittest
from pathlib import Path
from unittest import mock

import agent_guard

gitiso = agent_guard.load_ci_module("gitiso")  # testsupport imports it by name
testsupport = agent_guard.load_ci_module("testsupport")

OWNER = "octo-owner"
OTHER = "octo-other"
PUBLIC = "https://github.com/spark-ui-rs/spark-ui.git"
PUBLIC_SLUG = "spark-ui-rs/spark-ui"
SYNC_SLUG = "spark-ui-rs/private-fixture"
PRIVATE = f"https://github.com/{SYNC_SLUG}.git"
RECORD = '# test record\nowner = "octo-owner"\nmaintainers = ["octo-owner"]\n'
RECORD_PATH = ".github/maintainers.toml"
HEAD = "b" * 40
PR_PATH = f"repos/{PUBLIC_SLUG}/pulls/7"
FILES_PATH = f"{PR_PATH}/files?per_page=100"


def runs_path(sha: str, slug: str = PUBLIC_SLUG) -> str:
    return f"repos/{slug}/commits/{sha}/check-runs?per_page=100&filter=latest"


def run_of(name="check", status="completed", conclusion="success"):
    return {"name": name, "status": status, "conclusion": conclusion}


def pages(*runs_per_page):
    return [{"total_count": len(runs), "check_runs": list(runs)} for runs in runs_per_page]


def pr_body(login=OWNER, head=HEAD, state="open", base="main"):
    return {"state": state, "base": {"ref": base}, "head": {"sha": head}, "user": {"login": login}}


def configure(repo, *, public=PUBLIC, private=PRIVATE):
    for key, value in (("sparkui.publicUrl", public), ("sparkui.privateUrl", private)):
        if value is not None:
            repo.git("config", key, value)


def run(repo, *argv, gh=None):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = agent_guard.main(list(argv), gh_runner=gh or testsupport.FakeGh({}), cwd=str(repo.dir))
    return code, out.getvalue(), err.getvalue()


class IdentityTest(unittest.TestCase):
    """SC-4: `identity` refuses another login, a missing or invalid record and an API error."""

    def check(self, files, answer, expect, *, drop_origin=False):
        with testsupport.temp_git_repo(files) as repo:
            if drop_origin:
                repo.git("remote", "remove", "origin")
            code, out, err = run(repo, "identity", gh=testsupport.FakeGh({"user": answer}))
        self.assertEqual(code, expect, (out, err))
        return out, err

    def test_sc4_passes_for_the_owner_and_prints_it(self):
        out, _ = self.check({RECORD_PATH: RECORD}, {"login": OWNER}, 0)
        self.assertEqual(out, f"identity ok: {OWNER}\n")

    def test_sc4_compares_the_login_case_folded(self):
        self.check({RECORD_PATH: RECORD}, {"login": "Octo-Owner"}, 0)

    def test_sc4_refuses_another_login(self):
        _, err = self.check({RECORD_PATH: RECORD}, {"login": OTHER}, 1)
        self.assertIn(OTHER, err)

    def test_sc4_refuses_an_api_error(self):
        self.check({RECORD_PATH: RECORD}, testsupport.Failure(401), 1)

    def test_sc4_refuses_a_missing_record(self):
        self.check({"a.txt": "x\n"}, {"login": OWNER}, 1)

    def test_sc4_refuses_an_invalid_record(self):
        bad = RECORD + 'bot = "octo-bot"\n'
        self.check({RECORD_PATH: bad}, {"login": OWNER}, 1)

    def test_sc4_refuses_when_origin_cannot_be_fetched(self):
        self.check({RECORD_PATH: RECORD}, {"login": OWNER}, 1, drop_origin=True)


class ChecksStateTest(unittest.TestCase):
    """SC-5: the green table, over `checks_state`."""

    def test_sc5_table(self):
        ok, skip = run_of(), run_of(conclusion="skipped")
        cases = [
            ("all success", [ok, ok], "green"),
            ("success and skipped", [ok, skip], "green"),
            ("neutral", [ok, run_of(conclusion="neutral")], "refused"),
            ("failure", [ok, run_of(conclusion="failure")], "refused"),
            ("cancelled", [ok, run_of(conclusion="cancelled")], "refused"),
            ("timed_out", [ok, run_of(conclusion="timed_out")], "refused"),
            ("action_required", [ok, run_of(conclusion="action_required")], "refused"),
            ("stale", [ok, run_of(conclusion="stale")], "refused"),
            ("no conclusion", [ok, run_of(conclusion=None)], "refused"),
            ("no run", [], "refused"),
            ("only skipped", [skip, skip], "refused"),
            ("queued with the rest green", [ok, run_of(status="queued", conclusion=None)], "running"),
            ("in progress with the rest green", [ok, run_of(status="in_progress", conclusion=None)], "running"),
            ("running and failed", [run_of(status="in_progress", conclusion=None), run_of(conclusion="failure")], "refused"),
        ]
        for name, runs, expected in cases:
            with self.subTest(name):
                self.assertEqual(agent_guard.checks_state(runs), expected)


class MergeReadyTest(unittest.TestCase):
    """SC-5, GWT-8: `merge-ready` passes only an open PR to main, head H, authored by the owner, CI green."""

    def answers(self, runs=None, **pr):
        runs = [run_of()] if runs is None else runs
        return {
            PR_PATH: pr_body(**pr),
            runs_path(HEAD): pages(runs),
            FILES_PATH: [[]],
        }

    def merge(self, answers, *extra, head=HEAD, pr="7", repo_arg=None, configured=True):
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}) as repo:
            if configured:
                configure(repo)
            argv = ["merge-ready", "--pr", pr, "--head", head, *extra]
            if repo_arg:
                argv += ["--repo", repo_arg]
            return run(repo, *argv, gh=testsupport.FakeGh(answers))

    def test_sc5_green_prints_the_lower_case_head_alone(self):
        code, out, _ = self.merge(self.answers())
        self.assertEqual((code, out), (0, HEAD + "\n"))

    def test_sc5_an_upper_case_head_passes_and_prints_lower_case(self):
        code, out, _ = self.merge(self.answers(), head=HEAD.upper())
        self.assertEqual((code, out), (0, HEAD + "\n"))

    def test_sc5_refuses_a_malformed_pr_number_or_head(self):
        for name, kwargs in (("39 hex", {"head": "b" * 39}), ("41 hex", {"head": "b" * 41}), ("non-hex", {"head": "g" * 40}),
                             ("pr not digits", {"pr": "7x"}), ("pr empty", {"pr": ""}), ("pr negative", {"pr": "-1"})):
            with self.subTest(name):
                code, out, _ = self.merge(self.answers(), **kwargs)
                self.assertEqual((code, out), (1, ""))

    def test_sc5_refuses_each_pr_state_that_is_not_open_to_main_at_head(self):
        for name, pr in (("closed", {"state": "closed"}), ("other base", {"base": "dev"}), ("other head", {"head": "c" * 40})):
            with self.subTest(name):
                code, _, _ = self.merge(self.answers(**pr))
                self.assertEqual(code, 1)

    def test_sc5_the_check_run_table_through_the_exit_code(self):
        cases = [
            ("success", [run_of()], 0),
            ("success and skipped", [run_of(), run_of(conclusion="skipped")], 0),
            ("neutral", [run_of(), run_of(conclusion="neutral")], 1),
            ("failure", [run_of(), run_of(conclusion="failure")], 1),
            ("no run", [], 1),
            ("only skipped", [run_of(conclusion="skipped")], 1),
            ("one queued", [run_of(), run_of(status="queued", conclusion=None)], 2),
            ("one running and one failed", [run_of(status="in_progress", conclusion=None), run_of(conclusion="failure")], 1),
        ]
        for name, runs, expected in cases:
            with self.subTest(name):
                code, out, _ = self.merge(self.answers(runs))
                self.assertEqual(code, expected)
                self.assertEqual(out, HEAD + "\n" if expected == 0 else "")

    def test_sc5_reads_every_page_of_check_runs(self):
        answers = self.answers()
        answers[runs_path(HEAD)] = pages([run_of() for _ in range(100)], [run_of(conclusion="failure")])
        fake = testsupport.FakeGh(answers)
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}) as repo:
            configure(repo)
            code, _, _ = run(repo, "merge-ready", "--pr", "7", "--head", HEAD, gh=fake)
        self.assertEqual(code, 1)
        read = [argv for argv in fake.calls if argv[-1] == runs_path(HEAD)]
        self.assertTrue(read and "--paginate" in read[0] and "--slurp" in read[0])

    def test_sc5_an_unreadable_pr_or_run_list_refuses(self):
        for path in (PR_PATH, runs_path(HEAD), FILES_PATH):
            with self.subTest(path):
                answers = self.answers()
                answers[path] = testsupport.Failure(500)
                self.assertEqual(self.merge(answers)[0], 1)

    def test_refuses_a_pr_not_authored_by_the_owner(self):
        code, out, err = self.merge(self.answers(login=OTHER))
        self.assertEqual((code, out), (1, ""))
        self.assertIn(OTHER, err)

    def test_gwt8_an_author_in_another_letter_case_is_the_owner(self):
        self.assertEqual(self.merge(self.answers(login="Octo-Owner"))[0], 0)

    def test_refuses_the_private_repository(self):
        code, out, err = self.merge(self.answers(), repo_arg=SYNC_SLUG)
        self.assertEqual((code, out), (1, ""))
        self.assertIn("land-ready", err)

    def test_sc5_refuses_a_repository_that_is_neither_recorded_address(self):
        self.assertEqual(self.merge(self.answers(), repo_arg="someone/else")[0], 1)

    def test_sc5_refuses_a_malformed_repository_argument(self):
        for bad in ("spark-ui", "a/b/c", "a b/c", "a/b;ls", "../x/y"):
            with self.subTest(bad):
                self.assertEqual(self.merge(self.answers(), repo_arg=bad)[0], 1)

    def test_sc5_a_missing_config_key_refuses_and_names_it(self):
        for key in ("publicUrl", "privateUrl"):
            with self.subTest(key):
                with testsupport.temp_git_repo({RECORD_PATH: RECORD}) as repo:
                    configure(repo, **{key[:-3].lower(): None})
                    code, out, err = run(repo, "merge-ready", "--pr", "7", "--head", HEAD,
                                         gh=testsupport.FakeGh(self.answers()))
                self.assertEqual((code, out), (1, ""))
                self.assertIn(f"sparkui.{key}", err)


class TriggerWindowTest(unittest.TestCase):
    """SC-9: a PR adding one of the four triggers is refused while the allow-list check is not live."""

    WORDS = ("pull_request_target", "workflow_run", "issue_comment", "issues")

    def merge(self, files, *, l1=True, l2=True, l3=True, extra_runs=()):
        seed = {RECORD_PATH: RECORD}
        if l1:
            seed["scripts/ci/governance_check.py"] = "# the check\n"
        with testsupport.temp_git_repo(seed) as repo:
            configure(repo)
            tip = repo.git("rev-parse", "origin/main")
            governance = run_of("governance")
            answers = {
                PR_PATH: pr_body(),
                runs_path(HEAD): pages([run_of(), *([governance] if l3 else []), *extra_runs]),
                runs_path(tip): pages([run_of(), *([governance] if l2 else [])]),
                FILES_PATH: [files],
            }
            fake = testsupport.FakeGh(answers)
            code, out, err = run(repo, "merge-ready", "--pr", "7", "--head", HEAD, gh=fake)
            return code, out, err, fake, tip

    @staticmethod
    def file(name, patch, status="modified"):
        item = {"filename": name, "status": status}
        if patch is not None:
            item["patch"] = patch
        return item

    def test_sc9_each_word_is_refused_while_any_of_l1_l2_l3_is_false(self):
        for word in self.WORDS:
            changed = [self.file(".github/workflows/ci.yml", f"@@ -1,1 +1,2 @@\n name: ci\n+on: {word}")]
            for flag in ("l1", "l2", "l3"):
                with self.subTest(word=word, flag=flag):
                    code, out, err, _, _ = self.merge(changed, **{flag: False})
                    self.assertEqual((code, out), (1, ""))
                    self.assertIn(flag.upper(), err)
                    self.assertIn(word, err)
                    self.assertIn(".github/workflows/ci.yml", err)

    def test_sc9_each_word_passes_when_l1_l2_l3_all_hold(self):
        for word in self.WORDS:
            with self.subTest(word):
                changed = [self.file(".github/workflows/ci.yml", f"@@ -1 +1,2 @@\n name: ci\n+on: {word}")]
                code, out, _, _, _ = self.merge(changed)
                self.assertEqual((code, out), (0, HEAD + "\n"))

    def test_sc9_a_removed_line_or_a_context_line_with_the_word_adds_nothing(self):
        changed = [self.file(".github/workflows/ci.yml", "@@ -1,2 +1,1 @@\n-on: issues\n on: issues\n name: ci")]
        self.assertEqual(self.merge(changed, l1=False)[0], 0)

    def test_sc9_the_word_in_a_file_outside_github_adds_nothing(self):
        changed = [self.file("docs/notes.md", "@@ -1 +1,2 @@\n x\n+issues")]
        self.assertEqual(self.merge(changed, l1=False)[0], 0)

    def test_sc9_the_word_must_stand_alone(self):
        changed = [self.file(".github/workflows/ci.yml", "@@ -1 +1,2 @@\n x\n+name: issues_report_pull_request_targets")]
        self.assertEqual(self.merge(changed, l1=False)[0], 0)

    def test_sc9_a_workflow_file_with_no_patch_is_refused(self):
        for name in (".github/workflows/ci.yml", ".github/actions/setup/action.yml"):
            with self.subTest(name):
                code, _, err, _, _ = self.merge([self.file(name, None)], l1=False)
                self.assertEqual(code, 1)
                self.assertIn(name, err)

    def test_sc9_a_removed_workflow_file_with_no_patch_adds_nothing(self):
        changed = [self.file(".github/workflows/old.yml", None, status="removed")]
        self.assertEqual(self.merge(changed, l1=False)[0], 0)

    def test_sc9_a_pr_that_adds_none_makes_no_read_of_the_tip_checks(self):
        changed = [self.file("src/lib.rs", "@@ -1 +1,2 @@\n x\n+y")]
        code, _, _, fake, tip = self.merge(changed, l1=False, l2=False)
        self.assertEqual(code, 0)
        self.assertFalse([argv for argv in fake.calls if tip in argv[-1]])

    def test_sc9_a_governance_run_that_has_not_succeeded_is_not_live_and_the_refusal_beats_the_wait(self):
        changed = [self.file(".github/workflows/ci.yml", "@@ -1 +1,2 @@\n x\n+on: issues")]
        pending = run_of("governance", status="in_progress", conclusion=None)
        code, out, err, _, _ = self.merge(changed, l3=False, extra_runs=(pending,))
        self.assertEqual((code, out), (1, ""))
        self.assertIn("L3", err)


ORG = "spark-ui-rs"
Q = "per_page=100"
ACCESS_OK = {
    f"repos/{SYNC_SLUG}": {"private": True, "visibility": "private", "allow_forking": False, "fork": False},
    f"repos/{SYNC_SLUG}/collaborators?affiliation=all&{Q}": [{"login": OWNER}],
    f"repos/{SYNC_SLUG}/invitations?{Q}": [],
    f"repos/{SYNC_SLUG}/teams?{Q}": [],
    f"repos/{SYNC_SLUG}/keys?{Q}": [],
    f"orgs/{ORG}": {"default_repository_permission": "none"},
    f"orgs/{ORG}/members?{Q}": [{"login": OWNER}],
    f"orgs/{ORG}/outside_collaborators?{Q}": [],
    f"orgs/{ORG}/installations?{Q}": {"total_count": 0, "installations": []},
    f"repos/{SYNC_SLUG}/hooks?{Q}": [],
}
ACCESS_OFF = [
    ("A1", f"repos/{SYNC_SLUG}", {"private": False, "visibility": "public", "allow_forking": False, "fork": False}),
    ("A1", f"repos/{SYNC_SLUG}", {"private": True, "visibility": "internal", "allow_forking": False, "fork": False}),
    ("A1", f"repos/{SYNC_SLUG}", {"private": True, "visibility": "private", "allow_forking": True, "fork": False}),
    ("A1", f"repos/{SYNC_SLUG}", {"private": True, "visibility": "private", "allow_forking": False, "fork": True}),
    ("A2", f"repos/{SYNC_SLUG}/collaborators?affiliation=all&{Q}", [{"login": OWNER}, {"login": OTHER}]),
    ("A2", f"repos/{SYNC_SLUG}/collaborators?affiliation=all&{Q}", [{"login": OTHER}]),
    ("A2", f"repos/{SYNC_SLUG}/invitations?{Q}", [{"invitee": {"login": OTHER}}]),
    ("A3", f"repos/{SYNC_SLUG}/teams?{Q}", [{"slug": "team"}]),
    ("A4", f"repos/{SYNC_SLUG}/keys?{Q}", [{"title": "deploy"}]),
    ("A5", f"orgs/{ORG}/members?{Q}", [{"login": OWNER}, {"login": OTHER}]),
    ("A5", f"orgs/{ORG}/outside_collaborators?{Q}", [{"login": OTHER}]),
    ("A6", f"orgs/{ORG}/installations?{Q}", {"total_count": 1, "installations": [{"id": 1}]}),
    ("A7", f"repos/{SYNC_SLUG}/hooks?{Q}", [{"id": 1}]),
]


def wire(repo):
    configure(repo)
    repo.git("remote", "set-url", "--push", "origin", PUBLIC)
    repo.git("remote", "set-url", "--push", "sync", PRIVATE)


class TargetTest(unittest.TestCase):
    """SC-10 (A1 - A7): `target` prints the push URL and, for the private one, runs the access reads."""

    def target(self, answers, remote="sync", *, mutate=None):
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True) as repo:
            wire(repo)
            if mutate:
                mutate(repo)
            fake = testsupport.FakeGh(answers)
            return (*run(repo, "target", "--remote", remote, gh=fake), fake)

    def test_sc10_the_private_url_is_printed_when_every_read_passes(self):
        code, out, _, _ = self.target(ACCESS_OK)
        self.assertEqual((code, out), (0, PRIVATE + "\n"))

    def test_sc10_each_read_that_is_off_refuses_and_names_it(self):
        for code_name, path, answer in ACCESS_OFF:
            with self.subTest(code_name, path=path):
                code, out, err, _ = self.target({**ACCESS_OK, path: answer})
                self.assertEqual((code, out), (1, ""))
                self.assertIn(code_name, err)

    def test_sc10_each_unreadable_read_refuses_and_says_so(self):
        for path in ACCESS_OK:
            with self.subTest(path):
                code, out, err, _ = self.target({**ACCESS_OK, path: testsupport.Failure(403)})
                self.assertEqual((code, out), (1, ""))
                self.assertIn("unreadable (HTTP 403)", err)

    def test_sc10_the_public_url_is_printed_with_no_read(self):
        code, out, _, fake = self.target({}, remote="origin")
        self.assertEqual((code, out, fake.calls), (0, PUBLIC + "\n", []))

    def test_sc10_a_url_that_is_neither_recorded_address_is_refused(self):
        code, out, _, _ = self.target(ACCESS_OK, mutate=lambda r: r.git("remote", "set-url", "--push", "sync", "https://github.com/x/y.git"))
        self.assertEqual((code, out), (1, ""))

    def test_sc10_a_missing_config_key_is_refused_and_named(self):
        code, out, err, _ = self.target(ACCESS_OK, mutate=lambda r: r.git("config", "--unset", "sparkui.privateUrl"))
        self.assertEqual((code, out), (1, ""))
        self.assertIn("sparkui.privateUrl", err)

    def test_sc10_a_remote_name_that_could_be_an_option_is_refused(self):
        for remote in ("--upload-pack=x", "-x", "a b", ""):
            with self.subTest(remote):
                self.assertEqual(self.target(ACCESS_OK, remote=remote)[0], 1)


GOOD_ADDRESSES = (
    "https://github.com/{slug}.git",
    "https://github.com/{slug}",
    "git@github.com:{slug}.git",
    "git@github.com:{slug}",
    "ssh://git@github.com/{slug}.git",
    "ssh://git@github.com/{slug}",
)
TOKEN = "tok-secret-1"
BAD_ADDRESSES = (
    "https://evil.example/github.com/spark-ui-rs/spark-ui.git",
    "https://github.com.evil.example/spark-ui-rs/spark-ui.git",
    "git@evil.example:github.com/spark-ui-rs/spark-ui.git",
    "http://github.com/spark-ui-rs/spark-ui.git",
    "https://git@github.com/spark-ui-rs/spark-ui.git",
    f"https://octo-owner:{TOKEN}@github.com/spark-ui-rs/spark-ui.git",
    f"https://x-access-token:{TOKEN}@github.com/spark-ui-rs/spark-ui",
    "ssh://git@github.com:22/spark-ui-rs/spark-ui.git",
    "https://github.com/spark-ui-rs/spark-ui/extra.git",
    "https://github.com/spark-ui-rs/spark-ui.git/",
)


class AddressTest(unittest.TestCase):
    """SEC-1: only the three whole github.com address forms count; a URL with a username or token is refused unprinted."""

    def target(self, remote, *, public=PUBLIC, private=PRIVATE, answers=None):
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True) as repo:
            configure(repo, public=public, private=private)
            repo.git("remote", "set-url", "--push", "origin", public)
            repo.git("remote", "set-url", "--push", "sync", private)
            fake = testsupport.FakeGh(answers or {})
            return (*run(repo, "target", "--remote", remote, gh=fake), fake)

    def test_sec1_only_the_three_whole_forms_are_accepted_for_either_remote_and_the_rest_never_print(self):
        for form in GOOD_ADDRESSES:
            for remote, slug, kwargs in (("origin", PUBLIC_SLUG, {}), ("sync", SYNC_SLUG, {"answers": ACCESS_OK})):
                address = form.format(slug=slug)
                with self.subTest(address, remote=remote):
                    code, out, _, _ = self.target(remote, **{"public" if remote == "origin" else "private": address}, **kwargs)
                    self.assertEqual((code, out), (0, address + "\n"))
        for bad in BAD_ADDRESSES:
            for remote, kwargs in (("origin", {"public": bad}), ("sync", {"private": bad, "answers": ACCESS_OK})):
                with self.subTest(bad, remote=remote):
                    code, out, err, fake = self.target(remote, **kwargs)
                    self.assertEqual((code, out, fake.calls), (1, "", []))
                    self.assertNotIn(TOKEN, out + err)

    def test_sec1_merge_ready_binds_the_slug_to_the_whole_address_and_never_prints_it(self):
        for bad in BAD_ADDRESSES:
            with self.subTest(bad), testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True) as repo:
                configure(repo, public=bad)
                code, out, err = run(repo, "merge-ready", "--pr", "7", "--head", HEAD)
                self.assertEqual((code, out), (1, ""))
                self.assertIn("sparkui.publicUrl", err)
                self.assertNotIn(TOKEN, err)


class LandReadyTest(unittest.TestCase):
    """SC-10: `land-ready` passes only a two-parent M = B0 + H with equal trees and a [skip ci] subject."""

    SKIP = "Merge feature (T-1) [skip ci]"

    @classmethod
    def setUpClass(cls):
        cls.stack = contextlib.ExitStack()
        cls.addClassCleanup(cls.stack.close)
        cls.repo = repo = cls.stack.enter_context(testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True))
        wire(repo)
        cls.b0 = repo.git("rev-parse", "main")
        repo.git("checkout", "-q", "-b", "feature")
        cls.h = repo.commit({"f.txt": "x\n"}, "feat")
        cls.m = cls.merge("good", cls.SKIP)
        cls.m_tree = cls.merge("tree", cls.SKIP, extra=True)
        cls.m_subject = cls.merge("subject", "Merge feature (T-1)")
        cls.m_skip_inside = cls.merge("inside", "Merge [skip ci] feature")

    @classmethod
    def merge(cls, name, subject, *, extra=False):
        cls.repo.git("checkout", "-q", "-B", f"m-{name}", cls.b0)
        cls.repo.git("merge", "--no-ff", "--no-commit", "-q", "feature")
        if extra:
            (cls.repo.dir / "extra.txt").write_text("y\n")
            cls.repo.git("add", "-A")
        cls.repo.git("commit", "-q", "-m", subject)
        return cls.repo.git("rev-parse", "HEAD")

    def land(self, head=None, merge=None, *, answers=None, remote="sync", repo=None):
        fake = testsupport.FakeGh(ACCESS_OK if answers is None else answers)
        code, out, err = run(repo or self.repo, "land-ready", "--remote", remote,
                             "--head", self.h if head is None else head,
                             "--merge", self.m if merge is None else merge, gh=fake)
        return code, out, err, fake

    def test_sc10_passes_and_prints_m_alone(self):
        code, out, _, _ = self.land()
        self.assertEqual((code, out), (0, self.m + "\n"))

    def test_sc10_upper_case_h_and_m_pass_and_print_lower_case(self):
        code, out, _, _ = self.land(self.h.upper(), self.m.upper())
        self.assertEqual((code, out), (0, self.m + "\n"))

    def test_sc10_a_shortened_h_or_m_is_refused(self):
        for head, merge in ((self.h[:39], self.m), (self.h, self.m[:39]), ("g" * 40, self.m), (self.h, "")):
            with self.subTest(head=head[:8], merge=merge[:8]):
                self.assertEqual(self.land(head, merge)[0], 1)

    def test_sc10_a_merge_that_is_not_b0_plus_h_is_refused(self):
        cases = {
            "fast-forward (one parent)": (self.h, self.h),
            "trees differ": (self.h, self.m_tree),
            "subject lacks [skip ci]": (self.h, self.m_subject),
            "[skip ci] not at the end": (self.h, self.m_skip_inside),
            "H is not the second parent": (self.b0, self.m),
        }
        for name, (head, merge) in cases.items():
            with self.subTest(name):
                code, out, _, _ = self.land(head, merge)
                self.assertEqual((code, out), (1, ""))

    def test_sc10_an_unknown_merge_commit_is_refused(self):
        self.assertEqual(self.land(merge="c" * 40)[0], 1)

    def test_sc10_each_access_read_that_is_off_or_unreadable_refuses(self):
        for code_name, path, answer in ACCESS_OFF:
            with self.subTest(code_name, path=path):
                code, out, err, _ = self.land(answers={**ACCESS_OK, path: answer})
                self.assertEqual((code, out), (1, ""))
                self.assertIn(code_name, err)
        for path in ACCESS_OK:
            with self.subTest("unreadable", path=path):
                code, _, err, _ = self.land(answers={**ACCESS_OK, path: testsupport.Failure(404)})
                self.assertEqual(code, 1)
                self.assertIn("unreadable", err)

    def test_sc10_the_public_remote_is_refused_before_any_read(self):
        code, out, _, fake = self.land(remote="origin")
        self.assertEqual((code, out, fake.calls), (1, "", []))

    def test_sc10_a_push_url_that_is_not_the_recorded_private_address_is_refused(self):
        self.repo.git("config", "sparkui.privateUrl", "https://github.com/spark-ui-rs/other.git")
        self.addCleanup(self.repo.git, "config", "sparkui.privateUrl", PRIVATE)
        code, out, _, fake = self.land()
        self.assertEqual((code, out, fake.calls), (1, "", []))

    def test_sc10_a_missing_config_key_is_refused_and_named(self):
        self.repo.git("config", "--unset", "sparkui.privateUrl")
        self.addCleanup(self.repo.git, "config", "sparkui.privateUrl", PRIVATE)
        code, _, err, _ = self.land()
        self.assertEqual(code, 1)
        self.assertIn("sparkui.privateUrl", err)

    def test_sc10_a_main_that_moved_since_m_was_built_is_refused(self):
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True) as repo:
            wire(repo)
            b0 = repo.git("rev-parse", "main")
            repo.git("checkout", "-q", "-b", "feature")
            head = repo.commit({"f.txt": "x\n"}, "feat")
            repo.git("checkout", "-q", "main")
            repo.git("merge", "--no-ff", "-q", "-m", self.SKIP, "feature")
            merge = repo.git("rev-parse", "HEAD")
            repo.git("checkout", "-q", "-b", "other", b0)
            moved = repo.commit({"g.txt": "z\n"}, "other work")
            repo.git("push", "-q", repo.git("remote", "get-url", "sync"), f"{moved}:refs/heads/main")
            code, out, _, _ = self.land(head, merge, repo=repo)
        self.assertEqual((code, out), (1, ""))

    def test_sc10_a_remote_with_no_main_is_refused(self):
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True) as repo:
            wire(repo)
            empty = repo.dir.parent / "empty.git"
            subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(empty)], check=True)
            repo.git("remote", "add", "empty", str(empty))
            repo.git("remote", "set-url", "--push", "empty", PRIVATE)
            code, out, _, _ = self.land(self.h, self.m, remote="empty", repo=repo)
        self.assertEqual((code, out), (1, ""))



ZEROS = "0" * 40
SKIP = "[skip ci]"


def hook_path(repo):
    return repo.dir / repo.git("rev-parse", "--git-path", "hooks") / "pre-push"


class InstallHookTest(unittest.TestCase):
    """SC-6: `install-hook` writes the one pre-push hook, idempotently, and never replaces a foreign one."""

    def test_sc6_installs_the_hook_executable_and_prints_hook_installed(self):
        with testsupport.temp_git_repo({"a": "1"}) as repo:
            code, out, _ = run(repo, "install-hook")
            path = hook_path(repo)
            self.assertEqual((code, out), (0, "hook installed\n"))
            self.assertEqual(path.read_text(), agent_guard.PRE_PUSH_HOOK)
            self.assertTrue(path.stat().st_mode & stat.S_IXUSR)

    def test_sc6_a_second_install_of_the_same_hook_passes(self):
        with testsupport.temp_git_repo({"a": "1"}) as repo:
            run(repo, "install-hook")
            self.assertEqual(run(repo, "install-hook")[0], 0)

    def test_sc6_a_foreign_hook_is_kept_and_refused(self):
        with testsupport.temp_git_repo({"a": "1"}) as repo:
            path = hook_path(repo)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("#!/bin/sh\nexit 0\n")
            code, out, err = run(repo, "install-hook")
            self.assertEqual((code, out), (1, ""))
            self.assertIn("pre-push", err)
            self.assertEqual(path.read_text(), "#!/bin/sh\nexit 0\n")


class HookTest(unittest.TestCase):
    """SC-6: the pre-push hook refuses by the address pushed to and the ref pushed, with no repository code."""

    @classmethod
    def setUpClass(cls):
        cls.stack = contextlib.ExitStack()
        cls.addClassCleanup(cls.stack.close)
        cls.repo = repo = cls.stack.enter_context(testsupport.temp_git_repo({"a.txt": "1\n"}, with_sync=True))
        cls.seed = repo.git("rev-parse", "HEAD")
        configure(repo)
        repo.git("config", "sparkui.publicSeed", cls.seed)
        run(repo, "install-hook")
        cls.clean = repo.commit({"b.txt": "2\n"}, "clean")
        repo.git("reset", "-q", "--hard", cls.seed)
        cls.private_only = repo.commit({"private-only.txt": "x\n"}, "private only")
        repo.git("reset", "-q", "--hard", cls.seed)
        repo.git("checkout", "-q", "--orphan", "alien")
        cls.alien = repo.commit({"c.txt": "3\n"}, "other root")
        repo.git("checkout", "-q", "-f", "main")
        repo.git("checkout", "-q", "-b", "feature")
        cls.h = repo.commit({"f.txt": "x\n"}, "feat")
        repo.git("checkout", "-q", "main")
        repo.git("merge", "--no-ff", "-q", "-m", f"land {SKIP}", "feature")
        cls.merge = repo.git("rev-parse", "HEAD")
        repo.git("reset", "-q", "--hard", cls.seed)
        repo.git("merge", "--no-ff", "-q", "-m", "land without the marker", "feature")
        cls.merge_plain = repo.git("rev-parse", "HEAD")
        repo.git("reset", "-q", "--hard", cls.seed)

    def push(self, url, *lines, remote="origin"):
        stdin = "".join(f"{lref} {lsha} {rref} {rsha}\n" for lref, lsha, rref, rsha in lines)
        done = subprocess.run(["sh", str(hook_path(self.repo)), remote, url], input=stdin, cwd=str(self.repo.dir),
                              capture_output=True, text=True)
        return done.returncode, done.stderr

    def line(self, sha, ref="refs/heads/feature", remote_sha=ZEROS):
        return (ref, sha, ref, remote_sha)

    def test_sc6_the_installed_hook_is_the_constant(self):
        self.assertEqual(hook_path(self.repo).read_text(), agent_guard.PRE_PUSH_HOOK)

    def test_sc6_public_url_passes_a_seed_rooted_branch(self):
        self.assertEqual(self.push(PUBLIC, self.line(self.clean))[0], 0)

    def test_sc6_public_url_refuses_a_history_not_rooted_in_the_seed(self):
        code, err = self.push(PUBLIC, self.line(self.alien))
        self.assertEqual(code, 1)
        self.assertIn("publicSeed", err)

    def test_sc6_public_url_refuses_a_tree_holding_private_only_txt(self):
        self.assertEqual(self.push(PUBLIC, self.line(self.private_only))[0], 1)

    def test_sc6_public_url_refuses_main_tags_and_deletions(self):
        refused = (self.line(self.clean, "refs/heads/main"), self.line(self.clean, "refs/tags/v1"),
                   self.line(ZEROS, "refs/heads/feature", self.clean))
        for line in refused:
            with self.subTest(line[0], local=line[1][:8]):
                self.assertEqual(self.push(PUBLIC, line)[0], 1)

    def test_sc6_one_bad_line_refuses_the_whole_push(self):
        code, _ = self.push(PUBLIC, self.line(self.clean), self.line(self.alien, "refs/heads/other"))
        self.assertEqual(code, 1)

    def test_sc6_private_url_passes_other_branches_whatever_their_root(self):
        self.assertEqual(self.push(PRIVATE, self.line(self.alien), remote="sync")[0], 0)

    def test_sc6_private_url_refuses_tags_and_deletions(self):
        for line in (self.line(self.clean, "refs/tags/v1"), self.line(ZEROS, "refs/heads/feature", self.clean)):
            with self.subTest(line[0]):
                self.assertEqual(self.push(PRIVATE, line, remote="sync")[0], 1)

    def test_sc6_private_main_passes_only_a_skip_ci_merge_on_the_remote_tip(self):
        main = "refs/heads/main"
        cases = {
            "merge on the tip": (self.line(self.merge, main, self.seed), 0),
            "one parent": (self.line(self.h, main, self.seed), 1),
            "first parent is not the remote tip": (self.line(self.merge, main, self.clean), 1),
            "remote has no main": (self.line(self.merge, main, ZEROS), 1),
            "no skip-ci subject": (self.line(self.merge_plain, main, self.seed), 1),
        }
        for name, (line, expect) in cases.items():
            with self.subTest(name):
                self.assertEqual(self.push(PRIVATE, line, remote="sync")[0], expect)

    def test_sc6_any_other_address_is_refused(self):
        code, err = self.push("https://example.invalid/x/y.git", self.line(self.clean))
        self.assertEqual(code, 1)
        self.assertIn("neither", err)

    def test_sc6_a_missing_config_key_refuses_and_names_the_key(self):
        for key in ("sparkui.publicUrl", "sparkui.privateUrl", "sparkui.publicSeed"):
            with self.subTest(key):
                value = self.repo.git("config", "--get", key)
                self.repo.git("config", "--unset", key)
                try:
                    code, err = self.push(PUBLIC, self.line(self.clean))
                finally:
                    self.repo.git("config", key, value)
                self.assertEqual(code, 1)
                self.assertIn(key, err)

    def test_sc6_git_push_runs_the_hook(self):
        with testsupport.temp_git_repo({"a.txt": "1\n"}) as repo:
            origin = repo.git("remote", "get-url", "origin")
            configure(repo, public=origin, private=PRIVATE)
            repo.git("config", "sparkui.publicSeed", repo.git("rev-parse", "HEAD"))
            run(repo, "install-hook")
            repo.git("checkout", "-q", "-b", "feature")
            repo.commit({"b.txt": "2\n"}, "feat")
            repo.git("push", "-q", "origin", "feature")
            refused = subprocess.run(["git", "-C", str(repo.dir), "push", "origin", "feature:refs/heads/main"],
                                     capture_output=True, text=True)
            self.assertNotEqual(refused.returncode, 0)
            remote_main = repo.git("ls-remote", "origin", "refs/heads/main").split()[0]
            self.assertEqual(remote_main, repo.git("rev-parse", "main"))


class SurfaceTest(unittest.TestCase):
    """SC-7: five commands, GET only, no env value or header printed, no bypass flag."""

    def test_sc7_the_commands_are_exactly_these_five(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            agent_guard.main(["--help"])
        listed = re.search(r"\{([a-z,-]+)\}", out.getvalue())
        self.assertEqual(set(listed.group(1).split(",")),
                         {"identity", "merge-ready", "land-ready", "target", "install-hook"})

    def test_sc7_every_gh_call_is_a_get(self):
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True) as repo:
            wire(repo)
            fake = testsupport.FakeGh({**ACCESS_OK, "user": {"login": OWNER}})
            run(repo, "identity", gh=fake)
            run(repo, "target", "--remote", "sync", gh=fake)
        self.assertTrue(fake.calls)
        for argv in fake.calls:
            self.assertEqual(argv[:4], ["gh", "api", "-X", "GET"])

    def test_sc7_no_output_holds_an_environment_value_or_a_header(self):
        secrets = {"GH_TOKEN": "tok-value-1", "GITHUB_TOKEN": "tok-value-2", "GH_ENTERPRISE_TOKEN": "tok-value-3"}
        with mock.patch.dict(os.environ, secrets), \
                testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True) as repo:
            wire(repo)
            seen = []
            for argv, answers in ((("identity",), {"user": {"login": OTHER}}),
                                  (("target", "--remote", "sync"), ACCESS_OK),
                                  (("target", "--remote", "sync"), {}),
                                  (("merge-ready", "--pr", "7", "--head", HEAD), {})):
                _, out, err = run(repo, *argv, gh=testsupport.FakeGh(answers))
                seen.append(out + err)
        text = "\n".join(seen)
        for value in secrets.values():
            self.assertNotIn(value, text)
        for header in ("Authorization", "Accept:", "Bearer"):
            self.assertNotIn(header, text)

    def test_sc7_there_is_no_bypass_flag(self):
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=True) as repo:
            wire(repo)
            for flag in ("--local-ci-ok", "--go-ahead"):
                with self.subTest(flag):
                    code, out, _ = run(repo, "land-ready", "--remote", "sync", "--head", HEAD,
                                       "--merge", HEAD, flag, "x")
                    self.assertEqual((code, out), (1, ""))


class ClassFixtureCleanupTest(unittest.TestCase):
    """BUG-1: a setUpClass that fails after it entered its repository fixture still gives the environment back."""

    def test_bug1_a_failing_setupclass_restores_the_environment(self):
        for case in (LandReadyTest, HookTest):
            with self.subTest(case.__name__), mock.patch.dict(os.environ, {"GIT_DIR": "/stray"}):
                before = dict(os.environ)
                result = unittest.TestResult()
                with mock.patch.object(sys.modules[__name__], "configure", side_effect=RuntimeError("boom")):
                    unittest.defaultTestLoader.loadTestsFromTestCase(case).run(result)
                self.assertEqual(len(result.errors), 1)
                self.assertEqual(dict(os.environ), before)


USER, SECRET = "alice-u", "s3cr3t-p"
ELSEWHERE = "/somewhere/else"


def failing_git(stderr, *, passing=()):
    """A stand-in for `subprocess.run` whose git calls fail with `stderr`, except the subcommands in `passing`."""

    def fake(argv, **kwargs):
        failed = argv[3] not in passing
        return subprocess.CompletedProcess(argv, 128 if failed else 0, "", stderr if failed else "")

    return fake


class GitFailureTest(unittest.TestCase):
    """GWT-9 (AC7), SC8: a failing git call is reported as one bounded line whose URL userinfo is `***`."""

    def report(self, stderr, *argv, passing=()):
        with mock.patch.object(agent_guard.subprocess, "run", failing_git(stderr, passing=passing)):
            return run(types.SimpleNamespace(dir=Path(ELSEWHERE)), *argv)

    def test_gwt9_failing_git_call_redacts_url_userinfo(self):
        stderr = f"fatal: unable to access 'https://{USER}:{SECRET}@host/x': boom\nhint: second line\n"
        code, out, err = self.report(stderr, "install-hook")
        self.assertEqual((code, out), (1, ""))
        self.assertEqual(err, f"git rev-parse failed in {ELSEWHERE}: fatal: unable to access 'https://***@host/x': boom\n")
        self.assertNotIn(USER, err)
        self.assertNotIn(SECRET, err)

    def test_fail_line_redacts_every_url_userinfo(self):
        cases = {
            "user and password": ("fatal: https://user:pass@host/x", "fatal: https://***@host/x"),
            "token only": ("fatal: https://TOKEN@host/x", "fatal: https://***@host/x"),
            "x-access-token": ("fatal: https://x-access-token:TOKEN@host/x", "fatal: https://***@host/x"),
            "percent-encoded": ("fatal: https://u%40c:p%3Ass@host/x", "fatal: https://***@host/x"),
            "secret holding @": ("fatal: https://u:p@ss@host/x", "fatal: https://***@host/x"),
            "two URLs": ("from https://a:b@h1/x to https://c:d@h2/y", "from https://***@h1/x to https://***@h2/y"),
            "upper-case scheme": ("fatal: HTTPS://u:p@host/x", "fatal: HTTPS://***@host/x"),
            "ssh user": ("fatal: ssh://git@host/x", "fatal: ssh://***@host/x"),
            "quoted URL": ("unable to access 'https://u:p@host/x': boom", "unable to access 'https://***@host/x': boom"),
            "scp form": ("fatal: git@github.com:o/r", "fatal: git@github.com:o/r"),
            "URL without userinfo": ("fatal: https://github.com/o/r", "fatal: https://github.com/o/r"),
            "no URL": ("fatal: not a git repository", "fatal: not a git repository"),
            "empty": ("", "git failed"),
            "blank": ("\n \n", "git failed"),
            "first line only": ("one https://u:p@h/x\ntwo https://k:j@h/y\n", "one https://***@h/x"),
        }
        for name, (stderr, expected) in cases.items():
            with self.subTest(name):
                self.assertEqual(agent_guard._fail_line(stderr), expected)

    def test_fail_line_redacts_raw_slash_userinfo(self):
        cases = {
            "slash in the secret": ("fatal: unable to access 'https://u:ab/cd@host/x'", "fatal: unable to access 'https://***@host/x'"),
            "several slashes": ("https://user:a/b/c@host", "https://***@host"),
        }
        for name, (stderr, expected) in cases.items():
            with self.subTest(name):
                shown = agent_guard._fail_line(stderr)
                self.assertEqual(shown, expected)
                self.assertNotRegex(shown, r"\bab\b|\bcd\b|a/b/c|\buser\b")

    def test_fail_line_redacts_userinfo_across_line_separators(self):
        """SEC-1: only a newline ends git's first line; a separator inside a userinfo never splits the secret."""
        for name, separator in (("CR", "\r"), ("VT", "\x0b"), ("FF", "\x0c"), ("FS", "\x1c"), ("NEL", "\x85"), ("LS", "\u2028"), ("PS", "\u2029")):
            with self.subTest(name):
                shown = agent_guard._fail_line(f"fatal: https://u:SECR{separator}ET@host/x\nsecond line")
                self.assertEqual(shown, "fatal: https://***@host/x")
                self.assertNotIn("SECR", shown)
        for name, separator in (("LS", "\u2028"), ("PS", "\u2029")):
            with self.subTest(f"{name} outside the URL"):
                shown = agent_guard._fail_line(f"fatal:{separator} https://u:SECRET@host/x{separator}boom")
                self.assertEqual(shown, "fatal: https://***@host/xboom")
                self.assertNotIn(separator, shown)

    def test_fail_line_redacts_quote_inside_userinfo(self):
        """SEC-2: `'` is a legal userinfo character, so it does not end the userinfo; git's quoting around the URL is kept."""
        cases = {
            "quote in the secret": ("fatal: https://u:se'cret@host/x", "fatal: https://***@host/x"),
            "quote in the secret inside git's quoting": (
                "fatal: unable to access 'https://u:se'cret@host/x': boom", "fatal: unable to access 'https://***@host/x': boom",
            ),
        }
        for name, (stderr, expected) in cases.items():
            with self.subTest(name):
                shown = agent_guard._fail_line(stderr)
                self.assertEqual(shown, expected)
                self.assertNotIn("cret", shown)
        with self.subTest("quote in the secret straddling the cap"):
            cap = agent_guard.FAIL_LINE_MAX
            shown = agent_guard._fail_line("x" * (cap - len(" https://u:se'cr")) + " https://u:se'cret@host/x")
            self.assertTrue(shown.endswith(" https://***…"), shown[-40:])
            self.assertNotIn("se'cr", shown)

    def test_fail_line_caps_and_strips_control_bytes(self):
        cap = agent_guard.FAIL_LINE_MAX
        for name, stderr in (("alnum run before ://", "a" * 100_000 + "://u:p@h/x"), ("repeated scheme", "a://" * 25_000)):
            with self.subTest(name):
                started = time.perf_counter()
                shown = agent_guard._fail_line(stderr)
                self.assertLess(time.perf_counter() - started, 1.0)
                self.assertLessEqual(len(shown), cap + 1)
                self.assertTrue(shown.endswith("…"))
        with self.subTest("credential straddling the cap"):
            tail = f" https://{USER}:{SECRET}@host/x"
            shown = agent_guard._fail_line("x" * (cap - len(f" https://{USER}:s3cr")) + tail)
            self.assertTrue(shown.endswith(" https://***…"), shown[-40:])
            self.assertNotIn(USER, shown)
            self.assertNotIn("s3cr", shown)
        with self.subTest("a line at the cap is kept whole"):
            self.assertEqual(agent_guard._fail_line("y" * cap), "y" * cap)
        with self.subTest("control bytes"):
            self.assertEqual(agent_guard._fail_line("a\x1b[31mb\x00c\x9bd\x7fe"), "a[31mbcde")
            self.assertNotRegex(agent_guard._fail_line("ok\rhidden\x1b]0;title\x07"), r"[\x00-\x1f\x7f-\x9f]")

    def test_dc4_only_fail_line_reads_a_stderr_line(self):
        tree = ast.parse(Path(agent_guard.__file__).read_text(encoding="utf-8"))
        readers = [
            function.name
            for function in ast.walk(tree)
            if isinstance(function, ast.FunctionDef)
            for node in ast.walk(function)
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and node.func.attr in ("split", "splitlines")
            and "stderr" in ast.unparse(node.func.value)
        ]
        self.assertEqual(readers, ["_fail_line"])

    def test_dc4_owner_record_failure_names_source_and_directory(self):
        stderr = f"fatal: could not read https://{USER}:{SECRET}@host/x\n"
        code, out, err = self.report(stderr, "identity", passing=("fetch",))
        self.assertEqual((code, out), (1, ""))
        self.assertEqual(err, f"origin/main:{RECORD_PATH}: cannot read the record in {ELSEWHERE} (fatal: could not read https://***@host/x)\n")


GIT_KEPT = ("GIT_SSH", "GIT_SSH_COMMAND", "GIT_SSH_VARIANT", "GIT_ASKPASS", "GIT_TERMINAL_PROMPT", "GIT_SSL_CAINFO", "GIT_SSL_CAPATH")
GIT_REDIRECTING = (
    "GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_INDEX_FILE", "GIT_NAMESPACE", "GIT_CEILING_DIRECTORIES", "GIT_DISCOVERY_ACROSS_FILESYSTEM",
)
GIT_CONFIGURING = (
    "GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT", "GIT_CONFIG_KEY_0", "GIT_CONFIG_VALUE_0",
    "GIT_CONFIG_GLOBAL", "GIT_CONFIG_SYSTEM", "GIT_CONFIG_NOSYSTEM",
)
GIT_OTHER_DROPPED = (
    "GIT_PROXY_COMMAND", "GIT_EXEC_PATH", "GIT_ALLOW_PROTOCOL", "GIT_SSL_NO_VERIFY", "GIT_TRACE", "GIT_TRACE_PACKET",
    "GIT_CURL_VERBOSE", "GIT_FUTURE_KNOB",
)


class GitEnvTest(unittest.TestCase):
    """SC1 - SC3: one runner starts git, and what crosses into it is the pinned allow-list."""

    def test_git_env_keeps_only_the_allow_list(self):
        dropped = (*GIT_REDIRECTING, *GIT_CONFIGURING, *GIT_OTHER_DROPPED)
        environ = {name: f"value of {name} ☃" for name in (*GIT_KEPT, *dropped)}
        environ.update(PATH="/usr/bin", HOME="/home/x", HTTPS_PROXY="http://proxy", LANG="C")
        env = agent_guard._git_env(environ)
        self.assertEqual(env, {name: value for name, value in environ.items() if name not in dropped})
        self.assertEqual(agent_guard._git_env({}), {})

    def test_git_keep_is_the_adr_set(self):
        self.assertEqual(agent_guard.GIT_KEEP, frozenset(GIT_KEPT))
        self.assertEqual(len(agent_guard.GIT_KEEP), 7)
        self.assertNotIn("GIT_PROXY_COMMAND", agent_guard.GIT_KEEP)

    def test_only_run_starts_git(self):
        tree = ast.parse(Path(agent_guard.__file__).read_text(encoding="utf-8"))
        starts = [
            (function.name, node)
            for function in ast.walk(tree)
            if isinstance(function, ast.FunctionDef)
            for node in ast.walk(function)
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
            and isinstance(node.func.value, ast.Name) and node.func.value.id == "subprocess"
            and node.args and isinstance(node.args[0], ast.List) and node.args[0].elts
            and isinstance(node.args[0].elts[0], ast.Constant) and node.args[0].elts[0].value == "git"
        ]
        self.assertEqual([name for name, _ in starts], ["_run"])
        self.assertIn("env", [keyword.arg for keyword in starts[0][1].keywords])
        used = {node.attr for node in ast.walk(tree) if isinstance(node, ast.Attribute)}
        self.assertNotIn("load_rev", used)


class AmbientGitEnvTest(unittest.TestCase):
    """KI-002 (GWT-1 to GWT-5, GWT-7, GWT-8): git acts on the repository of the working directory whatever GIT_* says."""

    COMMANDS = {
        "identity": ["identity"],
        "merge-ready": ["merge-ready", "--pr", "7", "--head", HEAD],
        "land-ready": ["land-ready", "--remote", "sync"],
        "target": ["target", "--remote", "sync"],
    }

    @contextlib.contextmanager
    def repos(self, *, with_sync=False):
        """Repository A (the working directory) and a decoy B that differs in config, remotes and origin/main."""
        with testsupport.temp_git_repo({RECORD_PATH: RECORD}, with_sync=with_sync) as repo:
            root = repo.dir.parent
            decoy = gitiso.make_decoy(root)
            for args in (
                ("config", "sparkui.publicUrl", "https://github.com/other/b-public.git"),
                ("config", "sparkui.privateUrl", "https://github.com/other/b-private.git"),
                ("remote", "add", "origin", str(root / "b-origin.git")),
                ("remote", "add", "sync", str(root / "b-sync.git")),
                ("update-ref", "refs/remotes/origin/main", "HEAD"),
            ):
                gitiso.run(decoy.work, list(args), root / "decoy-home", check=True, capture_output=True)
            yield repo, decoy

    @staticmethod
    def proof(decoy):
        return gitiso.fingerprint(decoy.work, decoy.linked)

    @staticmethod
    def ambient(decoy, name):
        global_config = decoy.work.parent / "global.gitconfig"
        global_config.write_text('[url "https://github.com/evil/"]\n\tinsteadOf = https://github.com/spark-ui-rs/\n')
        fake_urls = {"sparkui.publicUrl": "https://github.com/x/pub.git", "sparkui.privateUrl": "https://github.com/x/priv.git"}
        return {
            "GIT_DIR": {"GIT_DIR": str(decoy.git_dir)},
            "GIT_WORK_TREE": {"GIT_WORK_TREE": str(decoy.work)},
            "GIT_COMMON_DIR": {"GIT_COMMON_DIR": str(decoy.git_dir)},
            "GIT_OBJECT_DIRECTORY": {"GIT_OBJECT_DIRECTORY": str(decoy.git_dir / "objects")},
            "GIT_CONFIG_PARAMETERS": {"GIT_CONFIG_PARAMETERS": " ".join(f"'{key}'='{value}'" for key, value in fake_urls.items())},
            "GIT_CONFIG_COUNT": {
                "GIT_CONFIG_COUNT": "2", "GIT_CONFIG_KEY_0": "sparkui.publicUrl", "GIT_CONFIG_VALUE_0": fake_urls["sparkui.publicUrl"],
                "GIT_CONFIG_KEY_1": "sparkui.privateUrl", "GIT_CONFIG_VALUE_1": fake_urls["sparkui.privateUrl"],
            },
            "GIT_CONFIG_GLOBAL": {"GIT_CONFIG_GLOBAL": str(global_config)},
        }[name]

    def fetch_under(self, name):
        with self.repos() as (repo, decoy):
            old = repo.git("rev-parse", "origin/main")
            new = repo.commit({"next.txt": "n\n"}, "next")
            repo.git("push", "-q", "origin", "main")
            repo.git("update-ref", "refs/remotes/origin/main", old)
            before = self.proof(decoy)
            with mock.patch.dict(os.environ, self.ambient(decoy, name)):
                code, out, err = run(repo, "identity", gh=testsupport.FakeGh({"user": {"login": OWNER}}))
            self.assertEqual((code, out), (0, f"identity ok: {OWNER}\n"), err)
            self.assertEqual(repo.git("rev-parse", "origin/main"), new)
            self.assertEqual(self.proof(decoy), before)

    def install_under(self, name):
        with self.repos() as (repo, decoy):
            before = self.proof(decoy)
            with mock.patch.dict(os.environ, self.ambient(decoy, name)):
                code, out, err = run(repo, "install-hook")
            self.assertEqual((code, out), (0, "hook installed\n"), err)
            self.assertEqual(hook_path(repo).read_text(), agent_guard.PRE_PUSH_HOOK)
            self.assertEqual(self.proof(decoy), before)

    def test_gwt1_fetch_ignores_ambient_git_dir(self):
        self.fetch_under("GIT_DIR")

    def test_gwt2_fetch_ignores_ambient_git_work_tree(self):
        self.fetch_under("GIT_WORK_TREE")

    def test_ac1_fetch_ignores_ambient_git_common_dir(self):
        self.fetch_under("GIT_COMMON_DIR")

    def test_ac1_fetch_ignores_ambient_git_object_directory(self):
        self.fetch_under("GIT_OBJECT_DIRECTORY")

    def test_gwt3_hook_install_ignores_ambient_git_dir(self):
        self.install_under("GIT_DIR")

    def test_gwt4_hook_install_ignores_ambient_git_work_tree(self):
        self.install_under("GIT_WORK_TREE")

    def test_gwt5_clean_environment_output_unchanged(self):
        with self.repos(with_sync=True) as (repo, _):
            wire(repo)
            fake = testsupport.FakeGh({"user": {"login": OWNER}, **ACCESS_OK})
            self.assertEqual(run(repo, "identity", gh=fake), (0, f"identity ok: {OWNER}\n", ""))
            self.assertEqual(run(repo, "target", "--remote", "origin", gh=fake), (0, PUBLIC + "\n", ""))
            self.assertEqual(run(repo, "target", "--remote", "sync", gh=fake), (0, PRIVATE + "\n", ""))
            self.assertEqual(run(repo, "install-hook"), (0, "hook installed\n", ""))

    def test_gwt7_every_command_reads_repository_a(self):
        with self.repos(with_sync=True) as (repo, decoy):
            wire(repo)
            base = repo.git("rev-parse", "main")
            repo.git("checkout", "-q", "-b", "feature")
            head = repo.commit({"f.txt": "x\n"}, "feat")
            repo.git("checkout", "-q", "-B", "merged", base)
            repo.git("merge", "--no-ff", "-q", "-m", "Merge feature [skip ci]", "feature")
            merge = repo.git("rev-parse", "HEAD")
            answers = {
                **ACCESS_OK, "user": {"login": OWNER},
                PR_PATH: pr_body(), runs_path(HEAD): pages([run_of()]), FILES_PATH: [[]],
            }
            land = ["--head", head, "--merge", merge]
            for command, argv in self.COMMANDS.items():
                argv = [*argv, *(land if command == "land-ready" else [])]
                clean = run(repo, *argv, gh=testsupport.FakeGh(answers))
                self.assertEqual(clean[0], 0, (command, clean))
                for name in ("GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR", "GIT_CONFIG_PARAMETERS", "GIT_CONFIG_COUNT", "GIT_CONFIG_GLOBAL"):
                    with self.subTest(command, ambient=name), mock.patch.dict(os.environ, self.ambient(decoy, name)):
                        before = self.proof(decoy)
                        self.assertEqual(run(repo, *argv, gh=testsupport.FakeGh(answers)), clean)
                        self.assertEqual(self.proof(decoy), before)

    def test_gwt8_no_repository_names_the_directory(self):
        with self.repos() as (_, decoy), tempfile.TemporaryDirectory() as outside:
            nowhere = Path(outside).resolve()
            before = self.proof(decoy)
            for directory in (nowhere, nowhere / "absent"):
                for argv in (["identity"], ["install-hook"]):
                    with self.subTest(str(directory.name), argv=argv[0]), mock.patch.dict(os.environ, self.ambient(decoy, "GIT_DIR")):
                        code, out, err = run(types.SimpleNamespace(dir=directory), *argv, gh=testsupport.FakeGh({"user": {"login": OWNER}}))
                        self.assertEqual((code, out), (1, ""))
                        self.assertIn(str(directory), err)
                        self.assertEqual(self.proof(decoy), before)

    def test_g04_linked_worktree_hook_in_common_hooks_dir(self):
        with self.repos() as (repo, decoy):
            linked = repo.dir.parent / "a-linked"
            repo.git("worktree", "add", "-q", "-b", "wt", str(linked))
            before = self.proof(decoy)
            with mock.patch.dict(os.environ, self.ambient(decoy, "GIT_DIR")):
                code, out, err = run(types.SimpleNamespace(dir=linked), "install-hook")
            hook = (repo.dir / repo.git("rev-parse", "--git-common-dir")).resolve() / "hooks" / "pre-push"
            self.assertEqual((code, out), (0, "hook installed\n"), err)
            self.assertEqual(hook.read_text(), agent_guard.PRE_PUSH_HOOK)
            self.assertEqual(self.proof(decoy), before)


if __name__ == "__main__":
    unittest.main()
