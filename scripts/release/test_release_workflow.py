"""Tests of the contract of .github/workflows/release.yml, read as text (T-000028 GWT-1, GWT-15, SC1, SC2, SC3, SC5).

The file is the contract: no YAML parser is on the runners' standard library, so each test reads the part of the text it
is about. The layout the file keeps is the layout of ci.yml: two spaces for a job, six for a step.
"""

from __future__ import annotations

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = (ROOT / ".github" / "workflows" / "release.yml").read_text(encoding="utf-8")
CI = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
RELEASE_PY = (ROOT / "scripts" / "release" / "release.py").read_text(encoding="utf-8")
JOB_NAMES = ["guard", "check", "release", "bump"]
RELEASE_PY_CALL = re.compile(r"python3 scripts/release/release\.py (guard|check|publish|bump)\s*$")


def top_level(text: str) -> str:
    """The text before `jobs:`."""
    return text.split("\njobs:\n", 1)[0]


def jobs(text: str = WORKFLOW) -> dict[str, str]:
    body = text.split("\njobs:\n", 1)[1]
    parts = re.split(r"^  ([a-z][a-z-]*):\s*$", body, flags=re.MULTILINE)
    return dict(zip(parts[1::2], parts[2::2], strict=True))


def steps(job: str) -> list[str]:
    return re.split(r"^      - ", job.split("\n    steps:\n", 1)[1], flags=re.MULTILINE)[1:]


def runs(step: str) -> str:
    """The `run:` body of a step: the rest of the line, or the indented block after `run: |`."""
    match = re.search(r"^        run: (.*)\n((?:          .*\n|\n)*)", step + "\n", flags=re.MULTILINE)
    if match is None:
        return ""
    return match.group(1).removeprefix("|") + "\n" + match.group(2)


def permissions(block: str) -> dict[str, str] | None:
    match = re.search(r"^    permissions:\n((?:      \S.*\n)+)", block, flags=re.MULTILINE)
    return None if match is None else dict(line.strip().split(": ") for line in match.group(1).splitlines())


class ReleaseWorkflowTest(unittest.TestCase):
    def test_gwt1_dispatch_has_no_inputs_and_the_version_comes_from_crates_py(self):
        self.assertEqual(re.search(r"^on:\n((?:  .*\n)+)", WORKFLOW, flags=re.MULTILINE).group(1), "  workflow_dispatch:\n")
        self.assertNotIn("inputs", WORKFLOW)
        self.assertEqual(list(jobs()), JOB_NAMES)
        self.assertIn("version: ${{ steps.check.outputs.version }}", jobs()["check"])
        self.assertIn("RELEASE_VERSION: ${{ needs.check.outputs.version }}", jobs()["release"])
        self.assertIn("RELEASE_VERSION: ${{ needs.check.outputs.version }}", jobs()["bump"])
        self.assertIn('CRATES, "version"', RELEASE_PY)

    def test_gwt15_no_publish_step_registry_token_or_secret(self):
        forbidden = re.compile(r"cargo publish|crates\.py published|CARGO_REGISTRY_TOKEN|secrets\.|crates\.io/api")
        for name, text in (("release.yml", WORKFLOW), ("release.py", RELEASE_PY)):
            with self.subTest(name):
                self.assertIsNone(forbidden.search(text), forbidden.search(text))

    def test_sc1_triggers_grants_needs_and_concurrency(self):
        self.assertIn("\npermissions:\n  contents: read\n", top_level(WORKFLOW))
        self.assertIn("concurrency:\n  group: release\n  cancel-in-progress: false\n", WORKFLOW)
        grants = {name: permissions(block) for name, block in jobs().items()}
        self.assertEqual(grants, {"guard": None, "check": {"contents": "read", "actions": "read"}, "release": {"contents": "write"}, "bump": {"contents": "write"}})
        needs = {name: re.search(r"^    needs: (.*)$", block, flags=re.MULTILINE) for name, block in jobs().items()}
        self.assertEqual({name: match and match.group(1) for name, match in needs.items()},
                         {"guard": None, "check": "guard", "release": "check", "bump": "[check, release]"})
        for forbidden in ("pull-requests", "id-token", "packages", "actions: write", "gh pr", "workflow_run", "pull_request"):
            self.assertNotIn(forbidden, WORKFLOW)

    def test_sc2_actions_pinned_as_ci_no_cache_in_write_jobs(self):
        pinned = re.compile(r"uses: ([\w./-]+@[0-9a-f]{40}) # \S+")
        used = re.findall(r"uses: (\S+)", WORKFLOW)
        self.assertTrue(used)
        known = {match.group(1) for match in pinned.finditer(CI)}
        for action in used:
            self.assertIn(action, known)
        self.assertEqual(len(pinned.findall(WORKFLOW)), len(used))
        for name, block in jobs().items():
            with self.subTest(name):
                self.assertIn("    runs-on: ubuntu-24.04\n", block)
                self.assertRegex(block, r"(?m)^    timeout-minutes: \d+$")
                self.assertNotIn("cache", block)
                for step in steps(block):
                    if "actions/checkout@" in step:
                        self.assertIn("persist-credentials: false", step)
                        self.assertIn("ref: ${{ github.sha }}", step)
                    if "rust-toolchain@" in step:
                        self.assertIn("toolchain: 1.94.0", step)

    def test_sc3_no_expression_inside_run_and_gh_token_scoped(self):
        calling = []
        for name, block in jobs().items():
            for step in steps(block):
                with self.subTest(name, step=step.splitlines()[0]):
                    self.assertNotIn("${{", runs(step))
                    if "GH_TOKEN" in step:
                        self.assertIn("        env:\n          GH_TOKEN: ${{ github.token }}\n", step)
                        self.assertRegex(runs(step), RELEASE_PY_CALL)
                        calling.append((name, RELEASE_PY_CALL.search(runs(step)).group(1)))
        self.assertEqual(calling, [("check", "check"), ("release", "publish"), ("bump", "bump")])
        self.assertNotIn("GITHUB_TOKEN", WORKFLOW)

    def test_sc5_write_jobs_run_guard_first(self):
        for name in ("release", "bump"):
            with self.subTest(name):
                after_checkout = [step for step in steps(jobs()[name]) if "actions/checkout@" not in step]
                self.assertRegex(runs(after_checkout[0]), r"python3 scripts/release/release\.py guard\n")
                self.assertNotIn("GH_TOKEN", after_checkout[0])
        guard = steps(jobs()["guard"])
        self.assertIn("refs/heads/main", runs(guard[0]))
        self.assertIn("REF: ${{ github.ref }}", guard[0])
        self.assertIn("actions/checkout@", guard[1])
        self.assertRegex(runs(guard[2]), r"python3 scripts/release/release\.py guard\n")

    def test_gwt1_the_release_tests_run_in_ci(self):
        self.assertIn("python3 -m unittest discover -s scripts/release -p 'test_*.py'", CI)


if __name__ == "__main__":
    unittest.main()
