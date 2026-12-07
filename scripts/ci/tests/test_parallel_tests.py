"""Tests of parallel_tests.py: the skip data (ADR-0005 item 4) and the `--doc` run (T-000002 § 2c, G-02)."""

from __future__ import annotations

import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import parallel_tests

SKIPS = '''
[[skip]]
package = "spark-ui-text"
test = "layout::wraps_cjk"
os = ["windows"]
kind = "test"
reason = "fixture font absent on the runner"
upstream = "docs/upstream/ci.md"

[[skip]]
package = "spark-ui-text"
test = "src/lib.rs - doc_example (line 3)"
os = ["macos", "linux"]
kind = "doc"
reason = "needs a display"
upstream = "docs/upstream/ci.md"

[[skip]]
package = "spark-ui-controls"
test = "slow::everywhere"
os = ["linux", "macos", "windows"]
reason = "default kind is test"
upstream = "docs/upstream/ci.md"
'''


def load(os_name: str, kind: str) -> dict[str, list[str]]:
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "test-skips.toml"
        path.write_text(SKIPS, encoding="utf-8")
        return parallel_tests.load_skips(path, os_name, kind)


class SkipTests(unittest.TestCase):
    def test_skips_filtered_by_os(self):
        self.assertEqual(load("windows", "test"),
                         {"spark-ui-text": ["layout::wraps_cjk"], "spark-ui-controls": ["slow::everywhere"]})
        self.assertEqual(load("linux", "test"), {"spark-ui-controls": ["slow::everywhere"]})

    def test_doc_entries_are_read_by_the_doc_run_only(self):
        self.assertEqual(load("linux", "doc"), {"spark-ui-text": ["src/lib.rs - doc_example (line 3)"]})
        self.assertEqual(load("windows", "doc"), {})

    def test_a_missing_file_has_no_skips(self):
        self.assertEqual(parallel_tests.load_skips(Path("/nonexistent/test-skips.toml"), "linux", "test"), {})

    def test_skip_arguments_name_one_package(self):
        skips = {"a": ["t1", "t2"], "b": ["t3"]}
        self.assertEqual(parallel_tests.skip_arguments(skips, "a"), ["--skip", "t1", "--skip", "t2"])
        self.assertEqual(parallel_tests.skip_arguments(skips, "c"), [])

    def test_doc_command_is_one_cargo_call_with_every_doc_skip(self):
        command = parallel_tests.doc_command(["--workspace", "--locked"], {"p": ["x"], "q": ["y"]}, "cargo")
        self.assertEqual(command, ["cargo", "test", "--doc", "--workspace", "--locked",
                                   "--", "--skip", "x", "--skip", "y"])

    def test_package_name_of_a_package_id(self):
        self.assertEqual(parallel_tests.package_name("path+file:///r/src/Text#spark-ui-text@0.6.0"), "spark-ui-text")
        self.assertEqual(parallel_tests.package_name("path+file:///r/src/Text#0.6.0"), "Text")


class PartsTests(unittest.TestCase):
    def split(self, names, jobs=4, split=150):
        binary = {"label": "b", "executable": "b.exe"}
        with mock.patch.object(parallel_tests, "list_tests", return_value=names):
            return parallel_tests.parts(binary, [], jobs, split)

    def test_every_part_fits_the_command_line_of_windows(self):
        names = [f"module::submodule::{'a' * 180}_{number}" for number in range(800)]
        runs = self.split(names)
        for _, arguments in runs:
            self.assertLess(sum(len(argument) + 1 for argument in arguments), 30000)
        self.assertEqual(sorted(name for _, arguments in runs for name in arguments[1:]), sorted(names))

    def test_a_binary_whose_names_fit_is_split_into_the_jobs_it_always_was(self):
        names = [f"t{number}" for number in range(800)]
        self.assertEqual(len(self.split(names)), 4)


class EnvironmentTests(unittest.TestCase):
    def test_a_test_binary_finds_its_libraries_through_the_path_on_windows(self):
        binary = {"executable": os.path.join("target", "deps", "x"), "manifest": "m/Cargo.toml",
                  "package": "path+file:///r#a@1.0.0"}
        with mock.patch.object(parallel_tests, "LIBRARIES", ["lib1", "lib2"]), \
                mock.patch.object(parallel_tests.sys, "platform", "win32"), \
                mock.patch.dict(os.environ, {"PATH": "old"}):
            _, environment = parallel_tests.package_environment(binary)
        self.assertEqual(environment["PATH"].split(os.pathsep), [os.path.join("target", "deps"), "lib1", "lib2", "old"])

    def test_the_path_is_left_alone_off_windows(self):
        binary = {"executable": os.path.join("target", "deps", "x"), "manifest": "m/Cargo.toml",
                  "package": "path+file:///r#a@1.0.0"}
        for platform in ("linux", "darwin"):
            with self.subTest(platform=platform), \
                    mock.patch.object(parallel_tests, "LIBRARIES", ["lib1"]), \
                    mock.patch.object(parallel_tests.sys, "platform", platform), \
                    mock.patch.dict(os.environ, {"PATH": "old"}):
                _, environment = parallel_tests.package_environment(binary)
            self.assertEqual(environment["PATH"], "old")
            self.assertEqual(environment["LD_LIBRARY_PATH"].split(os.pathsep), [os.path.join("target", "deps"), "lib1"])


if __name__ == "__main__":
    unittest.main()
