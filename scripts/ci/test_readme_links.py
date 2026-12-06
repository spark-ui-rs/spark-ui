"""Tests of readme_links.py: every relative link of the README resolves and every `cargo -p` names a workspace package
(T-000014 F-69)."""

from __future__ import annotations

import unittest
from pathlib import Path

import readme_links

ROOT = Path(__file__).resolve().parents[2]
FILES = {"docs/guide.md", "docs/images/a.png", "samples/hello/Cargo.toml", "src/core/Cargo.toml"}
PACKAGES = {"hello", "core"}


def problems(readme: str) -> list[str]:
    return readme_links.problems(readme, FILES, PACKAGES)


class LinkTest(unittest.TestCase):
    def test_links_that_resolve_are_clean(self):
        for target in ("docs/guide.md", "docs/", "docs", "docs/guide.md#top", "docs/guide.md?plain=1", "#anchor",
                       "https://example.invalid/x.md", "mailto:a@example.invalid"):
            with self.subTest(target):
                self.assertEqual(problems(f"See [it]({target})."), [])

    def test_a_link_that_does_not_resolve_is_named_with_its_line(self):
        found = problems("first\nSee [it](docs/missing.md#top) and ![i](docs/images/a.png) and [d](src/nope/).")
        self.assertEqual(len(found), 2)
        self.assertIn("README.md:2", found[0])
        self.assertIn("docs/missing.md", found[0])
        self.assertIn("src/nope", found[1])

    def test_a_link_inside_a_code_fence_is_not_a_link(self):
        self.assertEqual(problems("```rust\nlet a = b[0](docs/missing.md);\n```\n"), [])


class CargoPackageTest(unittest.TestCase):
    def test_a_package_of_the_workspace_is_clean(self):
        for command in ("cargo run -p hello", "cargo run --package core --features x", "cargo test --package=hello",
                        "cargo build -p hello -p core", "`cargo run -p hello --example a`"):
            with self.subTest(command):
                self.assertEqual(problems(command), [])

    def test_a_name_that_is_no_package_is_named_with_its_line(self):
        for command, name in (("cargo run -p nope", "nope"), ("cargo build -p hello -p other", "other"),
                              ("cargo run --package=ghost", "ghost"), ("cargo run -p hello_world", "hello_world")):
            with self.subTest(command):
                found = problems(f"text\n```sh\n{command}\n```")
                self.assertEqual(len(found), 1)
                self.assertIn("README.md:3", found[0])
                self.assertIn(name, found[0])

    def test_a_flag_outside_a_cargo_command_is_not_checked(self):
        self.assertEqual(problems("Pass -p to the tool, or `ls -p nope`."), [])


class WorkspaceTest(unittest.TestCase):
    MANIFESTS = {
        "Cargo.toml": '[workspace]\nmembers = ["src/core", "tools/*"]\nexclude = ["tools/skipped"]\n',
        "src/core/Cargo.toml": '[package]\nname = "core"\n',
        "tools/a/Cargo.toml": '[package]\nname = "tool-a"\n',
        "tools/skipped/Cargo.toml": '[package]\nname = "skipped"\n',
        "other/Cargo.toml": '[package]\nname = "outside"\n',
        "src/virtual/Cargo.toml": "[workspace]\n",
    }

    def test_the_packages_are_the_members_less_the_excluded(self):
        self.assertEqual(readme_links.workspace_packages(self.MANIFESTS), {"core", "tool-a"})


class PublicTreeTest(unittest.TestCase):
    def test_the_entries_drop_a_file_a_directory_and_nothing_else(self):
        files = {"a.md", "scripts/trim/x.py", "scripts/trimmed/y.py", "docs/upstream/z.md", "private-only.txt"}
        kept = readme_links.public_files(files, ("private-only.txt", "scripts/trim/", "docs/upstream"))
        self.assertEqual(kept, {"a.md", "scripts/trimmed/y.py"})

    def test_a_link_to_a_file_only_the_private_tree_has_is_a_problem_there(self):
        readme = "[g](docs/guide.md)"
        self.assertEqual(readme_links.problems(readme, FILES, PACKAGES), [])
        public = readme_links.public_files(FILES, ("docs/guide.md",))
        self.assertEqual(len(readme_links.problems(readme, public, PACKAGES)), 1)


@unittest.skipUnless(
    (ROOT / "scripts/trim/private_only.py").is_file(),
    "the public tree has no scripts/trim/private_only.py, the list of what it leaves out",
)
class RealTreeTest(unittest.TestCase):
    def test_the_readme_holds_on_the_tree_and_on_the_public_tree(self):
        tracked = readme_links.tracked_files(ROOT)
        public = readme_links.public_files(tracked, readme_links.private_entries(ROOT))
        self.assertLess(len(public), len(tracked))
        for name, files in (("tree", tracked), ("public tree", public)):
            with self.subTest(name):
                self.assertEqual(readme_links.check(ROOT, files), [])


if __name__ == "__main__":
    unittest.main()
