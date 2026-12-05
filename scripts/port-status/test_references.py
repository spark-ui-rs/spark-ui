"""Tests of references.py: each reference names the repository it tracks (ai-spec r25 section 1, TC-ID22b)."""

import contextlib
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.append(str(HERE))

import references


def config(*entries: str) -> str:
    return "".join(f'[[reference]]\nname = "{name}"\ntitle = "the {name}"\n{body}\n' for name, body in
                   (entry.split("|", 1) for entry in entries))


class ReferencesTest(unittest.TestCase):
    def read(self, text: str) -> list[dict]:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        path = os.path.join(folder.name, "references.toml")
        Path(path).write_text(text, encoding="utf-8")
        with mock.patch.object(references, "CONFIG", path):
            return references.all_references(folder.name)

    def refuse(self, text: str) -> str:
        errors = io.StringIO()
        with contextlib.redirect_stderr(errors), self.assertRaises(SystemExit) as caught:
            self.read(text)
        self.assertEqual(caught.exception.code, 2)
        return errors.getvalue()

    def test_repository_is_required_and_in_owner_name_form(self) -> None:
        missing = self.refuse(config('alpha|default = true\ncheckout = "../Alpha"'))
        self.assertIn("the alpha", missing)
        for value in ("", "lib", "a/b/c", "a b/lib", "https://example.com/a/b", "a/", "/b", "spark-ui-rs/x"):
            with self.subTest(value):
                shown = self.refuse(config(f'alpha|default = true\nrepository = "{value}"'))
                self.assertIn("the alpha", shown)
                if value:
                    self.assertNotIn(value, shown)

    def test_a_valid_pair_is_returned_unchanged_with_data_and_checkout(self) -> None:
        (ref,) = self.read(config('alpha|default = true\nrepository = "vendor/Lib"\ncheckout = "../Lib"\n'
                                  'data = "docs/data/alpha"'))
        self.assertEqual(ref["repository"], "vendor/Lib")
        self.assertTrue(ref["data"].endswith(os.path.join("docs", "data", "alpha")))
        self.assertTrue(ref["checkout"].endswith("Lib"))

    def test_the_repository_is_never_defaulted_from_the_checkout_or_title(self) -> None:
        shown = self.refuse(config('alpha|default = true\ncheckout = "../vendor/Lib"'))
        self.assertIn("the alpha", shown)


if __name__ == "__main__":
    unittest.main()
