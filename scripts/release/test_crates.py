"""Tests of crates.py `next_preview` (the one place the next preview is worked out) and of `set_version` on a real workspace (T-000028)."""

from __future__ import annotations

import contextlib
import io
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import crates
import tiny_workspace


class NextPreviewTest(unittest.TestCase):
    def test_sc6_next_preview_raises_the_counter_and_refuses_what_is_not_a_preview(self):
        raised = {
            "0.6.0-preview.1": "0.6.0-preview.2",
            "0.6.0-preview.9": "0.6.0-preview.10",
            "1.12.3-preview.0": "1.12.3-preview.1",
        }
        for version, expected in raised.items():
            with self.subTest(version):
                self.assertEqual(crates.next_preview(version), expected)
        refused = ("0.6.0", "0.6.0-rc.1", "0.6.0-preview", "0.6.0-preview.01", "0.6.0-preview.1.2", "v0.6.0-preview.1", "0.6.0-preview.1\n", " 0.6.0-preview.1", "")
        for version in refused:
            with self.subTest(version), self.assertRaises(ValueError):
                crates.next_preview(version)

    def test_sc6_next_preview_command_prints_the_next_preview_and_fails_on_a_stable_version(self):
        with contextlib.redirect_stdout(io.StringIO()) as printed:
            self.assertEqual(crates.main(["next-preview", "0.6.0-preview.1"]), 0)
        self.assertEqual(printed.getvalue(), "0.6.0-preview.2\n")
        with contextlib.redirect_stderr(io.StringIO()) as complaint, self.assertRaises(SystemExit) as stopped:
            crates.main(["next-preview", "0.6.0"])
        self.assertEqual(stopped.exception.code, 1)
        self.assertIn("is not a preview", complaint.getvalue())


@tiny_workspace.needs_cargo
class SetVersionOnRealWorkspaceTest(unittest.TestCase):
    """`set_version` over a real tiny workspace with the real cargo: the lock follows the manifests (QA-2)."""

    NEXT = "0.6.0-preview.2"

    def set_version(self, directory):
        with mock.patch.object(crates, "ROOT", str(directory)), mock.patch.object(crates, "MANIFEST", str(directory / "Cargo.toml")), contextlib.redirect_stdout(io.StringIO()):
            crates.set_version(self.NEXT)

    def test_qa2_the_lock_has_every_member_at_the_new_version_and_nothing_else_moved(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            tiny_workspace.write(directory)
            before = (directory / "Cargo.lock").read_text()
            self.set_version(directory)
            lock = (directory / "Cargo.lock").read_text()
            for name in ("a", "b"):
                self.assertIn(f'version = "{self.NEXT}"', tiny_workspace.lock_entry(lock, name), name)
            self.assertEqual(tiny_workspace.lock_entry(lock, "ext"), tiny_workspace.lock_entry(before, "ext"))
            locked = tiny_workspace.locked_metadata(directory)
            self.assertEqual(locked.returncode, 0, locked.stderr)

    def test_qa2_a_failed_lock_refresh_stops_the_bump_with_the_cargo_line(self):
        with tempfile.TemporaryDirectory() as root:
            directory = Path(root)
            tiny_workspace.write(directory)
            member = directory / "crates" / "b" / "Cargo.toml"
            member.write_text(member.read_text() + '\n[dependencies]\nmissing = { path = "../../nowhere" }\n')
            with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()) as failed:
                self.set_version(directory)
            self.assertIn("cargo update --workspace", failed.getvalue())
