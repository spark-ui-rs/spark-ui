"""Tests of semver_checks.py `--baseline-rev` and `--packages` (the `api-signature` job, ADR-0005 r8 item 4).

Each test commits in a temporary repository (git under `gitiso`) and runs `main` with a fake `cargo` and `rustc` on
PATH: `cargo metadata` lists `crates/*`, `cargo doc` copies each crate's `src/lib.rs` as its rustdoc JSON, and
`cargo semver-checks` fails for every `pub fn` line of the baseline that the current file lacks.
"""

from __future__ import annotations

import contextlib
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import semver_checks
from testsupport import temp_git_repo

FAKE_CARGO = """\
#!{python}
import json, os, shutil, sys

args = sys.argv[1:]
with open(os.environ["FAKE_CARGO_LOG"], "a") as log:
    log.write(" ".join(args) + "\\n")
if args[0] == "metadata":
    names = sorted(os.listdir("crates"))
    print(json.dumps({{"packages": [{{
        "name": name, "version": "0.5.1", "publish": None,
        "manifest_path": os.path.join(os.getcwd(), "crates", name, "Cargo.toml"),
        "targets": [{{"kind": ["lib"], "name": name}}],
    }} for name in names]}}))
elif args[0] == "doc":
    out = os.path.join(os.environ["CARGO_TARGET_DIR"], "doc")
    os.makedirs(out, exist_ok=True)
    for name in [args[i + 1] for i, a in enumerate(args) if a == "--package"]:
        shutil.copyfile(os.path.join("crates", name, "src", "lib.rs"), os.path.join(out, name + ".json"))
elif args[0] == "semver-checks":
    base = open(args[args.index("--baseline-rustdoc") + 1]).read().splitlines()
    now = open(args[args.index("--current-rustdoc") + 1]).read().splitlines()
    gone = [line for line in base if line.startswith("pub fn") and line not in now]
    print("Checking <unknown> v0.5.1 -> v0.5.1 (no change)")
    if gone:
        print("--- failure function_parameter_type_changed: a parameter type changed")
        print("Failed in:")
        for line in gone:
            print("  " + line)
        print()
        print("Summary semver requires new major version: 1 major and 0 minor checks failed")
        sys.exit(1)
    print("Summary no semver update required")
"""
FAKE_RUSTC = "#!/bin/sh\necho 'rustc 1.0.0 (fake)'\n"
MANIFEST = '[package]\nname = "{name}"\n'
SEED = {
    "Cargo.toml": '[workspace.package]\nversion = "0.6.0-preview.1"\n',
    "crates/foo/Cargo.toml": MANIFEST.format(name="foo"),
    "crates/foo/src/lib.rs": "pub fn f(a: u8) -> u8 {\n    a\n}\n",
    "crates/bar/Cargo.toml": MANIFEST.format(name="bar"),
    "crates/bar/src/lib.rs": "pub fn b(a: u8) -> u8 {\n    a\n}\n",
}


class BaselineRevTests(unittest.TestCase):
    def setUp(self):
        stack = contextlib.ExitStack()
        self.addCleanup(stack.close)
        self.repo = stack.enter_context(temp_git_repo(SEED))
        self.root = self.repo.dir
        bin_dir = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        self.log = bin_dir / "cargo.log"
        for name, text in (("cargo", FAKE_CARGO.format(python=sys.executable)), ("rustc", FAKE_RUSTC)):
            (bin_dir / name).write_text(text)
            (bin_dir / name).chmod(0o755)
        stack.enter_context(mock.patch.dict(os.environ, {
            "PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}", "FAKE_CARGO_LOG": str(self.log)}))
        gate = os.path.join(self.root, "target", "api-gate")
        for name, value in (("ROOT", str(self.root)), ("GATE_DIR", gate),
                            ("BASELINE_DOCS", os.path.join(gate, "baseline")),
                            ("CURRENT_DOCS", os.path.join(gate, "current")),
                            ("BASELINE_TREE", os.path.join(gate, "baseline-tree"))):
            stack.enter_context(mock.patch.object(semver_checks, name, value))
        self.base = self.repo.git("rev-parse", "HEAD")

    def commit(self, name, text):
        (self.root / name).write_text(text)
        self.repo.git("add", "-A")
        self.repo.git("commit", "-q", "-m", "change")

    def run_main(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = semver_checks.main(list(args))
        return code, out.getvalue()

    def cargo_calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []

    def test_baseline_rev_changed_pub_signature_fails(self):
        self.commit("crates/foo/src/lib.rs", "pub fn f(a: u16) -> u8 {\n    1\n}\n")
        code, out = self.run_main("--baseline-rev", self.base, "--packages", "foo")
        self.assertEqual(code, 1, out)
        self.assertIn("function_parameter_type_changed", out)
        self.assertIn(self.base, out)

    def test_baseline_rev_added_impl_passes(self):
        added = "impl Default for S {\n    fn default() -> S {\n        S\n    }\n}\n"
        self.commit("crates/foo/src/lib.rs", "pub fn f(a: u8) -> u8 {\n    a\n}\n\n" + added)
        code, out = self.run_main("--baseline-rev", self.base, "--packages", "foo")
        self.assertEqual(code, 0, out)
        self.assertIn("no breaking change", out)

    def test_packages_limit_the_crates_checked(self):
        self.commit("crates/foo/src/lib.rs", "pub fn f(a: u16) -> u8 {\n    1\n}\n")
        code, out = self.run_main("--baseline-rev", self.base, "--packages", "bar")
        self.assertEqual(code, 0, out)
        self.assertIn("Checked (1): bar", out)
        self.assertNotIn("function_parameter_type_changed", out)

    def test_packages_take_a_comma_separated_list(self):
        self.commit("crates/foo/src/lib.rs", "pub fn f(a: u16) -> u8 {\n    1\n}\n")
        code, out = self.run_main("--baseline-rev", self.base, "--packages", "bar,foo")
        self.assertEqual(code, 1, out)
        self.assertIn("Checked (2): bar foo", out)

    def test_empty_packages_pass_without_building(self):
        code, out = self.run_main("--baseline-rev", self.base, "--packages", "")
        self.assertEqual(code, 0, out)
        self.assertIn("No package to check", out)
        self.assertFalse([call for call in self.cargo_calls() if call.startswith(("doc", "semver-checks"))])

    def test_packages_none_of_them_published_pass_without_building(self):
        code, out = self.run_main("--baseline-rev", self.base, "--packages", "ghost")
        self.assertEqual(code, 0, out)
        self.assertIn("Checked (0)", out)
        self.assertFalse([call for call in self.cargo_calls() if call.startswith(("doc", "semver-checks"))])

    def test_baseline_rev_is_a_full_commit_id(self):
        for rev in ("main", "--list", self.base[:12], "0" * 40):
            with self.subTest(rev=rev):
                code, out = self.run_main("--baseline-rev", rev, "--packages", "foo")
                self.assertEqual(code, 2, out)

    def test_no_published_baseline_skips_with_a_note(self):
        for args in ((), ("--fetch",), ("--baseline-key",), ("--list",)):
            with self.subTest(args=args), mock.patch.object(semver_checks, "git", side_effect=AssertionError("git")):
                code, out = self.run_main(*args)
                self.assertEqual(code, 0, out)
                self.assertIn("no published baseline release", out)
        self.assertEqual(self.cargo_calls(), [])

    def test_baseline_rev_needs_packages(self):
        code, out = self.run_main("--baseline-rev", self.base)
        self.assertEqual(code, 2, out)


if __name__ == "__main__":
    unittest.main()
