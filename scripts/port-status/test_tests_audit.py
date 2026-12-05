"""Tests of the text the two generators write about missing tests (F-67): no CI job runs them; run by hand."""

import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.append(str(HERE))

import port_status
import tests_audit

MISSING_NOTE = (
    "On 2026-12-03 the 138 missing tests were tests of code this repository does not carry: controls and fonts left "
    "out because of their licence, the code that depends on them, and one test crate outside the set of crates it "
    "keeps. They do not count work that is still to be ported."
)
STALE_NOTE = (
    "These reports were written for another upstream commit and before files were removed from this repository. "
    "The current numbers are in TESTS.md."
)


def audit_document(missing):
    """The TESTS.md text for one applicable project with `missing` tests missing."""
    project = next(name for name, entry in tests_audit.PROJECTS.items() if entry.get("status") != tests_audit.NA)
    inventory = {"upstreamCommit": "c" * 40, "projects": {project: {"csFiles": 1, "files": {"A.cs": ["T"]}}}}
    result = {"tests": 1, "found": 1 - missing, "inFile": 1 - missing, "elsewhere": 0, "aliased": 0, "waived": 0,
              "missing": missing, "missingTests": {"A.cs": ["T"]} if missing else {}}
    return tests_audit.render(inventory, {project: result})[0]


class MissingTestsTextTest(unittest.TestCase):
    def test_the_missing_section_states_the_cause(self):
        text = audit_document(missing=1)
        section = text.split("## Missing tests by project", 1)[1]
        self.assertIn(MISSING_NOTE, section.split("### ", 1)[0])
        self.assertNotIn(MISSING_NOTE, audit_document(missing=0), "guard: nothing is missing, so no cause to state")

    def test_the_calibration_gives_its_numbers_as_of_its_date(self):
        calibration = tests_audit.CALIBRATION
        self.assertIn("2026-10-16", calibration)
        self.assertNotIn("has at most eight", calibration)
        self.assertNotIn("the 21\nmissing benchmarks are", calibration)


class StaleReportsTextTest(unittest.TestCase):
    def remaining(self, report_commit):
        data = tempfile.TemporaryDirectory()
        self.addCleanup(data.cleanup)
        short, _ = port_status.TEST_PROJECTS[0]
        (Path(data.name) / f"test-gaps-{short}.txt").write_text(
            f"Tests: 5 in 1 files\nPresent: 4\nWaived: 0\nMissing: 1 in 1 files\nat {report_commit}\n", encoding="utf-8")
        return short, port_status.render_remaining({"upstreamCommit": "b" * 40}, [], {}, data.name, data.name)

    def test_stale_reports_are_announced_above_the_table(self):
        short, text = self.remaining("a" * 40)
        section = text.split("## Upstream test projects", 1)[1]
        self.assertIn(STALE_NOTE, section)
        self.assertLess(section.index(STALE_NOTE), section.index("| Upstream test project |"))
        self.assertIn(f"`{short}`", section.split("| Upstream test project |", 1)[0])
        self.assertNotIn("Reports written for another upstream commit:", section)
        _, current = self.remaining("b" * 40)
        self.assertNotIn(STALE_NOTE, current, "guard: reports of the current commit need no note")


if __name__ == "__main__":
    unittest.main()
