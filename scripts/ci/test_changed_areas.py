"""Tests of changed_areas.py: which jobs of the CI workflow a pull request runs (docs/ci.md)."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import changed_areas  # noqa: E402
import gitiso

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def read_workspace(metadata_file, root, home):
    """changed_areas.load_workspace for a test: it reads the repository of `root` and writes nowhere."""
    with gitiso.clean_environ(home, read_only=True):
        return changed_areas.load_workspace(metadata_file, root)


def package(name, directory, dependencies=(), features=None):
    return {
        "name": name,
        "manifest_path": f"/repo/{directory}/Cargo.toml",
        "targets": [{"src_path": f"/repo/{directory}/lib.rs"}],
        "dependencies": [dict({"name": d[0], "path": "/repo/x", "kind": None, "target": None, "optional": False,
                               "features": [], "uses_default_features": True, "rename": None}, **d[1])
                         for d in dependencies],
        "features": features or {},
    }


class CfgTests(unittest.TestCase):
    def test_platforms(self):
        evaluate = changed_areas.evaluate_cfg
        self.assertTrue(evaluate("cfg(windows)", changed_areas.WINDOWS))
        self.assertFalse(evaluate("cfg(windows)", changed_areas.MACOS))
        self.assertTrue(evaluate('cfg(target_os = "macos")', changed_areas.MACOS))
        self.assertFalse(evaluate('cfg(target_os = "macos")', changed_areas.LINUX))
        self.assertTrue(evaluate("cfg(unix)", changed_areas.EMSCRIPTEN))
        self.assertTrue(evaluate('cfg(target_family = "wasm")', changed_areas.EMSCRIPTEN))
        self.assertFalse(evaluate('cfg(all(unix, not(target_os = "emscripten")))', changed_areas.EMSCRIPTEN))
        self.assertTrue(evaluate('cfg(any(target_os = "macos", windows, target_os = "linux"))', changed_areas.LINUX))
        self.assertTrue(evaluate("x86_64-pc-windows-msvc", changed_areas.WINDOWS))

    def test_an_unknown_cfg_keeps_the_dependency(self):
        self.assertIsNone(changed_areas.evaluate_cfg("cfg(not(spark_ui_docsrs))", changed_areas.LINUX))
        self.assertIsNone(changed_areas.evaluate_cfg("cfg(all(target_vendor = \"apple\", custom))", changed_areas.MACOS))


class CompiledTests(unittest.TestCase):
    def workspace(self):
        return changed_areas.Workspace({"workspace_root": "/repo", "packages": [
            package("app", "samples/App", [
                ("base", {}),
                ("vello", {"optional": True}),
                ("win", {"target": "cfg(windows)"}),
                ("testkit", {"kind": "dev"}),
            ], features={"default": [], "vello": ["dep:vello"]}),
            package("host", "src/Host", [("app", {"features": ["vello"]})]),
            package("base", "src/Base"),
            package("vello", "src/Vello", [("base", {})]),
            package("win", "src/Win", [("base", {})]),
            package("testkit", "src/TestKit"),
        ]})

    def test_optional_platform_and_dev_dependencies(self):
        workspace = self.workspace()
        compiled, tested = workspace.compiled({"platform": changed_areas.MACOS, "roots": [changed_areas.root("app")]})
        self.assertEqual(compiled, {"app", "base", "testkit"})
        self.assertEqual(tested, {"app"})
        compiled, _ = workspace.compiled({"platform": changed_areas.WINDOWS,
                                          "roots": [changed_areas.root("app", dev=False)]})
        self.assertEqual(compiled, {"app", "base", "win"})

    def test_features_requested_by_a_dependent_turn_on_optional_dependencies(self):
        compiled, _ = self.workspace().compiled({"platform": changed_areas.LINUX,
                                                 "roots": [changed_areas.root("host", dev=False)]})
        self.assertEqual(compiled, {"host", "app", "base", "vello"})

    def test_a_dev_dependency_of_a_dependency_is_not_compiled(self):
        compiled, _ = self.workspace().compiled({"platform": changed_areas.LINUX,
                                                 "roots": [changed_areas.root("host")]})
        self.assertNotIn("testkit", compiled)


class ClosureTests(unittest.TestCase):
    def test_closure_of_roots_follows_features_and_the_platform(self):
        workspace = CompiledTests().workspace()
        self.assertEqual(workspace.closure(["app"], changed_areas.MACOS), {"app", "base"})
        self.assertEqual(workspace.closure(["app"], changed_areas.WINDOWS), {"app", "base", "win"})
        self.assertEqual(workspace.closure(["host"], changed_areas.LINUX), {"host", "app", "base", "vello"})
        self.assertEqual(workspace.closure([], changed_areas.LINUX), set())


class DecideTests(unittest.TestCase):
    def setUp(self):
        self.workspace = changed_areas.Workspace({"workspace_root": "/repo", "packages": [
            package(name, directory) for name, directory in (
                ("spark-ui-base", "src/SparkUI.Base"), ("spark-ui-native", "src/SparkUI.Native"))]})

    def decide(self, *files, event="pull_request"):
        reasons = changed_areas.decide(list(files), event, self.workspace)
        return {job for job, reason in reasons.items() if reason}

    def test_the_only_job_is_code(self):
        self.assertEqual(changed_areas.JOBS, ("code",))

    def test_documentation_runs_nothing(self):
        self.assertEqual(self.decide("docs/ci.md", "README.md", "samples/README.md"), set())

    def test_markdown_in_a_package_is_a_file_of_the_package(self):
        # A crate can include it (`#![doc = include_str!("../README.md")]`).
        self.assertEqual(self.decide("src/SparkUI.Native/README.md"), {"code"})

    def test_a_package_runs_the_code_job(self):
        self.assertEqual(self.decide("src/SparkUI.Native/lib.rs"), {"code"})
        self.assertEqual(self.decide("src/SparkUI.Base/lib.rs"), {"code"})

    def test_lock_only_and_mixed_changes_count_as_code(self):
        self.assertEqual(self.decide("Cargo.lock"), {"code"})
        self.assertEqual(self.decide("docs/ci.md", "Cargo.lock"), {"code"})
        self.assertEqual(self.decide("README.md", "scripts/trim/roots.toml"), {"code"})

    def test_what_the_build_reads_runs_the_code_job(self):
        for path in ("Cargo.toml", "src/SparkUI.Base/Cargo.toml", ".github/workflows/ci.yml", ".github/workflows/baseline.yml",
                     ".cargo/config.toml", "scripts/ci/changed_areas.py", "scripts/trim/roots.toml",
                     "external/XamlX/x.rs", "native/SparkUI.Native/x.mm", "samples/App/main.xaml", "rust-toolchain.toml"):
            self.assertEqual(self.decide(path), {"code"}, path)

    def test_an_unknown_file_runs_the_code_job(self):
        self.assertEqual(self.decide("src/Unknown/file.rs"), {"code"})
        self.assertEqual(self.decide("rustfmt.toml"), {"code"})

    def test_other_events_run_the_code_job(self):
        for event in ("push", "schedule", "workflow_dispatch"):
            self.assertEqual(self.decide(event=event), {"code"})

    def test_an_incomplete_list_runs_the_code_job(self):
        reasons = changed_areas.decide(["docs/ci.md"], "pull_request", self.workspace, complete=False)
        self.assertTrue(all(reasons.values()))

    def test_without_the_manifests_the_code_job_runs(self):
        reasons = changed_areas.decide(["docs/ci.md"], "pull_request", None)
        self.assertTrue(all(reasons.values()))


class ReadOnlyTests(unittest.TestCase):
    """BUG-1: an inherited GIT_DIR must not reach the tracked-file listing, and the caller's repository stays as it is."""

    def test_bug1_load_workspace_reads_and_leaves_a_decoy_unchanged(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        base = Path(tmp.name).resolve()
        decoy = gitiso.make_decoy(base)
        home = base / "home"
        own = base / "own"
        (own / "crate").mkdir(parents=True)
        gitiso.run(own, ["init", "-q"], home, check=True)
        (own / "crate" / "lib.rs").write_text("")
        gitiso.run(own, ["add", "-A"], home, check=True)
        metadata = base / "metadata.json"
        metadata.write_text(json.dumps({"workspace_root": str(own), "packages": []}))
        before = gitiso.fingerprint(decoy.work, decoy.linked)
        with mock.patch.dict(os.environ, {"GIT_DIR": str(decoy.git_dir)}), \
                mock.patch.object(changed_areas.Workspace, "scan_references") as scan:
            read_workspace(str(metadata), str(own), base / "read-home")
        scan.assert_called_once_with(["crate/lib.rs"])
        self.assertEqual(gitiso.fingerprint(decoy.work, decoy.linked), before)


@unittest.skipUnless(shutil.which("cargo"), "cargo is not installed")
class WorkspaceTests(unittest.TestCase):
    """The rules against the manifests of this repository."""

    @classmethod
    def setUpClass(cls):
        home = tempfile.TemporaryDirectory()
        cls.addClassCleanup(home.cleanup)
        cls.home = Path(home.name)
        cls.workspace = read_workspace(None, ROOT, cls.home)

    def decide(self, *files):
        reasons = changed_areas.decide(list(files), "pull_request", self.workspace)
        return {job for job, reason in reasons.items() if reason}

    def test_the_code_job_builds_the_workspace(self):
        self.assertEqual(self.decide("src/SparkUI.Base/lib.rs"), {"code"})
        self.assertEqual(self.decide("docs/ci.md"), set())

    def test_the_command_line(self):
        with gitiso.clean_environ(self.home, read_only=True):
            output = subprocess.run([sys.executable, os.path.join(ROOT, "scripts/ci/changed_areas.py"), "--files", "-"],
                                    input="docs/ci.md\n", capture_output=True, text=True, cwd=ROOT, check=True).stdout
        self.assertEqual(output.split(), ["code=false"])


if __name__ == "__main__":
    unittest.main()
