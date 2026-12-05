"""Tests of signature_diff.py: the changed lines of a range that may change a public signature (ADR-0005 r8 item 4).

Each test commits in a temporary repository (git under `gitiso`) and runs `main` on the range. A fake `cargo` on PATH
answers `cargo metadata` with the workspace of the fixture.
"""

from __future__ import annotations

import contextlib
import io
import json
import os
import stat
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import signature_diff
from testsupport import temp_git_repo

LIB = "crates/foo/src/lib.rs"
SEED = """\
pub struct S {
    pub a: u8,
    b: u8,
}

pub enum E {
    A,
    B(u8),
}

pub trait T {
    fn m(&self) -> u8;
    fn d(&self) -> u8 {
        1
    }
}

pub fn f(a: u8) -> u8 {
    a
}

pub fn g<T>(a: T) -> T
where
    T: Clone,
{
    a
}

pub fn h(
    a: u8,
    b: u8,
) -> u8 {
    a + b
}

fn private(a: u8) -> u8 {
    a
}

fn bounded<T>(a: T) -> T
    where T: Clone,
{
    a
}

pub(crate) fn crate_only(a: u8) -> u8 {
    a
}

pub(super) fn super_only(a: u8) -> u8 {
    a
}

impl S {
    pub fn new() -> S {
        S { a: 0, b: 0 }
    }
}

impl Default for S {
    fn default() -> S {
        S::new()
    }
}

#[cfg(windows)]
pub fn w(a: u8) -> u8 {
    a
}

#[cfg(not(unix))]
pub struct N {
    pub x: u8,
}
"""
OTHER = "pub fn other(a: u8) -> u8 {\n    a\n}\n"


def metadata(root: Path) -> dict:
    def target(kind, path, name):
        return {"kind": [kind], "name": name, "src_path": str(root / path)}

    def package(name, lib_only=False):
        base = f"crates/{name}"
        targets = [target("lib", f"{base}/src/lib.rs", name)]
        if not lib_only:
            targets += [target("bin", f"{base}/src/main.rs", name), target("bin", f"{base}/src/bin/tool.rs", "tool"),
                        target("example", f"{base}/examples/demo.rs", "demo"), target("test", f"{base}/tests/it.rs", "it")]
        return {"name": name, "manifest_path": str(root / base / "Cargo.toml"), "targets": targets, "publish": None}

    return {"packages": [package("foo"), package("bar", lib_only=True)]}


class Fixture(unittest.TestCase):
    def setUp(self):
        stack = contextlib.ExitStack()
        self.addCleanup(stack.close)
        self.repo = stack.enter_context(temp_git_repo({LIB: SEED, "crates/bar/src/lib.rs": OTHER}))
        self.root = self.repo.dir
        bin_dir = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        (bin_dir / "metadata.json").write_text(json.dumps(metadata(self.root)))
        cargo = bin_dir / "cargo"
        cargo.write_text('#!/bin/sh\ncat "$(dirname "$0")/metadata.json"\n')
        cargo.chmod(cargo.stat().st_mode | stat.S_IXUSR)
        stack.enter_context(mock.patch.dict(os.environ, {"PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}"}))
        stack.enter_context(mock.patch.object(signature_diff, "ROOT", str(self.root)))
        self.base = self.repo.git("rev-parse", "HEAD")

    def commit(self, files, message="change"):
        """Writes `files` (name -> str, bytes or None to delete) and commits; returns the new head."""
        for name, content in files.items():
            target = self.root / name
            if content is None:
                target.unlink()
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(content if isinstance(content, bytes) else content.encode())
        self.repo.git("add", "-A")
        self.repo.git("commit", "-q", "-m", message)
        return self.repo.git("rev-parse", "HEAD")

    def edit(self, old, new, path=LIB):
        """Replaces `old` by `new` in `path` (once), commits; returns the new head."""
        text = (self.root / path).read_bytes().decode()
        self.assertEqual(text.count(old), 1, old)
        return self.commit({path: text.replace(old, new)})

    def run_main(self, *args):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = signature_diff.main(list(args))
        return code, out.getvalue(), err.getvalue()

    def candidates(self, head):
        """The exit code and the output of the range base..head."""
        code, out, _ = self.run_main(self.base, head)
        return code, out

    def line_of(self, rev, path, needle):
        """The 1-based number of the first line of `path` at `rev` that holds `needle`."""
        text = self.repo.git("show", f"{rev}:{path}")
        return next(number for number, line in enumerate(text.splitlines(), 1) if needle in line)

    def assertCandidate(self, head, sign, text, path=LIB):
        """`text` (a whole line) is reported with its number: in the base for `-`, in the head for `+`."""
        code, out = self.candidates(head)
        self.assertEqual(code, 1, out)
        number = self.line_of(self.base if sign == "-" else head, path, text)
        self.assertIn(f"{path}:{number}: {sign} {text}\n", out)

    def assertPasses(self, head):
        code, out = self.candidates(head)
        self.assertEqual((code, out), (0, ""))


class CandidateTests(Fixture):
    def test_pub_fn_param_changed_is_candidate(self):
        head = self.edit("pub fn f(a: u8) -> u8 {", "pub fn f(a: u16) -> u8 {")
        self.assertCandidate(head, "-", "pub fn f(a: u8) -> u8 {")
        self.assertCandidate(head, "+", "pub fn f(a: u16) -> u8 {")

    def test_a_changed_pub_line_is_a_candidate_whatever_the_part_that_changed(self):
        cases = {
            "return type": ("pub fn f(a: u8) -> u8 {", "pub fn f(a: u8) -> u16 {"),
            "generics": ("pub fn g<T>(a: T) -> T", "pub fn g<T, U>(a: T) -> T"),
            "visibility widened": ("fn private(a: u8) -> u8 {", "pub fn private(a: u8) -> u8 {"),
            "visibility narrowed": ("pub fn f(a: u8) -> u8 {", "pub(crate) fn f(a: u8) -> u8 {"),
            "pub use added": ("fn private(a: u8) -> u8 {", "pub use self::inner::Thing;\nfn private(a: u8) -> u8 {"),
            "pub field": ("    pub a: u8,", "    pub a: u16,"),
        }
        for name, (old, new) in cases.items():
            with self.subTest(name):
                self.setUp()
                head = self.edit(old, new)
                code, out = self.candidates(head)
                self.assertEqual(code, 1, out)
                self.assertIn(f"{LIB}:", out)

    def test_a_removed_pub_item_is_a_candidate(self):
        head = self.edit("pub fn f(a: u8) -> u8 {\n    a\n}\n\n", "")
        self.assertCandidate(head, "-", "pub fn f(a: u8) -> u8 {")

    def test_a_bound_of_a_pub_fn_is_a_candidate_on_its_own_line(self):
        head = self.edit("    T: Clone,\n{\n    a\n}\n\npub fn h", "    T: Copy,\n{\n    a\n}\n\npub fn h")
        self.assertCandidate(head, "+", "    T: Copy,")

    def test_a_where_line_is_a_candidate_even_of_a_private_fn(self):
        head = self.edit("    where T: Clone,", "    where T: Copy,")
        self.assertCandidate(head, "+", "    where T: Copy,")

    def test_a_field_line_in_a_pub_struct_is_a_candidate_though_it_is_private(self):
        head = self.edit("    b: u8,\n}", "    b: u16,\n}")
        self.assertCandidate(head, "+", "    b: u16,")

    def test_a_variant_line_in_a_pub_enum_is_a_candidate(self):
        head = self.edit("    B(u8),", "    B(u16),")
        self.assertCandidate(head, "+", "    B(u16),")

    def test_a_method_line_in_a_pub_trait_is_a_candidate_and_its_default_body_is_not(self):
        head = self.edit("    fn m(&self) -> u8;", "    fn m(&self) -> u16;")
        self.assertCandidate(head, "+", "    fn m(&self) -> u16;")
        self.setUp()
        self.assertPasses(self.edit("        1\n    }", "        2\n    }"))

    def test_an_impl_header_with_for_or_generics_is_a_candidate_and_an_inherent_one_is_not(self):
        for old, new in (("impl Default for S {", "impl Default for E {"), ("impl S {", "impl<T> S {")):
            with self.subTest(old):
                self.setUp()
                head = self.edit(old, new)
                self.assertCandidate(head, "+", new)
        self.setUp()
        self.assertPasses(self.edit("impl S {", "impl E {"))

    def test_an_added_impl_block_is_a_candidate_on_its_header_only(self):
        block = "impl Clone for S {\n    fn clone(&self) -> S {\n        S::new()\n    }\n}\n"
        head = self.edit("fn private(a: u8) -> u8 {", block + "\nfn private(a: u8) -> u8 {")
        code, out = self.candidates(head)
        self.assertEqual((code, out.count(": + ")), (1, 1), out)
        self.assertIn(": + impl Clone for S {\n", out)

    def test_a_continuation_line_of_a_signature_is_a_candidate_up_to_the_brace(self):
        for old, new in (("    b: u8,\n) -> u8 {", "    b: u16,\n) -> u8 {"), (") -> u8 {\n    a + b", ") -> u16 {\n    a + b")):
            with self.subTest(old):
                self.setUp()
                head = self.edit(old, new)
                code, out = self.candidates(head)
                self.assertEqual(code, 1, out)

    def test_every_cfg_is_read_cfg_windows_and_cfg_not_unix_included(self):
        head = self.edit("pub fn w(a: u8) -> u8 {", "pub fn w(a: u16) -> u8 {")
        self.assertCandidate(head, "+", "pub fn w(a: u16) -> u8 {")
        self.setUp()
        head = self.edit("    pub x: u8,", "    pub x: u16,")
        self.assertCandidate(head, "+", "    pub x: u16,")

    def test_the_output_names_the_old_line_of_a_removed_line_and_the_new_line_of_an_added_one(self):
        head = self.edit("pub fn f(a: u8) -> u8 {", "// one\n// two\npub fn f(a: u16) -> u8 {")
        old = self.line_of(self.base, LIB, "pub fn f(a: u8)")
        code, out = self.candidates(head)
        self.assertEqual(code, 1, out)
        self.assertEqual(out, f"{LIB}:{old}: - pub fn f(a: u8) -> u8 {{\n{LIB}:{old}: reach: foo\n"
                              f"{LIB}:{old + 2}: + pub fn f(a: u16) -> u8 {{\n{LIB}:{old + 2}: reach: foo\n")


class ReachTests(Fixture):
    HIDDEN, OPEN, DEEP = "crates/foo/src/hidden.rs", "crates/foo/src/open.rs", "crates/foo/src/open/deep.rs"

    def changed(self, files):
        """Commits `files` as the base, then each one with `a: u8` widened; returns the output of the range."""
        self.base = self.commit(files)
        code, out = self.candidates(self.commit({name: text.replace("a: u8", "a: u16") for name, text in files.items()}))
        self.assertEqual(code, 1, out)
        return out

    def test_private_mod_ancestor_prints_reach_hint(self):
        out = self.changed({LIB: "mod hidden;\npub mod open;\n", self.HIDDEN: "pub fn p(a: u8) {}\n",
                            self.OPEN: "pub mod deep;\n", self.DEEP: "pub fn q(a: u8) {}\n"})
        self.assertEqual(out, "".join(
            f"{self.HIDDEN}:1: {sign} pub fn p(a: {width}) {{}}\n{self.HIDDEN}:1: reach: foo::hidden\n"
            f"{self.HIDDEN}:1: reach: private-mod {LIB}:1\n" for sign, width in (("-", "u8"), ("+", "u16"))) + "".join(
            f"{self.DEEP}:1: {sign} pub fn q(a: {width}) {{}}\n{self.DEEP}:1: reach: foo::open::deep\n" for sign, width in
            (("-", "u8"), ("+", "u16"))))

    def test_a_restricted_or_deeper_private_mod_is_named_and_the_nearest_one_to_the_root_wins(self):
        out = self.changed({LIB: "pub mod open;\n", self.OPEN: "pub(crate) mod deep;\n", self.DEEP: "pub fn q(a: u8) {}\n"})
        self.assertIn(f"{self.DEEP}:1: reach: private-mod {self.OPEN}:1\n", out)
        self.assertEqual(out.count("private-mod"), 2, out)

    def test_a_mod_file_and_a_nested_directory_are_followed(self):
        out = self.changed({LIB: "pub mod open;\n", "crates/foo/src/open/mod.rs": "mod deep;\n",
                            self.DEEP: "pub fn q(a: u8) {}\n"})
        self.assertIn(f"{self.DEEP}:1: reach: foo::open::deep\n", out)
        self.assertIn(f"{self.DEEP}:1: reach: private-mod crates/foo/src/open/mod.rs:1\n", out)

    def test_a_file_no_mod_declaration_reaches_is_not_reported_as_reachable(self):
        out = self.changed({LIB: "pub mod open;\n", "crates/foo/src/stray.rs": "pub fn s(a: u8) {}\n"})
        self.assertIn("crates/foo/src/stray.rs:1: reach: foo::? (no mod declaration reaches this file)\n", out)
        self.assertNotIn("private-mod", out)

    def test_the_crate_root_reaches_itself(self):
        head = self.edit("pub fn f(a: u8) -> u8 {", "pub fn f(a: u16) -> u8 {")
        code, out = self.candidates(head)
        self.assertEqual(code, 1, out)
        self.assertIn(f"{LIB}:{self.line_of(head, LIB, 'pub fn f(a: u16)')}: reach: foo\n", out)
        self.assertNotIn("private-mod", out)


class PassTests(Fixture):
    def test_a_private_fn_and_a_restricted_pub_pass(self):
        for old, new in (("fn private(a: u8) -> u8 {", "fn private(a: u16) -> u8 {"),
                         ("pub(crate) fn crate_only(a: u8)", "pub(crate) fn crate_only(a: u16)"),
                         ("pub(super) fn super_only(a: u8)", "pub(super) fn super_only(a: u16)")):
            with self.subTest(old):
                self.setUp()
                self.assertPasses(self.edit(old, new))

    def test_a_body_only_hunk_passes(self):
        self.assertPasses(self.edit("    a + b\n}", "    b + a\n}"))
        self.setUp()
        self.assertPasses(self.edit("        S { a: 0, b: 0 }", "        S { a: 1, b: 0 }"))

    def test_a_comment_or_doc_only_hunk_passes(self):
        self.assertPasses(self.edit("pub struct S {", "/// A pub fn f(a: u8) in prose.\n// pub fn g(a: u8)\n"
                                    "/* pub fn h(a: u8) {} */\npub struct S {"))

    def test_a_test_file_and_a_non_library_target_pass(self):
        files = {name: "pub fn x(a: u8) -> u8 {\n    a\n}\n" for name in (
            "crates/foo/src/tests.rs", "crates/foo/src/shapes_tests.rs", "crates/foo/src/main.rs",
            "crates/foo/src/bin/tool.rs", "crates/foo/examples/demo.rs", "crates/foo/tests/it.rs")}
        self.base = self.commit(files)
        self.assertPasses(self.commit({name: text.replace("a: u8", "a: u16") for name, text in files.items()}))

    def test_a_range_with_no_rust_file_and_an_empty_range_pass(self):
        self.assertPasses(self.commit({"README.md": "pub fn f(a: u8)\n"}))
        self.assertEqual(self.run_main(self.base, self.base), (0, "", ""))


class EdgeTests(Fixture):
    def test_a_rename_with_the_signature_unchanged_passes_and_with_it_changed_names_the_new_path(self):
        self.base = self.commit({"crates/foo/src/old.rs": SEED})
        self.repo.git("mv", "crates/foo/src/old.rs", "crates/foo/src/new.rs")
        self.repo.git("commit", "-q", "-m", "rename")
        self.assertPasses(self.repo.git("rev-parse", "HEAD"))
        head = self.edit("pub fn f(a: u8) -> u8 {", "pub fn f(a: u16) -> u8 {", "crates/foo/src/new.rs")
        self.assertCandidate(head, "+", "pub fn f(a: u16) -> u8 {", path="crates/foo/src/new.rs")

    def test_crlf_lines_are_read_and_printed_without_the_carriage_return(self):
        crlf = SEED.replace("\n", "\r\n")
        self.base = self.commit({LIB: crlf})
        head = self.edit("pub fn f(a: u8) -> u8 {", "pub fn f(a: u16) -> u8 {")
        code, out = self.candidates(head)
        self.assertEqual(code, 1, out)
        self.assertNotIn("\r", out)
        self.assertIn(": + pub fn f(a: u16) -> u8 {\n", out)
        self.setUp()
        self.base = self.commit({LIB: crlf})
        self.assertPasses(self.edit("    a + b\r\n}", "    b + a\r\n}"))

    def test_a_newline_in_a_path_is_escaped_in_the_output(self):
        name = "crates/foo/src/we\nird.rs"
        self.base = self.commit({name: SEED})
        head = self.edit("pub fn f(a: u8) -> u8 {", "pub fn f(a: u16) -> u8 {", name)
        code, out = self.candidates(head)
        self.assertEqual(code, 1, out)
        self.assertTrue(all(line.startswith("crates/foo/src/we\\nird.rs:") for line in out.splitlines()), out)

    def test_a_path_that_is_not_utf8_is_read_and_escaped_in_the_output(self):
        name = "crates/foo/src/\udcffweird.rs"
        scratch = self.root / "scratch.txt"
        blobs = []
        for text in (SEED, SEED.replace("pub fn f(a: u8)", "pub fn f(a: u16)")):
            scratch.write_text(text)
            blobs.append(self.repo.git("hash-object", "-w", "scratch.txt"))
        heads = []
        for blob in blobs:
            self.repo.git("update-index", "--add", "--cacheinfo", f"100644,{blob},{name}")
            self.repo.git("commit", "-q", "-m", "weird")
            heads.append(self.repo.git("rev-parse", "HEAD"))
        self.base = heads[0]
        code, out = self.candidates(heads[1])
        self.assertEqual(code, 1, out)
        self.assertIn("crates/foo/src/\\udcffweird.rs:", out)

    def test_a_binary_rust_file_is_a_candidate_it_cannot_be_read(self):
        self.base = self.commit({"crates/foo/src/blob.rs": b"pub fn f(a: u8)\x00\x01"})
        head = self.commit({"crates/foo/src/blob.rs": b"pub fn f(a: u16)\x00\x02"})
        code, out = self.candidates(head)
        self.assertEqual(code, 1, out)
        self.assertIn("crates/foo/src/blob.rs:0: binary file changed\n", out)

    def test_a_rev_that_is_option_like_short_unknown_or_not_a_commit_is_exit_2(self):
        head = self.edit("pub fn f(a: u8) -> u8 {", "pub fn f(a: u16) -> u8 {")
        tree = self.repo.git("rev-parse", "HEAD^{tree}")
        for rev in ("--output=x", "-p", self.base[:7], "HEAD", "0" * 40, tree, ""):
            with self.subTest(rev):
                code, out, err = self.run_main(rev, head)
                self.assertEqual((code, out), (2, ""))
                self.assertNotEqual(err, "")
        self.assertEqual(self.run_main(self.base)[0], 2)
        self.assertEqual(self.run_main(self.base, head, head)[0], 2)
        self.assertEqual(self.run_main()[0], 2)

    def test_a_git_diff_that_fails_is_exit_2_never_0(self):
        head = self.edit("pub fn f(a: u8) -> u8 {", "pub fn f(a: u16) -> u8 {")
        blob = self.repo.git("rev-parse", f"{head}:{LIB}")
        (self.root / ".git" / "objects" / blob[:2] / blob[2:]).unlink()
        code, out, err = self.run_main(self.base, head)
        self.assertEqual((code, out), (2, ""))
        self.assertNotEqual(err, "")


class ChangedLibsTests(Fixture):
    def test_the_changed_libs_are_exactly_the_library_crates_the_range_touches(self):
        head = self.edit("pub fn other(a: u8)", "pub fn other(a: u16)", "crates/bar/src/lib.rs")
        self.assertEqual(self.run_main("--changed-libs", self.base, head), (0, "bar\n", ""))
        both = self.edit("    a + b\n}", "    b + a\n}")
        self.assertEqual(self.run_main("--changed-libs", self.base, both), (0, "bar,foo\n", ""))

    def test_a_manifest_change_touches_its_crate(self):
        head = self.commit({"crates/foo/Cargo.toml": '[package]\nname = "foo"\n'})
        self.assertEqual(self.run_main("--changed-libs", self.base, head), (0, "foo\n", ""))

    def test_a_docs_only_test_only_or_binary_only_range_touches_no_crate(self):
        head = self.commit({"README.md": "x\n", "crates/foo/src/tests.rs": "fn t() {}\n", "crates/foo/src/main.rs": "fn main() {}\n",
                            "crates/foo/tests/it.rs": "fn t() {}\n"})
        self.assertEqual(self.run_main("--changed-libs", self.base, head), (0, "", ""))

    def test_changed_libs_refuses_a_bad_rev_like_the_check(self):
        self.assertEqual(self.run_main("--changed-libs", "0" * 40, self.base)[0], 2)
        self.assertEqual(self.run_main("--changed-libs", self.base)[0], 2)


if __name__ == "__main__":
    unittest.main()
