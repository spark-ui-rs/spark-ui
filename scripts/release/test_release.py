"""Tests of release.py: guard, checks, publish and bump of the Release button (T-000028)."""

from __future__ import annotations

import contextlib
import io
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import release  # first: it puts scripts/ci on sys.path for the two imports below
import maintainers
import testsupport
import crates
import tiny_workspace

OWNER = "octo-owner"
RECORD = f'owner = "{OWNER}"\nmaintainers = ["{OWNER}", "octo-helper"]\n'
SHA = "a" * 40


def environ(**override):
    return {"GITHUB_REF": "refs/heads/main", "GITHUB_TRIGGERING_ACTOR": OWNER, "GITHUB_SHA": SHA, **override}


def owner_of(login=OWNER):
    return lambda sha: login


def never_called(sha):
    raise AssertionError("the maintainer record was read before the ref was refused")


class GuardTest(unittest.TestCase):
    def test_gwt9_guard_refuses_another_ref_before_any_call(self):
        refs = ("refs/heads/feature/x", "refs/heads/main2", "refs/heads/main/", "refs/heads/Main", "refs/tags/v0.6.0-preview.1",
                "refs/pull/1/merge", "main", " refs/heads/main", "refs/heads/main\n", "")
        for ref in refs:
            with self.subTest(ref), self.assertRaises(release.ReleaseError) as caught:
                release.run_guard(environ(GITHUB_REF=ref), never_called)
            self.assertIn("main", str(caught.exception))
        with self.assertRaises(release.ReleaseError):
            release.run_guard({k: v for k, v in environ().items() if k != "GITHUB_REF"}, never_called)

    def test_gwt14_guard_refuses_an_actor_who_is_not_the_owner(self):
        with testsupport.temp_git_repo({".github/maintainers.toml": RECORD}) as repo:
            head = repo.git("rev-parse", "HEAD")

            def load_owner(sha):
                return maintainers.load_rev(sha, repo.dir).owner

            release.run_guard(environ(GITHUB_SHA=head), load_owner)
            for actor in ("octo-helper", "someone-else", "", f"{OWNER}-2", f" {OWNER}"):
                with self.subTest(actor), self.assertRaises(release.ReleaseError) as caught:
                    release.run_guard(environ(GITHUB_SHA=head, GITHUB_TRIGGERING_ACTOR=actor), load_owner)
                self.assertIn("owner", str(caught.exception))

    def test_sc4_guard_exact_ref_and_triggering_actor_case_insensitive(self):
        release.guard("refs/heads/main", OWNER, OWNER)
        release.guard("refs/heads/main", OWNER.upper(), OWNER)
        release.guard("refs/heads/main", OWNER, OWNER.title())
        for ref, actor, owner in (("refs/heads/main", "", OWNER), ("refs/heads/main", OWNER, ""), ("refs/heads/dev", OWNER, OWNER),
                                  ("refs/heads/main", f"{OWNER}\n", OWNER), ("refs/heads/main", None, OWNER), (None, OWNER, OWNER)):
            with self.subTest(ref=ref, actor=actor, owner=owner), self.assertRaises(release.ReleaseError):
                release.guard(ref, actor, owner)
        with self.assertRaises(release.ReleaseError):
            release.run_guard(environ(GITHUB_ACTOR=OWNER, GITHUB_TRIGGERING_ACTOR="someone-else"), owner_of())
        with self.assertRaises(release.ReleaseError):
            release.run_guard({k: v for k, v in environ().items() if k != "GITHUB_TRIGGERING_ACTOR"}, owner_of())

    def test_sc4_an_unreadable_record_or_a_bad_sha_stops_the_guard(self):
        def broken(sha):
            raise maintainers.MaintainersError("x:0 — cannot read the record → a readable file")

        with self.assertRaises(release.ReleaseError):
            release.run_guard(environ(), broken)
        for sha in ("", "main", "A" * 40, "a" * 39, f"{SHA}\n"):
            with self.subTest(sha), self.assertRaises(release.ReleaseError):
                release.run_guard(environ(GITHUB_SHA=sha), never_called)


class ValidatorTest(unittest.TestCase):
    def test_sc6_version_sha_and_release_id_validated_before_use(self):
        self.assertEqual(release.valid_version("0.6.0-preview.1"), "0.6.0-preview.1")
        self.assertEqual(release.valid_sha(SHA), SHA)
        for version in ("0.6.0", "v0.6.0-preview.1", "0.6.0-preview.1\n", " 0.6.0-preview.1", "0.6.0-preview.01", "0.6.0-rc.1",
                        "0.6.0-preview.1/../../x", "../x", "0.6.0-preview.1;ls", "", None, 6):
            with self.subTest(version), self.assertRaises(release.ReleaseError):
                release.valid_version(version)
        for sha in ("", "main", "HEAD", "A" * 40, "a" * 39, "a" * 41, f"{SHA}\n", f" {SHA}", "g" * 40, None):
            with self.subTest(sha), self.assertRaises(release.ReleaseError):
                release.valid_sha(sha)

    def test_sc6_a_stable_version_is_named_out_of_scope(self):
        with self.assertRaises(release.ReleaseError) as caught:
            release.valid_version("0.6.0")
        self.assertIn("stable releases are out of scope (T-000028)", str(caught.exception))


LEGS = ("Measure (ubuntu-24.04)", "Measure (macos-15)", "Measure (windows-2025)", "Skia (windows-2025)")


def run(run_id, status="completed", conclusion="success"):
    return {"id": run_id, "status": status, "conclusion": conclusion, "head_sha": SHA}


def legs(**conclusions):
    return [{"name": name, "conclusion": conclusions.get(name, "success")} for name in LEGS]


class BaselineStateTest(unittest.TestCase):
    def test_gwt2_baseline_not_green_fails_naming_the_state(self):
        self.assertIsNone(release.baseline_state([run(5)], legs()))
        self.assertIsNone(release.baseline_state([run(5), run(3, conclusion="failure")], legs()))
        table = (
            ([], [], "no Baseline run on this commit"),
            ([run(5, "queued", None)], [], "Baseline run is queued"),
            ([run(5, "in_progress", None)], legs(), "Baseline run is in_progress"),
            ([run(5, conclusion="failure")], legs(), "Baseline run concluded failure"),
            ([run(5, conclusion="cancelled")], legs(), "Baseline run concluded cancelled"),
            ([run(5, conclusion="skipped")], legs(), "Baseline run concluded skipped"),
            ([run(5)], legs(**{"Measure (macos-15)": "skipped"}), "Baseline job Measure (macos-15) is skipped"),
            ([run(5)], legs(**{"Skia (windows-2025)": "failure"}), "Baseline job Skia (windows-2025) is failure"),
            ([run(5)], legs()[:2], "Baseline job Measure (windows-2025) is missing"),
            ([run(5)], [], "Baseline job Measure (ubuntu-24.04) is missing"),
            ([run(3), run(7, conclusion="failure")], legs(), "Baseline run concluded failure"),
            ([run(7, "in_progress", None), run(3)], legs(), "Baseline run is in_progress"),
        )
        for runs, jobs, state in table:
            with self.subTest(state):
                self.assertEqual(release.baseline_state(runs, jobs), state)

    def test_gwt2_the_newest_run_is_the_one_with_the_highest_id_whatever_the_order(self):
        runs = [run(3), run(9, conclusion="failure"), run(5)]
        self.assertEqual(release.newest_run(runs)["id"], 9)
        self.assertEqual(release.newest_run(list(reversed(runs)))["id"], 9)
        self.assertIsNone(release.newest_run([]))


REPO = "spark-ui-rs/spark-ui"
VERSION = "0.6.0-preview.1"
TAG = f"v{VERSION}"
RUNS = f"repos/{REPO}/actions/workflows/baseline.yml/runs?head_sha={SHA}&per_page=100"
JOBS = f"repos/{REPO}/actions/runs/5/jobs?per_page=100"
TAG_REF = f"repos/{REPO}/git/ref/tags/{TAG}"
RELEASES = f"repos/{REPO}/releases?per_page=100"
CHANGELOG = f"# Changelog\n\n## [Unreleased]\n\n## [{VERSION}]\n\n- the workspace\n"
GATE_LINE = "no published baseline release: the gate compares nothing until the first public release is the baseline."


def api(**override):
    """A FakeGhApi where Baseline is green on SHA and the tag, release and draft are absent."""
    answers = {("GET", RUNS): {"workflow_runs": [run(5)]}, ("GET", JOBS): {"jobs": legs()}, ("GET", RELEASES): [[]]}
    answers.update({("GET", path): answer for path, answer in override.items()})
    return testsupport.FakeGhApi(answers)


class FakeRun:
    """Stands in for `subprocess.run` for the local scripts: answers by (script file, arguments) with (exit, stdout, stderr)."""

    def __init__(self, **answers):
        self.answers = {tuple(key.split()): answer for key, answer in answers.items()}
        self.calls = []

    def __call__(self, argv, **kwargs):
        self.calls.append((argv, kwargs))
        exit_code, out, err = self.answers.get((Path(argv[1]).name, *argv[2:]), (0, "", ""))
        return subprocess.CompletedProcess(argv, exit_code, out, err)


def checked(*, gh=None, local=None, version=VERSION, changelog=CHANGELOG):
    gh = gh or api()
    local = local or FakeRun(**{"semver_checks.py": (0, GATE_LINE + "\n", "")})
    with contextlib.redirect_stdout(io.StringIO()) as printed:
        failures = release.check(REPO, SHA, version, changelog_text=changelog, run=local, gh=gh)
    return failures, printed.getvalue(), gh, local


def named(failures):
    return [(failure.check, failure.state) for failure in failures]


class CheckTest(unittest.TestCase):
    def test_gwt3_crates_check_and_readme_failures_are_named(self):
        self.assertEqual(named(checked()[0]), [])
        local = FakeRun(**{
            "crates.py check": (1, "", "error: 2 problems:\n  a\n  b\n"),
            "crates.py readme --check": (1, "", "error: README.md is stale\n"),
            "semver_checks.py": (0, GATE_LINE, ""),
        })
        self.assertEqual(
            named(checked(local=local)[0]),
            [("crates.py check", "error: 2 problems:"), ("crates.py readme --check", "error: README.md is stale")],
        )

    def test_gwt4_api_gate_compares_nothing_for_every_preview_and_exit_1_fails(self):
        for version in ("0.6.0-preview.1", "0.6.0-preview.2", "0.7.0-preview.12"):
            with self.subTest(version):
                local = FakeRun(**{"semver_checks.py": (0, GATE_LINE + "\n", "")})
                failures, printed, _, _ = checked(local=local, version=version, changelog=CHANGELOG.replace(VERSION, version))
                self.assertEqual([f for f in failures if f.check.startswith("API gate")], [])
                self.assertIn("compares nothing", printed)
                gate = [argv for argv, _ in local.calls if Path(argv[1]).name == "semver_checks.py"]
                self.assertEqual(len(gate), 1)
                self.assertNotIn("--baseline-rev", gate[0])
                self.assertEqual(len(gate[0]), 2)
        for exit_code, expected in ((1, "API gate: breaking change"), (2, "API gate: error"), (139, "API gate: error")):
            with self.subTest(exit_code):
                local = FakeRun(**{"semver_checks.py": (exit_code, "", f"error: boom {exit_code}\n")})
                self.assertEqual(named(checked(local=local)[0]), [(expected, f"semver_checks.py exit {exit_code}")])

    def test_gwt2_baseline_failures_are_named_and_a_read_error_fails_closed(self):
        failures = checked(gh=api(**{RUNS: {"workflow_runs": []}}))[0]
        self.assertEqual(named(failures), [("Baseline", "no Baseline run on this commit")])
        other = {"workflow_runs": [{**run(9, conclusion="failure"), "head_sha": "b" * 40}, run(5)]}
        self.assertEqual(named(checked(gh=api(**{RUNS: other}))[0]), [])
        failures = checked(gh=api(**{RUNS: testsupport.Failure(403)}))[0]
        self.assertEqual([failure.check for failure in failures], ["Baseline"])
        self.assertIn("HTTP 403", failures[0].state)
        failures = checked(gh=api(**{JOBS: {"jobs": legs(**{"Measure (macos-15)": "skipped"})}}))[0]
        self.assertEqual(named(failures), [("Baseline", "Baseline job Measure (macos-15) is skipped")])

    def test_gwt5_a_missing_changelog_section_is_a_failure_naming_the_version(self):
        failures = checked(changelog="## [Unreleased]\n\n- x\n")[0]
        self.assertEqual([failure.check for failure in failures], ["CHANGELOG"])
        self.assertIn(VERSION, failures[0].state)

    def test_gwt6_existing_tag_release_or_draft_fails_and_writes_nothing(self):
        tag_there = {"ref": f"refs/tags/{TAG}", "object": {"sha": SHA, "type": "commit"}}
        listed = lambda **release: [[{"id": 3, "tag_name": TAG, "draft": False, **release}]]
        cases = (
            ({TAG_REF: tag_there}, [("tag", f"{TAG} already exists")]),
            ({RELEASES: listed()}, [("release", f"a release {TAG} already exists")]),
            ({RELEASES: listed(draft=True)}, [("release", f"a draft release {TAG} already exists")]),
            ({RELEASES: [[{"id": 4, "tag_name": "v0.5.0", "draft": False}], listed()[0]]}, [("release", f"a release {TAG} already exists")]),
            ({TAG_REF: tag_there, RELEASES: listed(draft=True)}, [("tag", f"{TAG} already exists"), ("release", f"a draft release {TAG} already exists")]),
        )
        for override, expected in cases:
            with self.subTest(expected):
                failures, _, gh, _ = checked(gh=api(**override))
                self.assertEqual(named(failures), expected)
                self.assertEqual(gh.writes(), [])
        for path in (TAG_REF, RELEASES):
            failures = checked(gh=api(**{path: testsupport.Failure(500)}))[0]
            self.assertEqual(len(failures), 1)
            self.assertIn("HTTP 500", failures[0].state)

    def test_gwt10_check_collects_every_failure_in_order_and_writes_nothing(self):
        local = FakeRun(**{"crates.py check": (1, "", "error: a\n"), "crates.py readme --check": (1, "", "error: b\n"), "semver_checks.py": (1, "", "")})
        gh = api(**{RUNS: {"workflow_runs": []}, TAG_REF: {"object": {"sha": SHA}}})
        failures, _, gh, _ = checked(gh=gh, local=local, changelog="")
        self.assertEqual([failure.check for failure in failures],
                         ["Baseline", "crates.py check", "crates.py readme --check", "API gate: breaking change", "CHANGELOG", "tag"])
        self.assertEqual(gh.writes(), [])
        lines = [release.failure_line(VERSION, SHA, failure) for failure in failures]
        self.assertEqual(lines[0], f"release {VERSION} of {SHA}: Baseline — no Baseline run on this commit")

    def test_sc6_a_stable_version_fails_the_check_and_forms_no_name_from_it(self):
        failures, _, gh, _ = checked(version="0.6.0")
        self.assertEqual(named(failures), [("version", "stable releases are out of scope (T-000028)")])
        self.assertEqual([call.path for call in gh.calls], [RUNS, JOBS])
        with self.assertRaises(release.ReleaseError):
            release.check(REPO, "main", VERSION, changelog_text=CHANGELOG, run=FakeRun(), gh=api())

    def test_sc14_errors_reduced_to_first_line_no_token(self):
        local = FakeRun(**{"crates.py check": (1, "", "error: bad\nGH_TOKEN=ghs_secretvalue\n"), "semver_checks.py": (0, GATE_LINE, "")})
        with mock.patch.dict(os.environ, {"GH_TOKEN": "ghs_secretvalue", "GITHUB_TOKEN": "ghs_secretvalue", "KEEP": "1"}):
            failures, _, _, local = checked(local=local)
        self.assertEqual(named(failures), [("crates.py check", "error: bad")])
        for _, kwargs in local.calls:
            self.assertNotIn("GH_TOKEN", kwargs["env"])
            self.assertNotIn("GITHUB_TOKEN", kwargs["env"])
            self.assertEqual(kwargs["env"].get("KEEP"), "1")
        self.assertNotIn("ghs_secretvalue", " ".join(release.failure_line(VERSION, SHA, failure) for failure in failures))


RELEASE_ID = 77
POST_RELEASE = f"repos/{REPO}/releases"
THE_RELEASE = f"repos/{REPO}/releases/{RELEASE_ID}"
THE_TAG = f"repos/{REPO}/git/refs/tags/{TAG}"
ON_H = {"ref": f"refs/tags/{TAG}", "object": {"sha": SHA, "type": "commit"}}
ELSEWHERE = {"ref": f"refs/tags/{TAG}", "object": {"sha": "c" * 40, "type": "commit"}}
ABSENT = testsupport.Failure(404)


def in_turn(*answers):
    """An answer that changes call by call; the last one repeats."""
    remaining = list(answers)
    return lambda _stdin: remaining.pop(0) if len(remaining) > 1 else remaining[0]


def publishing(*, tag_after=ON_H, tag_before=ABSENT, answers=None):
    table = {
        ("GET", TAG_REF): in_turn(tag_before, tag_after),
        ("GET", RELEASES): [[]],
        ("POST", POST_RELEASE): {"id": RELEASE_ID},
        ("PATCH", THE_RELEASE): {},
        ("DELETE", THE_RELEASE): None,
        ("DELETE", THE_TAG): None,
    }
    table.update(answers or {})
    return testsupport.FakeGhApi(table)


def wrote(gh):
    return [(call.method, call.path) for call in gh.writes()]


class PublishTest(unittest.TestCase):
    def publish(self, gh):
        return release.publish(REPO, SHA, VERSION, changelog_text=CHANGELOG, gh=gh)

    def test_gwt7_draft_then_publish_prerelease_on_h_with_section_body(self):
        gh = publishing()
        self.publish(gh)
        self.assertEqual(wrote(gh), [("POST", POST_RELEASE), ("PATCH", THE_RELEASE)])
        draft = json.loads(gh.writes()[0].stdin)
        self.assertEqual(draft, {"tag_name": TAG, "target_commitish": SHA, "name": TAG, "body": "- the workspace",
                                 "prerelease": True, "draft": True, "make_latest": "false"})
        self.assertEqual(json.loads(gh.writes()[1].stdin), {"draft": False})
        self.assertEqual([call.method for call in gh.calls], ["GET", "GET", "POST", "PATCH", "GET"])

    def test_gwt10_publish_failure_removes_only_what_this_run_made(self):
        cases = (
            ("the draft is refused", dict(answers={("POST", POST_RELEASE): ABSENT}), [("POST", POST_RELEASE)], "publish: draft"),
            ("the publish is refused", dict(answers={("PATCH", THE_RELEASE): testsupport.Failure(422)}, tag_after=ABSENT),
             [("POST", POST_RELEASE), ("PATCH", THE_RELEASE), ("DELETE", THE_RELEASE)], "publish: publish"),
            ("the publish made the tag, then failed", dict(answers={("PATCH", THE_RELEASE): testsupport.Failure(500)}),
             [("POST", POST_RELEASE), ("PATCH", THE_RELEASE), ("DELETE", THE_RELEASE), ("DELETE", THE_TAG)], "publish: publish"),
            ("the tag is not on H", dict(tag_after=ELSEWHERE),
             [("POST", POST_RELEASE), ("PATCH", THE_RELEASE), ("DELETE", THE_RELEASE)], "publish: verify"),
            ("the tag is missing", dict(tag_after=ABSENT),
             [("POST", POST_RELEASE), ("PATCH", THE_RELEASE), ("DELETE", THE_RELEASE)], "publish: verify"),
            ("the tag is a tag object", dict(tag_after={"object": {"sha": SHA, "type": "tag"}}),
             [("POST", POST_RELEASE), ("PATCH", THE_RELEASE), ("DELETE", THE_RELEASE), ("DELETE", THE_TAG)], "publish: verify"),
        )
        for name, override, expected, message in cases:
            with self.subTest(name):
                gh = publishing(**override)
                with self.assertRaises(release.ReleaseError) as caught:
                    self.publish(gh)
                self.assertEqual(wrote(gh), expected)
                self.assertTrue(str(caught.exception).startswith(message), str(caught.exception))
                self.assertEqual(len(str(caught.exception).splitlines()), 1)

    def test_sc10_undo_never_by_name_alone(self):
        for name, gh in (
            ("the tag is already there", publishing(tag_before=ON_H)),
            ("the tag is somebody else's", publishing(tag_before=ELSEWHERE)),
            ("a draft of the tag is already there", publishing(answers={("GET", RELEASES): [[{"id": 5, "tag_name": TAG, "draft": True}]]})),
            ("a release of the tag is already there", publishing(answers={("GET", RELEASES): [[{"id": 5, "tag_name": TAG, "draft": False}]]})),
        ):
            with self.subTest(name):
                with self.assertRaises(release.ReleaseError) as caught:
                    self.publish(gh)
                self.assertEqual(gh.writes(), [])
                self.assertIn("already exists", str(caught.exception))
        gh = publishing(tag_after=ELSEWHERE, answers={("PATCH", THE_RELEASE): testsupport.Failure(500)})
        with self.assertRaises(release.ReleaseError):
            self.publish(gh)
        self.assertNotIn(("DELETE", THE_TAG), wrote(gh))
        self.assertEqual([path for method, path in wrote(gh) if method == "DELETE"], [THE_RELEASE])

    def test_gwt10_a_failed_undo_is_reported_and_the_other_undo_still_runs(self):
        gh = publishing(answers={("PATCH", THE_RELEASE): testsupport.Failure(500), ("DELETE", THE_RELEASE): testsupport.Failure(403)})
        with self.assertRaises(release.ReleaseError) as caught:
            self.publish(gh)
        self.assertEqual(wrote(gh)[-2:], [("DELETE", THE_RELEASE), ("DELETE", THE_TAG)])
        self.assertIn("undo the release", str(caught.exception))
        self.assertEqual(len(str(caught.exception).splitlines()), 1)

    def test_sc6_publish_refuses_a_stable_version_a_bad_sha_and_a_missing_section_before_any_call(self):
        for version, sha, text in (("0.6.0", SHA, CHANGELOG), (VERSION, "main", CHANGELOG), (VERSION, SHA, "## [Unreleased]\n")):
            with self.subTest(version, sha=sha):
                gh = publishing()
                with self.assertRaises(release.ReleaseError):
                    release.publish(REPO, sha, version, changelog_text=text, gh=gh)
                self.assertEqual(gh.calls, [])


NEXT = "0.6.0-preview.2"
BRANCH = f"release/bump-{NEXT}"
BUMPED = "d" * 40
PUSH_ARGV = ["git", "-c", "credential.helper=", "-c", "credential.helper=!gh auth git-credential", "push", "origin", f"HEAD:refs/heads/{BRANCH}"]
BOT = ["-c", "user.name=github-actions[bot]", "-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com"]
CHANGED = " M Cargo.toml\n M Cargo.lock\n"


class FakeCommands:
    """Stands in for `subprocess.run` for the bump: answers by the git subcommand or the script name, (exit, stdout, stderr)."""

    def __init__(self, **answers):
        self.answers = {"rev-parse": [(0, SHA + "\n", ""), (0, BUMPED + "\n", "")], "status": (0, CHANGED, "")}
        self.answers.update(answers)
        self.calls = []

    @staticmethod
    def key(argv):
        words = list(argv[1:]) if argv[0] == "git" else [Path(argv[0]).name]
        while argv[0] == "git" and words[0] == "-c":
            del words[:2]
        return words[0]

    def __call__(self, argv, **kwargs):
        self.calls.append((list(argv), kwargs))
        answer = self.answers.get(self.key(argv), (0, "", ""))
        if isinstance(answer, list):
            answer = answer.pop(0)
        return subprocess.CompletedProcess(argv, answer[0], answer[1], answer[2])

    def keys(self):
        return [self.key(argv) for argv, _ in self.calls]


class BumpTest(unittest.TestCase):
    def bump(self, commands, summary=None, version=VERSION, sha=SHA, **environment):
        environ = {"GH_TOKEN": "ghs_secretvalue", "GITHUB_TOKEN": "ghs_secretvalue", "PATH": "/bin", **environment}
        return release.bump(sha, version, environ=environ, run=commands, summary=summary)

    def test_sc11_push_refspec_no_force_no_token_in_config(self):
        commands = FakeCommands()
        self.bump(commands)
        pushes = [(argv, kwargs) for argv, kwargs in commands.calls if commands.key(argv) == "push"]
        self.assertEqual(len(pushes), 1)
        argv, kwargs = pushes[0]
        self.assertEqual(argv[-2:], ["origin", f"HEAD:refs/heads/{BRANCH}"])
        self.assertFalse([word for word in argv if word.startswith(("-f", "--force", "+")) or word.endswith("main")])
        self.assertEqual(kwargs["env"]["GH_TOKEN"], "ghs_secretvalue")
        self.assertEqual(kwargs["env"]["GIT_TERMINAL_PROMPT"], "0")
        for other, other_kwargs in commands.calls:
            if other is not argv:
                self.assertNotIn("GH_TOKEN", other_kwargs["env"])
                self.assertNotIn("GITHUB_TOKEN", other_kwargs["env"])
            self.assertNotIn("ghs_secretvalue", " ".join(other))

    def test_gwt8_bump_refuses_files_other_than_the_two_manifests_before_any_commit(self):
        for status in (" M Cargo.toml\n M README.md\n", "?? new.txt\n", " M crates/a/Cargo.toml\n", "", "R  Cargo.toml -> x\n"):
            with self.subTest(status):
                commands = FakeCommands(status=(0, status, ""))
                with self.assertRaises(release.ReleaseError) as caught:
                    self.bump(commands)
                self.assertTrue(str(caught.exception).startswith("bump: changed files"), str(caught.exception))
                self.assertEqual(commands.keys(), ["rev-parse", "set-version.sh", "status"])

    def test_qa2_bump_needs_both_the_manifest_and_the_lock_changed_and_names_the_one_that_did_not(self):
        for status, missing in ((" M Cargo.toml\n", "Cargo.lock"), (" M Cargo.lock\n", "Cargo.toml")):
            with self.subTest(missing):
                commands = FakeCommands(status=(0, status, ""))
                with self.assertRaises(release.ReleaseError) as caught:
                    self.bump(commands)
                self.assertTrue(str(caught.exception).startswith("bump: changed files"), str(caught.exception))
                self.assertIn(missing, str(caught.exception))
                self.assertEqual(commands.keys(), ["rev-parse", "set-version.sh", "status"])

    def test_gwt8_bump_stops_on_the_first_step_that_fails_and_names_it(self):
        cases = (
            ("rev-parse", {"rev-parse": (0, "e" * 40 + "\n", "")}, "bump: head"),
            ("set-version.sh", {"set-version.sh": (1, "", "error: boom\nmore\n")}, "bump: set-version: error: boom"),
            ("commit", {"commit": (1, "", "nothing to commit\n")}, "bump: commit"),
        )
        for name, answers, message in cases:
            with self.subTest(name):
                commands = FakeCommands(**answers)
                with self.assertRaises(release.ReleaseError) as caught:
                    self.bump(commands)
                self.assertTrue(str(caught.exception).startswith(message), str(caught.exception))
                self.assertNotIn("push", commands.keys())

    def test_sc6_bump_refuses_a_stable_version_and_a_bad_sha_before_any_command(self):
        for version, sha in (("0.6.0", SHA), (VERSION, "main"), ("0.6.0-preview.1; rm -rf /", SHA)):
            with self.subTest(version, sha=sha):
                commands = FakeCommands()
                with self.assertRaises(release.ReleaseError):
                    self.bump(commands, version=version, sha=sha)
                self.assertEqual(commands.calls, [])


class BumpOnGitTest(unittest.TestCase):
    """The bump against a real repository and a bare remote: the one commit, the one branch, `.git/config` as it was."""

    def run_bump(self, repo, sha, summary=None, real_script=False):
        git = []

        def runner(argv, **kwargs):
            if argv[0] == "git":
                git.append(list(argv))
            if argv[0] == "git" or real_script:
                return subprocess.run(argv, **kwargs)
            (repo.dir / "Cargo.toml").write_text("two\n")
            (repo.dir / "Cargo.lock").write_text("lock two\n")
            return subprocess.CompletedProcess(argv, 0, "", "")

        release.bump(sha, VERSION, environ={**os.environ, "GH_TOKEN": "ghs_secretvalue"}, run=runner, summary=summary, cwd=repo.dir)
        return git

    def test_gwt8_the_pushed_branch_is_one_commit_on_h_touching_only_the_manifest_and_the_lock(self):
        with testsupport.temp_git_repo({"Cargo.toml": "one\n", "Cargo.lock": "lock\n", "README.md": "readme\n"}) as repo:
            head = repo.git("rev-parse", "HEAD")
            config = (repo.dir / ".git" / "config").read_text()
            summary = repo.dir.parent / "summary.md"
            git = self.run_bump(repo, head, summary)
            repo.git("fetch", "-q", "origin")
            pushed = repo.git("rev-parse", f"origin/{BRANCH}")
            self.assertEqual([argv for argv in git if "push" in argv], [PUSH_ARGV])
            self.assertEqual([argv for argv in git if "commit" in argv], [["git", *BOT, "commit", "-m", f"chore(release): raise the workspace to {NEXT}"]])
            self.assertEqual(summary.read_text().count(pushed), 1)
            self.assertIn(f'gh pr create --head {BRANCH} --base main --title "chore(release): raise the workspace to {NEXT}"', summary.read_text())
            self.assertEqual(repo.git("rev-parse", f"origin/{BRANCH}^"), head)
            self.assertEqual(repo.git("diff", "--name-only", head, f"origin/{BRANCH}").splitlines(), ["Cargo.lock", "Cargo.toml"])
            self.assertEqual(repo.git("log", "-1", "--format=%an|%s", f"origin/{BRANCH}"), f"github-actions[bot]|chore(release): raise the workspace to {NEXT}")
            self.assertEqual(repo.git("rev-parse", "origin/main"), head)
            self.assertEqual([line.split()[1] for line in repo.git("ls-remote", "--heads", "origin").splitlines()], ["refs/heads/main", f"refs/heads/{BRANCH}"])
            self.assertEqual((repo.dir / ".git" / "config").read_text(), config)

    @tiny_workspace.needs_cargo
    def test_qa2_the_bump_of_a_real_workspace_pushes_a_lock_that_cargo_accepts_locked(self):
        crates_script = Path(crates.__file__).read_bytes()
        shell_script = (Path(crates.__file__).parent / "set-version.sh").read_bytes()
        with testsupport.temp_git_repo(tiny_workspace.files_with_lock()) as repo:
            tools = repo.dir / "scripts" / "release"
            tools.mkdir(parents=True)
            (tools / "crates.py").write_bytes(crates_script)
            (tools / "set-version.sh").write_bytes(shell_script)
            (tools / "set-version.sh").chmod(0o755)
            repo.git("add", "-A")
            repo.git("commit", "-q", "-m", "scripts")
            head = repo.git("rev-parse", "HEAD")
            with mock.patch.object(release, "SET_VERSION", tools / "set-version.sh"):
                self.run_bump(repo, head, real_script=True)
            repo.git("fetch", "-q", "origin")
            self.assertEqual(repo.git("diff", "--name-only", head, f"origin/{BRANCH}").splitlines(), ["Cargo.lock", "Cargo.toml"])
            repo.git("checkout", "-q", f"origin/{BRANCH}")
            locked = tiny_workspace.locked_metadata(repo.dir)
            self.assertEqual(locked.returncode, 0, locked.stderr)
            lock = (repo.dir / "Cargo.lock").read_text()
            for name in ("a", "b"):
                self.assertIn(f'version = "{NEXT}"', tiny_workspace.lock_entry(lock, name), name)

    def test_gwt11_a_branch_already_there_is_a_failed_push_that_changes_nothing(self):
        with testsupport.temp_git_repo({"Cargo.toml": "one\n", "Cargo.lock": "lock\n"}) as repo:
            head = repo.git("rev-parse", "HEAD")
            repo.git("checkout", "-q", "-b", "side")
            taken = repo.commit({"x.txt": "x\n"}, "side")
            repo.git("push", "-q", "origin", f"side:refs/heads/{BRANCH}")
            repo.git("checkout", "-q", "main")
            with self.assertRaises(release.ReleaseError) as caught:
                self.run_bump(repo, head)
            self.assertTrue(str(caught.exception).startswith("bump: push: "), str(caught.exception))
            self.assertNotIn("GH_TOKEN", str(caught.exception))
            repo.git("fetch", "-q", "origin")
            self.assertEqual(repo.git("rev-parse", f"origin/{BRANCH}"), taken)
            self.assertEqual(repo.git("rev-parse", "origin/main"), head)


class MainTest(unittest.TestCase):
    def main(self, argv, env, **injected):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = release.main(argv, env, **injected)
        return code, out.getvalue(), err.getvalue()

    def test_sc4_guard_exit_codes_and_one_error_line(self):
        self.assertEqual(self.main(["guard"], environ(), load_owner=owner_of())[0], 0)
        code, _, err = self.main(["guard"], environ(GITHUB_REF="refs/heads/x"), load_owner=never_called)
        self.assertEqual(code, 1)
        self.assertTrue(err.startswith("error: "), err)
        self.assertEqual(len(err.splitlines()), 1)

    def test_gwt1_check_prints_every_failure_and_writes_the_version_only_when_all_pass(self):
        with tempfile.TemporaryDirectory() as directory:
            changelog = Path(directory) / "CHANGELOG.md"
            changelog.write_text(CHANGELOG)
            output = Path(directory) / "output"
            env = environ(GITHUB_REPOSITORY=REPO, GITHUB_OUTPUT=str(output))
            local = FakeRun(**{"crates.py version": (0, VERSION + "\n", ""), "semver_checks.py": (0, GATE_LINE, "")})
            with mock.patch.object(release, "CHANGELOG", changelog):
                code, out, _ = self.main(["check"], env, run=local, gh=api())
                self.assertEqual((code, output.read_text()), (0, f"version={VERSION}\n"))
                output.unlink()
                failing = api(**{RUNS: {"workflow_runs": []}, TAG_REF: {"object": {"sha": SHA}}})
                code, out, _ = self.main(["check"], env, run=local, gh=failing)
            self.assertEqual(code, 1)
            self.assertEqual(out.count(f"release {VERSION} of {SHA}: "), 2)
            self.assertFalse(output.exists())

    def test_gwt1_check_fails_when_the_version_cannot_be_read(self):
        env = environ(GITHUB_REPOSITORY=REPO)
        code, _, err = self.main(["check"], env, run=FakeRun(**{"crates.py version": (1, "", "error: no cargo\n")}), gh=api())
        self.assertEqual(code, 1)
        self.assertEqual(err, "error: check: version: error: no cargo\n")

    def test_gwt1_check_without_a_github_output_is_one_error_line_not_a_traceback(self):
        with tempfile.TemporaryDirectory() as directory:
            changelog = Path(directory) / "CHANGELOG.md"
            changelog.write_text(CHANGELOG)
            local = FakeRun(**{"crates.py version": (0, VERSION + "\n", ""), "semver_checks.py": (0, GATE_LINE, "")})
            with mock.patch.object(release, "CHANGELOG", changelog):
                code, _, err = self.main(["check"], environ(GITHUB_REPOSITORY=REPO), run=local, gh=api())
        self.assertEqual(code, 1)
        self.assertTrue(err.startswith("error: check: GITHUB_OUTPUT"), err)
        self.assertEqual(len(err.splitlines()), 1)

    def test_sc6_publish_and_bump_validate_the_version_from_the_environment_before_any_call(self):
        for command in ("publish", "bump"):
            for version in (None, "0.6.0", "0.6.0-preview.1 ", "x"):
                with self.subTest(command, version=version):
                    gh = publishing()
                    commands = FakeCommands()
                    env = environ(GITHUB_REPOSITORY=REPO, **({} if version is None else {"RELEASE_VERSION": version}))
                    code, _, err = self.main([command], env, gh=gh, run=commands)
                    self.assertEqual(code, 1)
                    self.assertTrue(err.startswith("error: "), err)
                    self.assertEqual((gh.calls, commands.calls), ([], []))

    def test_sc6_repository_and_the_command_are_validated(self):
        self.assertEqual(self.main(["check"], environ(GITHUB_REPOSITORY="a/b/../c"), run=FakeRun(), gh=api())[0], 1)
        self.assertEqual(self.main(["check"], environ(), run=FakeRun(), gh=api())[0], 1)
        self.assertEqual(self.main([], environ())[0], 2)
        self.assertEqual(self.main(["release"], environ())[0], 2)


if __name__ == "__main__":
    unittest.main()
