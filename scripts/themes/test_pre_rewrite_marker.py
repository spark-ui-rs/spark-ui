"""Tests of the marker `pre-rewrite revision` (ai-spec r25 section 2, TC-ID23).

An id of the old repository is not in the published history. Each script that checks it out, reads
it or fetches it stops with exit 2 and a message instead; each result that only names it carries
the marker. Any git, network or process call during a case fails it.
"""

import contextlib
import io
import os
import re
import runpy
import socket
import subprocess
import sys
import tempfile
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
MARKER = "pre-rewrite revision"
MESSAGE = "recorded before the history rewrite; not reproducible from this repository"
COMMIT = re.compile(r"(?<![0-9A-Fa-f])[0-9a-f]{40}(?![0-9A-Fa-f])")

READERS = {
    "typed-binding-size build": ("scripts/perf/typed-binding-size/build.py", "out"),
    "typed-binding-size catalog pair": ("scripts/perf/typed-binding-size/registration-review/catalog_pair.py", "out"),
    "semantic-spike prepare": ("scripts/themes/semantic-spike/prepare.py", None),
}
HOLDERS = (
    "scripts/perf/typed-binding-size",
    "scripts/themes/compact-spike",
    "scripts/themes/full-opcode-spike",
    "scripts/themes/semantic-spike",
    "native/SparkUI.Native/UPSTREAM_REVISION",
)
TEXT = {".py", ".json", ".md", ".rs", ".txt", ""}


def forbidden(name: str):
    def call(*args, **kwargs):
        raise AssertionError(f"{name} called with {args!r}")
    return call


class PreRewriteMarkerTest(unittest.TestCase):
    def run_script(self, relative: str, output: str | None) -> tuple[int | str | None, str]:
        path = ROOT / relative
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        argv = [str(path)] + ([str(Path(folder.name) / output)] if output else [])
        errors = io.StringIO()
        with contextlib.ExitStack() as stack:
            for target in ("run", "check_output", "check_call", "call", "Popen"):
                stack.enter_context(mock.patch.object(subprocess, target, forbidden("subprocess." + target)))
            stack.enter_context(mock.patch.object(socket, "create_connection", forbidden("socket")))
            stack.enter_context(mock.patch.object(urllib.request, "urlopen", forbidden("urlopen")))
            stack.enter_context(mock.patch.object(sys, "argv", argv))
            stack.enter_context(mock.patch.object(sys, "path", [str(path.parent), *sys.path]))
            stack.enter_context(contextlib.redirect_stderr(errors))
            with self.assertRaises(SystemExit) as stopped:
                runpy.run_path(str(path), run_name="__main__")
        if output:
            self.assertFalse((Path(folder.name) / output).exists(), "nothing is created before the refusal")
        return stopped.exception.code, errors.getvalue()

    def test_a_reader_that_dereferences_the_id_stops_with_exit_2(self) -> None:
        for name, (relative, output) in READERS.items():
            with self.subTest(name):
                code, shown = self.run_script(relative, output)
                self.assertEqual(code, 2)
                self.assertIn(MESSAGE, shown)

    def test_sync_native_refuses_the_marker_before_it_touches_anything(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            upstream = Path(folder) / "upstream"
            (upstream / "native/Avalonia.Native/src/OSX").mkdir(parents=True)
            stub = Path(folder) / "bin"
            stub.mkdir()
            for name in ("git", "curl", "rm"):
                (stub / name).write_text(f"#!/bin/sh\necho {name} >> '{folder}/calls'\nexit 1\n")
                (stub / name).chmod(0o755)
            result = subprocess.run(
                ["bash", str(ROOT / "scripts/sync-native.sh"), str(upstream)],
                capture_output=True, text=True, env={**os.environ, "PATH": f"{stub}{os.pathsep}{os.environ['PATH']}"},
            )
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn(MESSAGE, result.stderr)
            self.assertFalse((Path(folder) / "calls").exists())

    def test_no_stored_id_is_left_in_the_results_inputs_and_scripts(self) -> None:
        left = []
        for holder in HOLDERS:
            base = ROOT / holder
            for path in ([base] if base.is_file() else sorted(base.rglob("*"))):
                if path.is_file() and path.suffix in TEXT and "__pycache__" not in path.parts:
                    left += [str(path.relative_to(ROOT)) for _ in COMMIT.finditer(path.read_text(encoding="utf-8", errors="replace"))]
        self.assertEqual(left, [])
        self.assertEqual((ROOT / HOLDERS[-1]).read_text(encoding="utf-8").strip(), MARKER)


if __name__ == "__main__":
    unittest.main()
