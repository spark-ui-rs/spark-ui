"""Tests of release.py: guard, checks, publish and bump of the Release button (T-000028)."""

from __future__ import annotations

import unittest

import release  # first: it puts scripts/ci on sys.path for the two imports below
import maintainers
import testsupport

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


if __name__ == "__main__":
    unittest.main()
