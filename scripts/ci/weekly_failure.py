#!/usr/bin/env python3
"""Open or update the weekly-failure issue for a failed scheduled run (ADR-0005 § 12).

    weekly_failure.py --run-id ID --repo OWNER/NAME [--root DIR]

Reads the run with `gh run view`, then makes exactly the writes ADR-0005 § 12 allows: the label, one issue
when none is open, one comment on the open one. Standard library and the runner's `gh`; no shell.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import maintainers

LABEL = "weekly-ci-failure"
REPORTER = "report-failure"
OK_CONCLUSIONS = ("success", "skipped")
RUN_ID_RE = re.compile(r"^[0-9]+$")
REPO_RE = re.compile(r"^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$")
ROOT = Path(__file__).resolve().parents[2]


def run_gh(args: list[str]) -> str:
    result = subprocess.run(["gh", *args], capture_output=True, text=True, check=False)
    if result.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args[:2])} failed (exit {result.returncode}): {result.stderr.strip()[:200]}")
    return result.stdout


def job_line(job: dict) -> str:
    step = next((step["name"] for step in job.get("steps", []) if step.get("conclusion") == "failure"), None)
    return f"{job['name']} — {step or job.get('conclusion')}"


def issue_text(run: dict) -> tuple[str, str] | None:
    lines = [job_line(job) for job in run.get("jobs", [])
             if job.get("name") != REPORTER and job.get("conclusion") not in OK_CONCLUSIONS
             and job.get("conclusion") is not None]
    if not lines:
        return None
    title = f"Weekly CI failed: {run['workflowName']} {run['createdAt'][:10]}"
    return title, "\n".join([run["url"], *lines])


def summarise(text: str) -> None:
    path = os.environ.get("GITHUB_STEP_SUMMARY")
    if path:
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(text + "\n")


def assignee(root: Path) -> list[str]:
    try:
        return ["--assignee", maintainers.load(Path(root) / maintainers.RECORD_PATH).owner]
    except (maintainers.MaintainersError, OSError) as error:
        summarise(f"No assignee on the weekly-failure issue: maintainers.toml unreadable ({error})")
        return []


def report(run_id: str, repo: str, root, gh=run_gh) -> int:
    run = json.loads(gh(["run", "view", run_id, "--repo", repo, "--json", "jobs,url,workflowName,createdAt"]))
    text = issue_text(run)
    if text is None:
        summarise("No failed job in this run; no issue written")
        return 0
    title, body = text
    gh(["label", "create", LABEL, "--force", "--repo", repo])
    listing = json.loads(gh(["issue", "list", "--repo", repo, "--label", LABEL, "--state", "open", "--json", "number"]))
    if listing:
        gh(["issue", "comment", str(listing[0]["number"]), "--repo", repo, "--body", body])
    else:
        gh(["issue", "create", "--repo", repo, "--label", LABEL, "--title", title, "--body", body, *assignee(root)])
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--run-id", required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args(argv)
    if not RUN_ID_RE.match(args.run_id) or not REPO_RE.match(args.repo):
        parser.error("--run-id is digits and --repo is OWNER/NAME")
    try:
        return report(args.run_id, args.repo, args.root)
    except (RuntimeError, ValueError, KeyError) as error:
        print(f"weekly_failure: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
