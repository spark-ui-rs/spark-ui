"""Tests of changelog.py: the section of CHANGELOG.md that becomes the body of a release (T-000028 GWT-5, SC9)."""

from __future__ import annotations

import unittest
from pathlib import Path

import changelog

VERSION = "0.6.0-preview.1"
CHANGELOG = """# Changelog

## [Unreleased]

### Added

- not released yet

## [0.6.0-preview.1] - 2026-12-08

### Added

- the workspace of spark-ui

### Migration

Nothing to migrate.

## [0.5.0]

- an older release
"""


def with_body(body: str) -> str:
    return f"## [{VERSION}]\n\n{body}\n\n## [0.5.0]\n\n- older\n"


class SectionTest(unittest.TestCase):
    def test_gwt5_missing_or_empty_section_fails_naming_x(self):
        self.assertEqual(
            changelog.section(CHANGELOG, VERSION),
            "### Added\n\n- the workspace of spark-ui\n\n### Migration\n\nNothing to migrate.",
        )
        empty = {
            "no section": "## [Unreleased]\n\n- x\n",
            "heading only at the end": f"## [Unreleased]\n\n- x\n\n## [{VERSION}]\n",
            "blank lines only": f"## [{VERSION}]\n\n   \n\n## [0.5.0]\n\n- older\n",
            "only another preview": "## [0.6.0-preview.10]\n\n- ten\n",
        }
        for name, text in empty.items():
            with self.subTest(name), self.assertRaises(changelog.ChangelogError) as caught:
                changelog.section(text, VERSION)
            self.assertIn(VERSION, str(caught.exception))

    def test_sc9_exact_heading_and_body_over_limit_fails(self):
        self.assertEqual(changelog.section(with_body("- one"), VERSION), "- one")
        self.assertEqual(changelog.section(f"## [{VERSION}] - 2026-12-08\n- dated\n", VERSION), "- dated")
        self.assertEqual(changelog.section(f"## [{VERSION}]\r\n- crlf\r\n## [0.5.0]\r\n- old\r\n", VERSION), "- crlf")
        not_this_version = (
            f"### [{VERSION}]\n- deeper heading\n",
            f"## [{VERSION}] extra words\n- trailing words\n",
            f" ## [{VERSION}]\n- indented\n",
            f"## [{VERSION.replace('.', 'x')}]\n- dots are not wildcards\n",
            f"## {VERSION}\n- no brackets\n",
        )
        for text in not_this_version:
            with self.subTest(text), self.assertRaises(changelog.ChangelogError):
                changelog.section(text, VERSION)
        exactly_at_limit = "x" * changelog.MAX_BODY
        self.assertEqual(changelog.section(with_body(exactly_at_limit), VERSION), exactly_at_limit)
        with self.assertRaises(changelog.ChangelogError) as caught:
            changelog.section(with_body("x" * (changelog.MAX_BODY + 1)), VERSION)
        self.assertIn(str(changelog.MAX_BODY), str(caught.exception))

    def test_gwt5_the_changelog_of_the_repository_has_the_section_of_the_first_preview(self):
        text = (Path(__file__).resolve().parents[2] / "CHANGELOG.md").read_text(encoding="utf-8")
        self.assertIn("### Added", changelog.section(text, VERSION))
