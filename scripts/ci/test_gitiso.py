"""BUG-1 guard tests: a stray GIT_DIR, an inherited config or the caller's own repository never reach a fixture's git."""

from __future__ import annotations

import os
import re
import stat
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import gitiso
import test_maintainers
import testsupport


class FixtureIsolationTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.decoy = gitiso.make_decoy(self.root)
        self.before = gitiso.fingerprint(self.decoy.work, self.decoy.linked)

    def stray(self, **extra):
        patcher = mock.patch.dict(os.environ, {"GIT_DIR": str(self.decoy.git_dir), **extra})
        patcher.start()
        self.addCleanup(patcher.stop)

    def assertDecoyUntouched(self):
        self.assertEqual(gitiso.fingerprint(self.decoy.work, self.decoy.linked), self.before)

    def leave_every_repository(self):
        outside = self.root / "outside"
        outside.mkdir()
        previous = os.getcwd()
        os.chdir(outside)
        self.addCleanup(os.chdir, previous)
        bare = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        patcher = mock.patch.dict(os.environ, bare, clear=True)
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_bug1_temp_git_repo_ignores_a_stray_git_dir(self):
        self.stray()
        with testsupport.temp_git_repo({"a.txt": "one\n"}, with_sync=True) as repo:
            sha = repo.commit({"b.txt": "two\n"}, "second")
            self.assertTrue((repo.dir / ".git").is_dir())
            self.assertEqual(Path(repo.git("rev-parse", "--git-dir")).resolve(), (repo.dir / ".git").resolve())
            self.assertEqual(repo.git("rev-parse", "main"), sha)
        self.assertDecoyUntouched()

    def test_bug1_the_maintainers_fixture_ignores_a_stray_git_dir_and_work_tree(self):
        self.stray(GIT_WORK_TREE=str(self.decoy.work))
        repo = self.root / "record"
        repo.mkdir()
        test_maintainers.commit_record(repo, test_maintainers.VALID)
        self.assertTrue((repo / ".git").is_dir())
        self.assertDecoyUntouched()

    def test_bug1_a_global_config_does_not_reach_a_fixture(self):
        marker = self.root / "hook-ran"
        hooks = self.root / "hooks"
        hooks.mkdir()
        hook = hooks / "pre-commit"
        hook.write_text(f"#!/bin/sh\ntouch {marker}\n")
        hook.chmod(hook.stat().st_mode | stat.S_IXUSR)
        config = self.root / "hostile.gitconfig"
        config.write_text(f"[core]\n\thooksPath = {hooks}\n")
        patcher = mock.patch.dict(os.environ, {"GIT_CONFIG_GLOBAL": str(config), "HOME": str(self.root)})
        patcher.start()
        self.addCleanup(patcher.stop)
        with testsupport.temp_git_repo({"a.txt": "one\n"}):
            pass
        self.assertFalse(marker.exists())

    def test_bug1_a_fixture_refuses_the_repository_named_by_the_callers_git_dir(self):
        self.stray()
        for directory in (self.decoy.work, self.decoy.linked):
            with self.subTest(directory.name):
                with self.assertRaisesRegex(RuntimeError, "caller"):
                    testsupport.Repo(directory).git("log")
        self.assertDecoyUntouched()

    def test_bug1_a_fixture_refuses_the_repository_the_caller_stands_in(self):
        previous = os.getcwd()
        os.chdir(self.decoy.work)
        self.addCleanup(os.chdir, previous)
        with self.assertRaisesRegex(RuntimeError, "caller"):
            testsupport.Repo(self.decoy.work).git("log")
        self.assertDecoyUntouched()

    def test_bug1_a_fixture_refuses_the_repository_holding_gitiso_from_outside_it(self):
        self.leave_every_repository()
        holder = Path(gitiso.__file__).resolve().parents[2]
        home = self.root / "home"
        with self.assertRaisesRegex(gitiso.UnsafeRepo, re.escape(str(holder))):
            gitiso.isolated_env(holder, home)
        self.assertFalse(home.exists())

    def test_bug1_a_fixture_refuses_the_repository_named_by_git_work_tree(self):
        self.leave_every_repository()
        home = self.root / "home"
        with mock.patch.dict(os.environ, {"GIT_WORK_TREE": str(self.decoy.work)}):
            with self.assertRaisesRegex(gitiso.UnsafeRepo, re.escape(str(self.decoy.work))):
                gitiso.isolated_env(self.decoy.work, home)
        self.assertFalse(home.exists())
        self.assertDecoyUntouched()

    def test_bug1_a_fixture_refuses_the_callers_linked_worktree(self):
        previous = os.getcwd()
        os.chdir(self.decoy.work)
        self.addCleanup(os.chdir, previous)
        with self.assertRaisesRegex(gitiso.UnsafeRepo, re.escape(str(self.decoy.linked))):
            gitiso.isolated_env(self.decoy.linked, self.root / "home")
        os.chdir(self.decoy.linked)
        with self.assertRaisesRegex(gitiso.UnsafeRepo, re.escape(str(self.decoy.work))):
            gitiso.isolated_env(self.decoy.work, self.root / "home")
        self.assertDecoyUntouched()

    def test_bug1_a_fixture_refuses_the_callers_repository_through_a_symlink(self):
        previous = os.getcwd()
        os.chdir(self.decoy.work)
        self.addCleanup(os.chdir, previous)
        link = self.root / "link"
        link.symlink_to(self.decoy.work, target_is_directory=True)
        with self.assertRaisesRegex(gitiso.UnsafeRepo, "caller"):
            gitiso.isolated_env(link, self.root / "home")
        self.assertDecoyUntouched()

    def test_sec1_a_fixture_refuses_a_case_variant_path_to_the_callers_repository(self):
        variant = self.decoy.work.parent / self.decoy.work.name.swapcase()
        if not variant.exists():
            self.skipTest("case-sensitive file system")
        previous = os.getcwd()
        os.chdir(self.decoy.work)
        self.addCleanup(os.chdir, previous)
        for target in (variant, variant / "no-such-subdirectory"):
            with self.subTest(target.name), self.assertRaisesRegex(gitiso.UnsafeRepo, "caller"):
                gitiso.isolated_env(target, self.root / "home")
        self.stray()
        with self.subTest("GIT_DIR"), self.assertRaisesRegex(gitiso.UnsafeRepo, "caller"):
            gitiso.isolated_env(variant, self.root / "home")
        self.assertDecoyUntouched()

    def test_sec3_a_fixture_refuses_a_symlink_into_a_subdirectory_of_the_callers_work_tree(self):
        subdirectory = self.decoy.work / "sub"
        subdirectory.mkdir()
        previous = os.getcwd()
        os.chdir(self.decoy.work)
        self.addCleanup(os.chdir, previous)
        link = self.root / "link-to-sub"
        link.symlink_to(subdirectory, target_is_directory=True)
        with self.assertRaisesRegex(gitiso.UnsafeRepo, "caller"):
            gitiso.isolated_env(link / "x", self.root / "home")
        self.assertDecoyUntouched()

    def test_sec3_a_fixture_refuses_a_relative_path_from_a_subdirectory_of_the_callers_work_tree(self):
        subdirectory = self.decoy.work / "sub"
        subdirectory.mkdir()
        previous = os.getcwd()
        os.chdir(subdirectory)
        self.addCleanup(os.chdir, previous)
        with self.assertRaisesRegex(gitiso.UnsafeRepo, "caller"):
            gitiso.isolated_env(Path("x"), self.root / "home")
        self.assertDecoyUntouched()

    def test_bug1_a_fixture_refuses_a_directory_inside_the_callers_work_tree(self):
        self.leave_every_repository()
        outside = Path.cwd()
        holder = Path(gitiso.__file__).resolve().parents[2]
        cases = (("the current directory", self.decoy.work, {}),
                 ("gitiso's repository", holder, {}),
                 ("GIT_WORK_TREE", self.decoy.work, {"GIT_WORK_TREE": str(self.decoy.work)}))
        for name, root, environment in cases:
            target = root / "no-such-subdirectory"
            os.chdir(root if name == "the current directory" else outside)
            with self.subTest(name), mock.patch.dict(os.environ, environment):
                with self.assertRaisesRegex(gitiso.UnsafeRepo, re.escape(str(target))):
                    gitiso.isolated_env(target, self.root / "home")
        self.assertDecoyUntouched()


class DecoyTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.decoy = gitiso.make_decoy(Path(tmp.name).resolve())

    def written_files(self, directory: Path) -> set[str]:
        before = gitiso.fingerprint(self.decoy.work, self.decoy.linked)
        (directory / "stray.txt").write_text("stray\n")
        return set(gitiso.fingerprint(self.decoy.work, self.decoy.linked)) - set(before)

    def test_fingerprint_sees_a_write_to_the_decoy_working_tree(self):
        self.assertEqual(self.written_files(self.decoy.work), {"0/stray.txt"})

    def test_fingerprint_sees_a_write_to_the_linked_worktree(self):
        self.assertEqual(self.written_files(self.decoy.linked), {"1/stray.txt"})


class ReadPolicyTest(unittest.TestCase):
    """`gitiso.read` runs only read-only git on a repository it does not own, and refuses anything else first."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.decoy = gitiso.make_decoy(self.root)
        self.home = self.root / "read-home"
        self.before = gitiso.fingerprint(self.decoy.work, self.decoy.linked)
        self.addCleanup(self.assertDecoyUntouched)

    def assertDecoyUntouched(self):
        self.assertEqual(gitiso.fingerprint(self.decoy.work, self.decoy.linked), self.before)

    def read(self, *args, **kwargs):
        return gitiso.read(self.decoy.work, list(args), self.home, capture_output=True, **kwargs)

    def test_read_runs_show_on_the_callers_repository(self):
        shown = self.read("show", "HEAD:keep.txt", text=True, check=True)
        listed = self.read("ls-files", text=True, check=True)
        archive = self.read("archive", "--format=tar", "HEAD", check=True)
        self.assertEqual((shown.stdout, listed.stdout), ("keep\n", "keep.txt\n"))
        self.assertIn(b"keep.txt", archive.stdout)

    def test_read_ignores_a_stray_git_dir_and_leaves_the_decoy_unchanged(self):
        other = self.root / "other"
        other.mkdir()
        gitiso.run(other, ["init", "-q", "-b", "main"], self.home, check=True)
        gitiso.run(other, ["-c", "user.name=o", "-c", "user.email=o@example.invalid", "commit", "-q",
                           "--allow-empty", "-m", "other"], self.home, check=True)
        with mock.patch.dict(os.environ, {"GIT_DIR": str(self.decoy.git_dir), "GIT_INDEX_FILE": "stray-index"}):
            logged = gitiso.read(other, ["log", "-1", "--format=%s"], self.home, capture_output=True, text=True)
        self.assertEqual(logged.stdout, "other\n")

    def test_read_env_is_scrubbed_and_read_only(self):
        with mock.patch.dict(os.environ, {"GIT_INDEX_FILE": "stray-index", "GIT_COMMON_DIR": "stray"}):
            with mock.patch.object(gitiso.subprocess, "run") as run:
                self.read("show", "HEAD")
        run.assert_called_once()
        env = run.call_args.kwargs["env"]
        self.assertEqual(
            {key: value for key, value in env.items() if key.startswith("GIT_")},
            {"GIT_DIR": str(self.decoy.git_dir), "GIT_WORK_TREE": str(self.decoy.work), "GIT_CONFIG_GLOBAL": os.devnull,
             "GIT_CONFIG_NOSYSTEM": "1", "GIT_OPTIONAL_LOCKS": "0", "GIT_PAGER": "cat"},
        )
        self.assertEqual(env["HOME"], str(self.home))

    def test_clean_environ_read_only_sets_optional_locks_off(self):
        with gitiso.clean_environ(self.home, read_only=True):
            self.assertEqual(os.environ.get("GIT_OPTIONAL_LOCKS"), "0")
        with gitiso.clean_environ(self.home):
            self.assertNotIn("GIT_OPTIONAL_LOCKS", os.environ)

    def assertRefused(self, args, refused):
        with mock.patch.object(gitiso.subprocess, "run") as run:
            with self.assertRaisesRegex(gitiso.NotReadOnly, re.escape(refused)):
                gitiso.read(self.decoy.work, args, self.home)
        run.assert_not_called()

    def assertAllRefused(self, subcommand, forms):
        for args, refused in forms:
            with self.subTest(" ".join(args)):
                self.assertRefused([subcommand, *args], refused)

    def test_read_refuses_a_write_subcommand(self):
        for subcommand in ("commit", "update-index", "config", "add", "init"):
            with self.subTest(subcommand):
                self.assertRefused([subcommand, "x"], subcommand)

    def test_read_refuses_dash_o(self):
        self.assertAllRefused("archive", [(["-o", "x", "HEAD"], "-o")])

    def test_read_refuses_attached_dash_o_value(self):
        self.assertAllRefused("archive", [(["-ofile", "HEAD"], "-ofile")])

    def test_read_refuses_a_short_option_cluster_with_o(self):
        self.assertAllRefused("archive", [(["-vo", "x", "HEAD"], "-vo"), (["-ov", "HEAD"], "-ov")])

    def test_read_refuses_output_long_form(self):
        self.assertAllRefused("archive", [(["--output=x", "HEAD"], "--output=x"), (["--output", "x", "HEAD"], "--output")])

    def test_read_refuses_abbreviated_output(self):
        forms = [(["--outp=x", "HEAD"], "--outp=x"), (["--out=x", "HEAD"], "--out=x"), (["--out", "x", "HEAD"], "--out"),
                 (["--o=x", "HEAD"], "--o=x"), (["--o", "x", "HEAD"], "--o")]
        self.assertAllRefused("archive", forms)

    def test_read_refuses_remote(self):
        forms = [(["--remote=x", "HEAD"], "--remote=x"), (["--rem=x", "HEAD"], "--rem=x"), (["--rem", "x", "HEAD"], "--rem"),
                 (["--r=x", "HEAD"], "--r=x"), (["--r", "x", "HEAD"], "--r")]
        self.assertAllRefused("archive", forms)

    def test_read_refuses_exec(self):
        forms = [(["--exec=x", "HEAD"], "--exec=x"), (["--ex=x", "HEAD"], "--ex=x"), (["--ex", "x", "HEAD"], "--ex"),
                 (["--e=x", "HEAD"], "--e=x"), (["--e", "x", "HEAD"], "--e")]
        self.assertAllRefused("archive", forms)

    def test_read_refuses_a_leading_option_other_than_c(self):
        for option in (["-C", "d"], ["--git-dir=x"], ["--work-tree=x"], ["--config-env=a=b"], ["--exec-path=x"]):
            with self.subTest(option[0]):
                self.assertRefused([*option, "show", "HEAD"], option[0])

    def test_read_refuses_c_without_key_value(self):
        forms = [(["-c", "foo", "show", "HEAD"], "-c foo"), (["-c"], "-c"),
                 (["-ck=v", "show", "HEAD"], "-ck=v"), (["-c=k=v", "show", "HEAD"], "-c=k=v")]
        for args, refused in forms:
            with self.subTest(" ".join(args)):
                self.assertRefused(args, refused)

    def test_read_accepts_c_key_value_pairs(self):
        shown = self.read("-c", "core.quotepath=false", "-c", "x.y=z", "show", "HEAD:keep.txt", text=True, check=True)
        self.assertEqual(shown.stdout, "keep\n")

    def test_read_checks_the_arguments_after_a_bare_double_dash_by_the_same_rules(self):
        forms = [(["--", "-o"], "-o"), (["--", "--out"], "--out"), (["--", "--o=x"], "--o=x"), (["HEAD", "--", "-vo"], "-vo")]
        self.assertAllRefused("log", forms)

    def test_read_accepts_a_bare_double_dash_and_a_path_after_it(self):
        logged = self.read("log", "-1", "--format=%s", "--", "keep.txt", text=True, check=True)
        self.assertEqual(logged.stdout, "decoy\n")

    def test_read_refuses_an_empty_or_unknown_subcommand(self):
        for args in ([], [""], [" "], ["show\nx"], ["unknown"], ["-c", "a=b"]):
            with self.subTest(repr(args)):
                with mock.patch.object(gitiso.subprocess, "run") as run:
                    with self.assertRaises(gitiso.NotReadOnly):
                        gitiso.read(self.decoy.work, args, self.home)
                run.assert_not_called()

    def test_read_never_writes_for_odd_arguments(self):
        odd = ["", " ", "a\nb", "x" * 50_000, "--" + "o" * 50_000, "\u2013o", "\u2013-output=x", "--OUTPUT=x", "--no-output", "-"]
        for argument in odd:
            with self.subTest(argument[:12]):
                done = self.read("rev-parse", argument, cwd=self.root, text=True)
                self.assertTrue(done.stdout + done.stderr)
        written = {path.name for path in self.root.iterdir()} - {"read-home"}
        self.assertEqual(written, {"decoy", "decoy-home", "decoy-linked"})


class ToolchainHomeTest(unittest.TestCase):
    """CR-6: code under test that runs cargo through `clean_environ` still finds the real rustup toolchain."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.real_home = self.root / "real-home"
        self.real_home.mkdir()
        patcher = mock.patch.dict(os.environ, {"HOME": str(self.real_home)})
        patcher.start()
        self.addCleanup(patcher.stop)
        for name in ("RUSTUP_HOME", "CARGO_HOME"):
            os.environ.pop(name, None)

    def test_cr6_unset_homes_fall_back_to_the_real_home_when_the_directory_exists(self):
        (self.real_home / ".rustup").mkdir()
        with gitiso.clean_environ(self.root / "fresh-home"):
            self.assertEqual(os.environ["HOME"], str(self.root / "fresh-home"))
            self.assertEqual(os.environ.get("RUSTUP_HOME"), str(self.real_home / ".rustup"))
            self.assertNotIn("CARGO_HOME", os.environ)


if __name__ == "__main__":
    unittest.main()
