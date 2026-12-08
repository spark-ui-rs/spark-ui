"""Tests of crates.py `next_preview`, the one place the next preview of the workspace version is worked out (T-000028)."""

from __future__ import annotations

import unittest

import crates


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
        refused = ("0.6.0", "0.6.0-rc.1", "0.6.0-preview", "0.6.0-preview.01", "0.6.0-preview.1.2", "v0.6.0-preview.1", "")
        for version in refused:
            with self.subTest(version), self.assertRaises(ValueError):
                crates.next_preview(version)
