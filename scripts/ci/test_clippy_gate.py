"""Tests of clippy_gate.py: the clippy findings of a run against the recorded baseline (ADR-0029 r13).

The fixtures are cargo `--message-format=json` lines written by hand with the fields of a real
`compiler-message` line (package_id, target, message.code.code, message.level, message.spans[]).
The tests run the command line, as the workflow does.
"""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRIPT = HERE / "clippy_gate.py"
COMMITTED = HERE / "clippy-baseline.tsv"
HEADER = "lint\tpath\tcount\n"


def message(code, path, line=1, level="warning", text="finding", column=1):
    """One cargo `compiler-message` line holding a rustc diagnostic with a primary span."""
    diagnostic = {
        "$message_type": "diagnostic",
        "message": text,
        "code": {"code": code, "explanation": None} if code else None,
        "level": level,
        "spans": [{"file_name": path, "line_start": line, "column_start": column, "is_primary": True}],
        "children": [],
        "rendered": f"{level}: {text}\n",
    }
    return {"reason": "compiler-message", "package_id": "p 0.1.0 (path+file:///w/p)",
            "manifest_path": "/w/p/Cargo.toml", "target": {"name": "p", "kind": ["lib"]}, "message": diagnostic}


def noise():
    """The lines of a run that are not diagnostics."""
    return [{"reason": "compiler-artifact", "package_id": "p 0.1.0 (path+file:///w/p)", "fresh": False},
            {"reason": "build-finished", "success": True}]


def lines_of(*messages):
    return "".join(json.dumps(item) + "\n" for item in noise() + list(messages))


def baseline_of(*rows):
    return HEADER + "".join(f"{lint}\t{path}\t{count}\n" for lint, path, count in rows)


class GateCase(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.directory = Path(directory.name)

    def file(self, name, text):
        path = self.directory / name
        path.write_text(text, encoding="utf-8", newline="")
        return str(path)

    def run_gate(self, *arguments):
        done = subprocess.run([sys.executable, str(SCRIPT), *arguments], capture_output=True, text=True,
                              encoding="utf-8", check=False)
        return done.returncode, done.stdout, done.stderr

    def check(self, baseline, messages, status=0, base=None, summary=None):
        arguments = ["check", "--baseline", self.file("baseline.tsv", baseline),
                     "--messages", self.file("run.json", messages), "--cargo-status", str(status)]
        if base is not None:
            arguments += ["--base-baseline", self.file("base.tsv", base)]
        if summary is not None:
            arguments += ["--summary", summary]
        return self.run_gate(*arguments)

    def write(self, *runs):
        output = self.directory / "out.tsv"
        files = [self.file(f"run{at}.json", run) for at, run in enumerate(runs)]
        code, out, err = self.run_gate("write", "--messages", *files, "--output", str(output))
        return code, out, err, (output.read_text(encoding="utf-8") if output.exists() else None)


class CheckAgainstBaseline(GateCase):
    def test_excess_count_fails_with_annotation(self):
        code, out, _ = self.check(baseline_of(("clippy::needless_borrow", "a.rs", 1)),
                                  lines_of(message("clippy::needless_borrow", "a.rs", 3),
                                           message("clippy::needless_borrow", "a.rs", 7)))
        self.assertEqual(code, 1)
        self.assertIn("::error file=a.rs,line=7::clippy::needless_borrow: 2 findings, baseline 1\n", out)

    def test_equal_or_lower_count_passes_lower_prints_notice(self):
        baseline = baseline_of(("clippy::a", "x.rs", 2), ("clippy::b", "y.rs", 3))
        code, out, _ = self.check(baseline, lines_of(message("clippy::a", "x.rs", 1), message("clippy::a", "x.rs", 2),
                                                     message("clippy::b", "y.rs", 1)))
        self.assertEqual(code, 0)
        self.assertNotIn("::error", out)
        self.assertIn("::notice::clippy baseline row is stale: clippy::b y.rs is 1, baseline 3\n", out)
        self.assertNotIn("clippy::a x.rs", out)

    def test_lower_count_does_not_excuse_another_key_over_baseline(self):
        baseline = baseline_of(("clippy::a", "x.rs", 3), ("clippy::b", "y.rs", 1))
        code, out, _ = self.check(baseline, lines_of(message("clippy::a", "x.rs", 1), message("clippy::b", "y.rs", 1),
                                                     message("clippy::b", "y.rs", 2)))
        self.assertEqual(code, 1)
        self.assertIn("::error file=y.rs,line=2::clippy::b: 2 findings, baseline 1\n", out)
        self.assertIn("::notice::", out)

    def test_absent_row_counts_zero(self):
        code, out, _ = self.check(baseline_of(("clippy::a", "x.rs", 1)), lines_of(message("clippy::z", "z.rs", 4)))
        self.assertEqual(code, 1)
        self.assertIn("::error file=z.rs,line=4::clippy::z: 1 findings, baseline 0\n", out)

    def test_key_is_the_lint_and_path_pair(self):
        baseline = baseline_of(("clippy::a", "x.rs", 1))
        cases = {
            "a new lint at a known path": [message("clippy::b", "x.rs")],
            "a known lint at a new path": [message("clippy::a", "y.rs")],
            "both new": [message("clippy::b", "y.rs")],
            "a renamed path": [message("clippy::a", "renamed.rs")],
        }
        for name, found in cases.items():
            with self.subTest(name):
                code, out, _ = self.check(baseline, lines_of(*found))
                self.assertEqual(code, 1)
                self.assertIn("::error file=", out)
        _, out, _ = self.check(baseline, lines_of(message("clippy::a", "renamed.rs")))
        self.assertIn("::notice::clippy baseline row is stale: clippy::a x.rs is 0, baseline 1\n", out)

    def test_deny_level_clippy_lint_counts_like_warning(self):
        baseline = baseline_of(("clippy::approx_constant", "m.rs", 1))
        denied = message("clippy::approx_constant", "m.rs", 4, level="error")
        code, out, _ = self.check(baseline, lines_of(denied), status=101)
        self.assertEqual((code, out), (0, ""))
        second = message("clippy::approx_constant", "m.rs", 9, level="error")
        code, out, _ = self.check(baseline, lines_of(denied, second), status=101)
        self.assertEqual(code, 1)
        self.assertIn("::error file=m.rs,line=9::clippy::approx_constant: 2 findings, baseline 1\n", out)

    def test_rustc_lint_without_the_clippy_prefix_is_keyed_by_its_code(self):
        code, out, _ = self.check(baseline_of(), lines_of(message("unused_imports", "u.rs", 2)))
        self.assertEqual(code, 1)
        self.assertIn("::error file=u.rs,line=2::unused_imports: 1 findings, baseline 0\n", out)

    def test_the_same_finding_from_two_targets_counts_once(self):
        twice = [message("clippy::a", "x.rs", 5, text="same"), message("clippy::a", "x.rs", 5, text="same")]
        code, out, _ = self.check(baseline_of(("clippy::a", "x.rs", 1)), lines_of(*twice))
        self.assertEqual((code, out), (0, ""))

    def test_windows_separators_are_the_same_path(self):
        code, out, _ = self.check(baseline_of(("clippy::a", "crates/x/src/lib.rs", 1)),
                                  lines_of(message("clippy::a", "crates\\x\\src\\lib.rs", 5)))
        self.assertEqual((code, out), (0, ""))

    def test_a_warning_without_a_code_is_not_a_finding(self):
        code, out, _ = self.check(baseline_of(), lines_of(message(None, "x.rs", text="3 warnings emitted")))
        self.assertEqual((code, out), (0, ""))

    def test_a_finding_without_a_span_is_keyed_by_no_span(self):
        spanless = message("clippy::a", "x.rs", 3)
        spanless["message"]["spans"] = []
        code, out, _ = self.check(baseline_of(("clippy::a", "<no span>", 1)), lines_of(spanless))
        self.assertEqual((code, out), (0, ""))
        code, out, _ = self.check(baseline_of(), lines_of(spanless))
        self.assertEqual(code, 1)
        self.assertIn("::error::clippy::a: 1 findings, baseline 0\n", out)

    def test_characters_of_a_path_that_end_an_annotation_property_are_escaped(self):
        code, out, _ = self.check(baseline_of(), lines_of(message("clippy::a", "dir,with:odd%name.rs", 3)))
        self.assertEqual(code, 1)
        self.assertIn("::error file=dir%2Cwith%3Aodd%25name.rs,line=3::", out)


class CompileErrors(GateCase):
    def test_compile_error_without_code_fails(self):
        error = message(None, "x.rs", 8, level="error", text="mismatched")
        code, out, _ = self.check(baseline_of(), lines_of(error), status=101)
        self.assertEqual(code, 1)
        self.assertIn("::error file=x.rs,line=8::compile error: mismatched\n", out)

    def test_a_rustc_error_code_is_a_compile_error(self):
        error = message("E0308", "x.rs", 2, level="error", text="mismatched types")
        code, out, _ = self.check(baseline_of(), lines_of(error), status=101)
        self.assertEqual(code, 1)
        self.assertIn("::error file=x.rs,line=2::compile error: mismatched types\n", out)

    def test_a_compile_error_never_passes_because_the_lint_counts_are_within_baseline(self):
        baseline = baseline_of(("clippy::a", "x.rs", 5))
        error = message(None, "x.rs", 9, level="error", text="broken")
        code, out, _ = self.check(baseline, lines_of(message("clippy::a", "x.rs", 1), error), status=101)
        self.assertEqual(code, 1)
        self.assertIn("compile error: broken", out)

    def test_aborting_epilogue_after_a_deny_level_lint_is_not_a_compile_error(self):
        baseline = baseline_of(("clippy::approx_constant", "m.rs", 1))
        epilogue = message(None, "m.rs", level="error", text="aborting due to 1 previous error; 2 warnings emitted")
        epilogue["message"]["spans"] = []
        denied = message("clippy::approx_constant", "m.rs", 4, level="error")
        code, out, _ = self.check(baseline, lines_of(denied, epilogue), status=101)
        self.assertEqual((code, out), (0, ""))

    def test_cargo_nonzero_without_messages_fails(self):
        code, out, _ = self.check(baseline_of(), lines_of(), status=101)
        self.assertEqual(code, 1)
        self.assertIn("::error::cargo exited 101 and printed no error message\n", out)

    def test_cargo_nonzero_with_warnings_only_fails(self):
        baseline = baseline_of(("clippy::a", "x.rs", 1))
        code, out, _ = self.check(baseline, lines_of(message("clippy::a", "x.rs", 1)), status=1)
        self.assertEqual(code, 1)
        self.assertIn("::error::cargo exited 1 and printed no error message\n", out)

    def test_cargo_zero_with_an_empty_stream_passes(self):
        code, out, _ = self.check(baseline_of(), lines_of(), status=0)
        self.assertEqual((code, out), (0, ""))


class MalformedInput(GateCase):
    def test_malformed_baseline_exits_2(self):
        cases = {
            "empty": "",
            "wrong header": "lint\tfile\tcount\n",
            "byte order mark": "﻿" + HEADER,
            "count not a number": HEADER + "clippy::a\tx.rs\tmany\n",
            "count negative": HEADER + "clippy::a\tx.rs\t-1\n",
            "count zero": HEADER + "clippy::a\tx.rs\t0\n",
            "count missing": HEADER + "clippy::a\tx.rs\t\n",
            "two fields": HEADER + "clippy::a\tx.rs\n",
            "four fields": HEADER + "clippy::a\tx.rs\t1\textra\n",
            "empty path": HEADER + "clippy::a\t\t1\n",
            "unsorted": HEADER + "clippy::b\tx.rs\t1\nclippy::a\tx.rs\t1\n",
            "crlf": HEADER.replace("\n", "\r\n") + "clippy::a\tx.rs\t1\r\n",
            "no final newline": HEADER + "clippy::a\tx.rs\t1",
        }
        for name, text in cases.items():
            with self.subTest(name):
                code, out, err = self.check(text, lines_of())
                self.assertEqual((code, out), (2, ""))
                self.assertTrue(err.startswith("clippy_gate: "), err)

    def test_header_only_baseline_is_valid(self):
        code, out, _ = self.check(HEADER, lines_of())
        self.assertEqual((code, out), (0, ""))

    def test_duplicate_baseline_row_exits_2(self):
        code, out, err = self.check(HEADER + "clippy::a\tx.rs\t1\nclippy::a\tx.rs\t2\n", lines_of())
        self.assertEqual((code, out), (2, ""))
        self.assertTrue(err.startswith("clippy_gate: "), err)
        self.assertIn("duplicate", err)

    def test_missing_baseline_file_exits_2(self):
        code, out, err = self.run_gate("check", "--baseline", str(self.directory / "absent.tsv"),
                                       "--messages", self.file("run.json", lines_of()), "--cargo-status", "0")
        self.assertEqual((code, out), (2, ""))
        self.assertTrue(err.startswith("clippy_gate: "), err)

    def test_unreadable_baseline_path_exits_2(self):
        code, out, err = self.run_gate("check", "--baseline", str(self.directory), "--messages",
                                       self.file("run.json", lines_of()), "--cargo-status", "0")
        self.assertEqual((code, out), (2, ""))
        self.assertTrue(err.startswith("clippy_gate: "), err)

    def test_missing_messages_file_exits_2(self):
        code, out, err = self.run_gate("check", "--baseline", self.file("b.tsv", HEADER), "--messages",
                                       str(self.directory / "absent.json"), "--cargo-status", "0")
        self.assertEqual((code, out), (2, ""))
        self.assertTrue(err.startswith("clippy_gate: "), err)

    def test_messages_that_are_not_json_lines_exit_2(self):
        for name, text in {"text": "warning: unused\n", "array": "[1]\n", "truncated": '{"reason": "compiler-mess'}.items():
            with self.subTest(name):
                code, out, err = self.check(HEADER, text)
                self.assertEqual((code, out), (2, ""))
                self.assertTrue(err.startswith("clippy_gate: "), err)

    def test_a_cargo_status_that_is_not_a_number_exits_2(self):
        code, out, err = self.run_gate("check", "--baseline", self.file("b.tsv", HEADER), "--messages",
                                       self.file("run.json", lines_of()), "--cargo-status", "x")
        self.assertEqual((code, out), (2, ""))
        self.assertTrue(err.startswith("clippy_gate: "), err)


class Growth(GateCase):
    def test_base_baseline_growth_warns(self):
        base = baseline_of(("clippy::a", "x.rs", 1), ("clippy::c", "z.rs", 4))
        head = baseline_of(("clippy::a", "x.rs", 2), ("clippy::b", "y.rs", 1), ("clippy::c", "z.rs", 3))
        found = lines_of(message("clippy::a", "x.rs", 1), message("clippy::a", "x.rs", 2), message("clippy::b", "y.rs", 1),
                         message("clippy::c", "z.rs", 1), message("clippy::c", "z.rs", 2), message("clippy::c", "z.rs", 3))
        code, out, _ = self.check(head, found, base=base)
        self.assertEqual(code, 0)
        warnings = [line for line in out.splitlines() if line.startswith("::warning::")]
        self.assertEqual(warnings, ["::warning::clippy baseline grew clippy::a x.rs",
                                    "::warning::clippy baseline grew clippy::b y.rs"])

    def test_no_growth_prints_no_warning(self):
        same = baseline_of(("clippy::a", "x.rs", 1))
        code, out, _ = self.check(same, lines_of(message("clippy::a", "x.rs", 1)), base=same)
        self.assertEqual((code, out), (0, ""))

    def test_an_absent_base_baseline_gives_no_warning(self):
        head = baseline_of(("clippy::a", "x.rs", 1))
        code, out, _ = self.run_gate("check", "--baseline", self.file("head.tsv", head), "--messages",
                                     self.file("run.json", lines_of(message("clippy::a", "x.rs", 1))),
                                     "--base-baseline", str(self.directory / "absent.tsv"), "--cargo-status", "0")
        self.assertEqual((code, out), (0, ""))

    def test_a_malformed_base_baseline_exits_2(self):
        code, out, err = self.check(baseline_of(), lines_of(), base="not a baseline\n")
        self.assertEqual((code, out), (2, ""))
        self.assertTrue(err.startswith("clippy_gate: "), err)


class Summary(GateCase):
    def test_summary_table_lists_every_row(self):
        summary = self.directory / "summary.md"
        summary.write_text("earlier step\n", encoding="utf-8")
        baseline = baseline_of(("clippy::a", "x.rs", 2), ("clippy::b", "y.rs", 1))
        found = lines_of(message("clippy::a", "x.rs", 1), message("clippy::a", "x.rs", 2), message("clippy::a", "x.rs", 3),
                         message("clippy::c", "z.rs", 1))
        code, _, _ = self.check(baseline, found, summary=str(summary))
        self.assertEqual(code, 1)
        text = summary.read_text(encoding="utf-8")
        self.assertTrue(text.startswith("earlier step\n"))
        self.assertIn("| lint | path | head | baseline |\n", text)
        for row in ("| clippy::a | x.rs | 3 | 2 |", "| clippy::b | y.rs | 0 | 1 |", "| clippy::c | z.rs | 1 | 0 |"):
            self.assertIn(row + "\n", text)


class Write(GateCase):
    def test_write_is_sorted_max_per_lint_path(self):
        first = lines_of(message("clippy::b", "y.rs", 1), message("clippy::a", "x.rs", 1), message("clippy::a", "x.rs", 2))
        second = lines_of(message("clippy::a", "x.rs", 1), message("clippy::a", "w.rs", 1), message("clippy::b", "y.rs", 1),
                          message("clippy::b", "y.rs", 2), message("clippy::b", "y.rs", 3))
        code, _, _, text = self.write(first, second)
        self.assertEqual(code, 0)
        self.assertEqual(text, baseline_of(("clippy::a", "w.rs", 1), ("clippy::a", "x.rs", 2), ("clippy::b", "y.rs", 3)))

    def test_write_holds_no_message_text_and_no_line_number(self):
        _, _, _, text = self.write(lines_of(message("clippy::a", "x.rs", 4711, text="a secret message")))
        self.assertEqual(text, baseline_of(("clippy::a", "x.rs", 1)))

    def test_write_skips_lines_that_are_not_findings(self):
        _, _, _, text = self.write(lines_of(message("clippy::a", "m.rs"), message(None, "m.rs", text="1 warning emitted")))
        self.assertEqual(text, baseline_of(("clippy::a", "m.rs", 1)))

    def test_write_refuses_a_deny_level_finding_and_writes_nothing(self):
        denied = message("clippy::approx_constant", "m.rs", 6, level="error")
        code, out, _, text = self.write(lines_of(message("clippy::a", "m.rs"), denied))
        self.assertEqual(code, 1)
        self.assertIn("::error file=m.rs,line=6::deny-level lint is never baselined: clippy::approx_constant\n", out)
        self.assertIsNone(text)

    def test_write_refuses_a_compile_error_and_writes_nothing(self):
        code, out, _, text = self.write(lines_of(message(None, "x.rs", level="error", text="broken")))
        self.assertEqual(code, 1)
        self.assertIn("compile error: broken", out)
        self.assertIsNone(text)

    def test_write_of_a_clean_run_is_the_header_alone(self):
        code, _, _, text = self.write(lines_of())
        self.assertEqual((code, text), (0, HEADER))

    def test_write_output_passes_check_of_the_same_run(self):
        run = lines_of(message("clippy::a", "x.rs", 1), message("clippy::b", "y.rs", 2))
        _, _, _, text = self.write(run)
        self.assertIsNotNone(text)
        code, out, _ = self.check(text, run)
        self.assertEqual((code, out), (0, ""))


OUT_DIR_FILE = "build/spark-ui-themes-fluent-1bb47ff800076aaf/out/xaml/compiled_xaml.rs"
OUT_DIR_KEY = "<OUT_DIR:spark-ui-themes-fluent>/xaml/compiled_xaml.rs"
RUST_SRC_KEY = "<rust-src>/library/core/src/macros/mod.rs"
HOST_PATH_PARTS = ("/Users/", "/home/", "/private/", "/tmp", "C:/", "C:\\")


class HostPaths(GateCase):
    """CR-9: a baseline key never names the machine that wrote it; build-script and toolchain paths are normalised."""

    def write_rows(self, *findings):
        code, out, err, text = self.write(lines_of(*findings))
        self.assertEqual(code, 0, out + err)
        return text

    def test_an_absolute_out_dir_path_is_keyed_by_package_and_relative_path(self):
        text = self.write_rows(message("clippy::needless_borrow", f"/w/scratch/debug/{OUT_DIR_FILE}"))
        self.assertEqual(text, baseline_of(("clippy::needless_borrow", OUT_DIR_KEY, 1)))

    def test_a_relative_out_dir_path_has_the_same_key(self):
        text = self.write_rows(message("clippy::needless_borrow", f"target/debug/{OUT_DIR_FILE}"))
        self.assertEqual(text, baseline_of(("clippy::needless_borrow", OUT_DIR_KEY, 1)))

    def test_out_dir_paths_of_two_machines_count_as_one_key(self):
        text = self.write_rows(message("clippy::needless_borrow", f"/Users/a/t/debug/{OUT_DIR_FILE}"))
        run = lines_of(message("clippy::needless_borrow", "D:\\ci\\target\\debug\\" + OUT_DIR_FILE))
        code, out, _ = self.check(text, run)
        self.assertEqual((code, out), (0, ""))

    def test_the_directory_per_package_out_dir_layout_of_a_ci_runner_has_the_same_key(self):
        ci_path = "/home/runner/work/spark-ui/spark-ui/target/debug/build/spark-ui-themes-fluent/b1ed80127074e4e3/out/xaml/compiled_xaml.rs"
        text = self.write_rows(message("clippy::clone_on_copy", ci_path))
        self.assertEqual(text, baseline_of(("clippy::clone_on_copy", OUT_DIR_KEY, 1)))

    def test_a_package_name_with_hyphens_keeps_all_of_them(self):
        text = self.write_rows(message("dead_code", "/t/debug/build/sparkdock-ui-themes-fluent-f5489e49e5c164d2/out/assets.rs"))
        self.assertEqual(text, baseline_of(("dead_code", "<OUT_DIR:sparkdock-ui-themes-fluent>/assets.rs", 1)))

    def test_toolchain_source_path_is_keyed_below_rust_src(self):
        unix = "/Users/u/.rustup/toolchains/stable-x86_64-apple-darwin/lib/rustlib/src/rust/library/core/src/macros/mod.rs"
        windows = "C:\\Users\\u\\.rustup\\toolchains\\stable\\lib\\rustlib\\src\\rust\\library\\core\\src\\macros\\mod.rs"
        for path in (unix, windows):
            text = self.write_rows(message("clippy::cloned_ref_to_slice_refs", path))
            self.assertEqual(text, baseline_of(("clippy::cloned_ref_to_slice_refs", RUST_SRC_KEY, 1)))

    def test_a_remapped_toolchain_source_path_is_keyed_below_rust_src(self):
        remapped = "/rustc/" + "0a" * 20 + "/library/core/src/macros/mod.rs"
        text = self.write_rows(message("clippy::cloned_ref_to_slice_refs", remapped))
        self.assertEqual(text, baseline_of(("clippy::cloned_ref_to_slice_refs", RUST_SRC_KEY, 1)))

    def test_a_workspace_relative_path_is_unchanged(self):
        text = self.write_rows(message("clippy::a", "src/SparkUI.Base/lib.rs"))
        self.assertEqual(text, baseline_of(("clippy::a", "src/SparkUI.Base/lib.rs", 1)))

    def test_write_exits_2_on_any_other_absolute_path_and_writes_nothing(self):
        for path in ("/Users/u/.cargo/registry/src/x/lib.rs", "C:/work/x.rs"):
            code, _, err, text = self.write(lines_of(message("clippy::a", path)))
            self.assertEqual(code, 2, path)
            self.assertIn("clippy_gate:", err)
            self.assertIsNone(text)

    def test_check_exits_2_on_any_other_absolute_path(self):
        code, _, err = self.check(baseline_of(), lines_of(message("clippy::a", "/home/runner/work/x.rs")))
        self.assertEqual(code, 2)
        self.assertIn("clippy_gate:", err)

    def test_a_baseline_row_with_an_absolute_path_exits_2(self):
        for path in ("/tmp/x/out/a.rs", "C:/x/a.rs"):
            code, _, err = self.check(baseline_of(("clippy::a", path, 1)), lines_of())
            self.assertEqual(code, 2, path)
            self.assertIn("clippy_gate:", err)

    def test_an_absolute_path_on_a_compile_error_still_fails_the_run(self):
        run = lines_of(message(None, "/Users/u/.cargo/registry/src/x/lib.rs", level="error", text="broken"))
        code, out, _ = self.check(baseline_of(), run)
        self.assertEqual(code, 1)
        self.assertIn("compile error: broken", out)


class CommittedBaseline(GateCase):
    def test_committed_baseline_names_no_machine(self):
        for number, line in enumerate(COMMITTED.read_text(encoding="utf-8").splitlines()[1:], 2):
            for part in HOST_PATH_PARTS:
                self.assertNotIn(part, line, f"row {number} names the machine that wrote it")
            self.assertFalse(line.split("\t")[1].startswith("/"), f"row {number} is an absolute path")

    def test_committed_baseline_is_a_valid_baseline(self):
        self.assertTrue(COMMITTED.is_file(), "scripts/ci/clippy-baseline.tsv is missing")
        code, out, err = self.run_gate("check", "--baseline", str(COMMITTED), "--messages",
                                       self.file("run.json", lines_of()), "--cargo-status", "0")
        self.assertEqual(code, 0, err)
        self.assertNotIn("::error", out)

    @unittest.skipUnless(os.environ.get("CLIPPY_GATE_REAL_RUNS"),
                         "CLIPPY_GATE_REAL_RUNS names the JSON of real clippy runs (a path list): too large to commit")
    def test_baseline_matches_write_of_real_run(self):
        runs = [path for path in os.environ["CLIPPY_GATE_REAL_RUNS"].split(os.pathsep) if path]
        output = self.directory / "fresh.tsv"
        code, out, err = self.run_gate("write", "--messages", *runs, "--output", str(output))
        self.assertEqual(code, 0, out + err)
        self.assertEqual(output.read_text(encoding="utf-8"), COMMITTED.read_text(encoding="utf-8"))
        code, out, err = self.run_gate("check", "--baseline", str(COMMITTED), "--messages", runs[0], "--cargo-status",
                                       os.environ.get("CLIPPY_GATE_REAL_STATUS", "0"))
        self.assertEqual(code, 0, out + err)


if __name__ == "__main__":
    unittest.main()
