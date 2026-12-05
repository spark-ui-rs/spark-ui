"""Tests for the inventory checks that protect port completeness."""

import unittest
import json
import os
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from check_port import PORT_ROOT, audit, audit_records, enum_members, integer_expression, source_digest, verify_enum

CI = Path(__file__).resolve().parents[1] / "ci"
if str(CI) not in sys.path:
    sys.path.append(str(CI))
import gitiso

IMPORT_BASE = "68f23793"


class EnumInventoryTests(unittest.TestCase):
    def test_additional_metadata_target_cannot_bypass_pure_enum_audit(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "source"
            port = root / "port"
            (source / "src").mkdir(parents=True)
            (port / "src").mkdir(parents=True)
            (port / "docs/porting/dock").mkdir(parents=True)
            original = "public enum Example { First, Second }"
            (source / "src/Example.cs").write_text(original)
            (port / "src/example.rs").write_text("pub enum Example { First = 0 }")
            (port / "src/metadata.rs").write_text("// descriptor correspondence\n")
            baseline = {"source_revision":"fixture","files":[{"path":"src/Example.cs","sha256":source_digest(original.encode())}]}
            records = {"source_revision":"fixture","files":[{"source":"src/Example.cs","targets":["src/example.rs","src/metadata.rs"],"status":"ported","members":["First","Second"]}]}
            (port / "docs/porting/dock/upstream-files.json").write_text(json.dumps(baseline))
            (port / "docs/porting/dock/ports.json").write_text(json.dumps(records))
            with patch("check_port.source_paths", return_value={"src/Example.cs"}):
                errors, _ = audit(port, source)
            self.assertTrue(any("Rust numeric members differ" in error for error in errors))
            (port / "src/example.rs").write_text("pub enum Example { First = 0, Second = 1 }")
            with patch("check_port.source_paths", return_value={"src/Example.cs"}):
                errors, _ = audit(port, source)
            self.assertEqual(errors, [])

    def test_open_enum_values_are_checked_on_transparent_signed_storage(self):
        source = "public enum Example { First, Second }"
        target = "#[repr(transparent)] pub struct Example(i32); impl Example { pub const First: Self = Self(0); pub const Second: Self = Self(1); pub fn from_raw(v: i32)->Self { Self(v) } }"
        self.assertEqual(verify_enum(source, target, ["First", "Second"]), [])
        self.assertTrue(verify_enum(source, target.replace("Self(1);", "Self(2);"), ["First", "Second"]))
        self.assertTrue(verify_enum(source, target.replace("pub struct Example(i32)", "pub struct Example(i64)"), ["First", "Second"]))
        self.assertTrue(verify_enum(source, target.replace("#[repr(transparent)]", ""), ["First", "Second"]))

    def test_open_enum_test_assertions_comments_and_duplicate_constants_are_not_definitions(self):
        source = "public enum Example { First, Second }"
        target = "#[repr(transparent)] pub struct Example(i32); impl Example { pub const First: Self = Self(0); /* missing Second */ } assert_eq!(Example::Second.to_raw(),1);"
        self.assertTrue(verify_enum(source, target, ["First", "Second"]))
        duplicate = target.replace("/* missing Second */", "pub const Second: Self = Self(1); pub const Second: Self = Self(1);")
        self.assertTrue(verify_enum(source, duplicate, ["First", "Second"]))

    def test_sample_rust_units_are_audited_for_mapping_names_and_placeholders(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "docs/porting/dock").mkdir(parents=True)
            fixture = {"source_revision": "fixture", "files": []}
            for name in ["upstream-files.json", "ports.json"]:
                (root / "docs/porting/dock" / name).write_text(json.dumps(fixture))
            sample = root / "samples" / "Dock" / "Demo"
            sample.mkdir(parents=True)
            (sample / "unmapped.rs").write_text("struct AvaloniaControl; fn absent() { unimplemented!(); }")
            with patch("check_port.source_paths", return_value=set()):
                errors, _ = audit(root, root)
            self.assertTrue(any("source mapping" in error and "samples/Dock/Demo/unmapped.rs" in error for error in errors))
            self.assertTrue(any("upstream UI identifier" in error for error in errors))
            self.assertTrue(any("placeholder implementation" in error for error in errors))

    def test_source_digests_ignore_checkout_line_endings_but_detect_content_changes(self):
        self.assertEqual(source_digest(b"first\nsecond\n"), source_digest(b"first\r\nsecond\r\n"))
        self.assertNotEqual(source_digest(b"first\n"), source_digest(b"second\n"))

    def test_single_line_xml_comments_do_not_hide_outer_operations(self):
        source = '''public enum DockOperation {
            None,
            /// <summary>A normal operation.</summary>
            Left,
            /// <summary>An outer operation.</summary>
            OuterLeft
        }'''
        target = "pub enum DockOperation { None = 0, Left = 1 }"
        errors = verify_enum(source, target, ["None", "Left"])
        self.assertEqual(len(errors), 2)
        self.assertIn("Rust numeric members differ", errors[1])

    def test_explicit_and_implicit_values_are_preserved(self):
        source = "public enum Alignment { Unset = -1, Left = 0, Bottom, Right, Top }"
        self.assertEqual(enum_members(source), ("Alignment", {"Unset": -1, "Left": 0, "Bottom": 1, "Right": 2, "Top": 3}, False))
        target = "pub enum Alignment { Unset = -1, Left = 0, Bottom = 1, Right = 2, Top = 3 }"
        self.assertEqual(verify_enum(source, target, ["Unset", "Left", "Bottom", "Right", "Top"]), [])

    def test_flag_masks_combine_named_values_without_evaluating_code(self):
        source = "[System.Flags] public enum Mask { None = 0, Fill = 1 << 0, OuterLeft = 1 << 1, All = Fill | OuterLeft }"
        target = "pub struct Mask: i32 { const NONE = 0; const FILL = 1; const OUTER_LEFT = 2; const ALL = 3; }"
        self.assertEqual(verify_enum(source, target, ["None", "Fill", "OuterLeft", "All"]), [])
        with self.assertRaises(ValueError):
            integer_expression("__import__('os')", {})

    def test_test_assertions_cannot_mask_a_missing_declaration(self):
        source = "public enum Example { First, Second }"
        target = "pub enum Example { First = 0 } // Second = 1\nassert_eq!(Example::Second as i32, 1);"
        self.assertTrue(verify_enum(source, target, ["First", "Second"]))

    def test_extra_or_wrong_numeric_members_are_detected(self):
        source = "public enum Example { First, Second }"
        target = "pub enum Example { First = 0, Second = 2, Third = 3 }"
        self.assertTrue(verify_enum(source, target, ["First", "Second"]))


class RealRecordTests(unittest.TestCase):
    def test_the_real_records_have_every_target_and_map_every_rust_file(self):
        baseline = json.loads((PORT_ROOT / "docs/porting/dock/upstream-files.json").read_text())
        records = json.loads((PORT_ROOT / "docs/porting/dock/ports.json").read_text())
        errors, _ = audit_records(PORT_ROOT, records, {entry["path"] for entry in baseline["files"]})
        self.assertEqual(errors, [])

    def test_no_local_path_of_the_real_record_was_a_port_target_at_the_import_base(self):
        with TemporaryDirectory() as home:
            base = gitiso.read(PORT_ROOT, ["show", IMPORT_BASE + ":docs/porting/dock/ports.json"], Path(home),
                               capture_output=True, text=True, check=True).stdout
        base_targets = {target for record in json.loads(base)["files"] for target in record.get("targets", [])}
        baseline = json.loads((PORT_ROOT / "docs/porting/dock/upstream-files.json").read_text())
        records = json.loads((PORT_ROOT / "docs/porting/dock/ports.json").read_text())
        self.assertEqual(len(records["local"]), 1)
        errors, _ = audit_records(PORT_ROOT, records, {entry["path"] for entry in baseline["files"]}, base_targets=base_targets)
        self.assertEqual(errors, [])

    def test_bug1_the_import_base_read_leaves_a_decoy_unchanged(self):
        with TemporaryDirectory() as temporary:
            decoy = gitiso.make_decoy(Path(temporary).resolve())
            before = gitiso.fingerprint(decoy.work, decoy.linked)
            with patch.dict(os.environ, {"GIT_DIR": str(decoy.git_dir)}):
                result = unittest.TestResult()
                RealRecordTests("test_no_local_path_of_the_real_record_was_a_port_target_at_the_import_base").run(result)
            self.assertEqual(gitiso.fingerprint(decoy.work, decoy.linked), before)
            self.assertTrue(result.wasSuccessful(), result.errors + result.failures)


def port_tree(directory: str, files: dict[str, str]) -> Path:
    root = Path(directory)
    for name, text in files.items():
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_text(text)
    return root


class DispositionTests(unittest.TestCase):
    def test_a_not_ported_source_needs_a_reason_and_no_targets_and_is_not_pending(self):
        source = "class A {}"
        baseline = {"source_revision": "fixture", "files": [{"path": "s/A.cs", "sha256": source_digest(source.encode())}]}
        with TemporaryDirectory() as directory:
            root = port_tree(directory, {"s/A.cs": source})
            (root / "docs/porting/dock").mkdir(parents=True)
            (root / "docs/porting/dock/upstream-files.json").write_text(json.dumps(baseline))

            def run(record, **flags):
                records = {"source_revision": "fixture", "files": [dict({"source": "s/A.cs", "status": "not-ported"}, **record)]}
                (root / "docs/porting/dock/ports.json").write_text(json.dumps(records))
                with patch("check_port.source_paths", return_value={"s/A.cs"}):
                    return audit(root, root, **flags)

            errors, _ = run({"targets": []})
            self.assertTrue(any("not-ported source needs no targets and a reason" in error for error in errors), errors)
            errors, _ = run({"targets": ["src/Dock/F/b.rs"], "reason": "cut"})
            self.assertTrue(any("not-ported source needs no targets and a reason" in error for error in errors), errors)
            errors, counts = run({"targets": [], "reason": "cut whole"}, require_complete=True)
            self.assertEqual(errors, [])
            self.assertEqual((counts["pending"], counts["not-ported"]), (0, 1))

    def test_a_local_rust_file_is_mapped_only_with_a_reason_and_never_as_a_port_target(self):
        strip = "src/Dock/F/strip.rs"
        with TemporaryDirectory() as directory:
            root = port_tree(directory, {strip: "pub struct Strip;", "docs/outside.rs": "pub struct O;"})

            def run(local, files=()):
                return audit_records(root, {"files": list(files), "local": local}, {"s/A.cs"})[0]

            self.assertTrue(any("source mapping" in error for error in run([])))
            self.assertEqual(run([{"path": strip, "reason": "new code"}]), [])
            self.assertTrue(any(strip in error for error in run([{"path": strip, "reason": ""}])))
            ported = {"source": "s/A.cs", "status": "ported", "targets": [strip]}
            self.assertTrue(any("local" in error for error in run([{"path": strip, "reason": "new code"}], [ported])))
            self.assertTrue(any("docs/outside.rs" in error for error in run([{"path": "docs/outside.rs", "reason": "x"}])))
            self.assertTrue(any("src/Dock/F/gone.rs" in error for error in run([{"path": "src/Dock/F/gone.rs", "reason": "x"}])))

    def test_a_local_path_that_was_a_port_target_at_the_base_is_refused(self):
        strip = "src/Dock/F/strip.rs"
        with TemporaryDirectory() as directory:
            root = port_tree(directory, {strip: "pub struct Strip;"})
            records = {"files": [], "local": [{"path": strip, "reason": "new code"}]}
            errors, _ = audit_records(root, records, set(), base_targets={strip})
            self.assertTrue(any("was a port target at the base" in error and strip in error for error in errors), errors)
            errors, _ = audit_records(root, records, set(), base_targets={"src/Dock/F/other.rs"})
            self.assertEqual(errors, [])


if __name__ == "__main__":
    unittest.main()
