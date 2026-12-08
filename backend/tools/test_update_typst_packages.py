import pathlib
import tempfile
import unittest

import update_typst_packages as u


class Fake:
    def __init__(self, packages):
        self.packages = packages  # {name: {version: {file: text}}}

    def versions(self, name):
        return list(self.packages[name])

    def fetch(self, name, version, target):
        for file, text in self.packages[name][version].items():
            (target / file).parent.mkdir(parents=True, exist_ok=True)
            (target / file).write_text(text, encoding="utf-8")


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


class UpdateTypstPackages(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = pathlib.Path(self.tmp.name)
        self.vendor = base / "vendor/preview"
        self.readme = base / "vendor/README.md"
        self.template = base / "template/layout.typ"
        write(self.readme, "intro\nPackages: a 1.0.0, b 1.0.0 (all used for the EPC QR code).\nrest\n")
        write(self.template, '#import "@preview/a:1.0.0": f\n')
        write(self.vendor / "a/1.0.0/lib.typ", '#import "@preview/b:1.0.0"\n')
        write(self.vendor / "b/1.0.0/lib.typ", "")
        self.upstream = Fake({
            "a": {"1.0.0": {}, "1.1.0": {"lib.typ": '#import "@preview/b:1.1.0"\n'}, "1.1.0-rc": {}},
            "b": {"1.0.0": {}, "1.1.0": {"lib.typ": ""}, "2.0.0": {"lib.typ": ""}},
        })

    def tearDown(self):
        self.tmp.cleanup()

    def run_tool(self, update):
        return u.run(self.upstream, [self.template], self.vendor, self.readme, update)

    def test_newest_ignores_non_release_directories(self):
        self.assertEqual(u.newest(["1.0.0", "1.10.0", "1.9.0", "1.1.0-rc", "x"]), "1.10.0")

    def test_check_reports_outdated_roots_and_changes_nothing(self):
        report, outdated = self.run_tool(update=False)
        self.assertEqual(outdated, 1)
        self.assertIn("a: 1.0.0 -> 1.1.0", report)
        self.assertIn('@preview/a:1.0.0', self.template.read_text())
        self.assertTrue((self.vendor / "a/1.0.0").is_dir())

    def test_update_vendors_new_versions_with_dependencies_and_prunes_old_ones(self):
        self.run_tool(update=True)
        self.assertIn('@preview/a:1.1.0', self.template.read_text())
        self.assertTrue((self.vendor / "a/1.1.0/lib.typ").is_file())
        self.assertTrue((self.vendor / "b/1.1.0").is_dir())
        self.assertFalse((self.vendor / "a/1.0.0").exists())
        self.assertFalse((self.vendor / "b/1.0.0").exists())
        self.assertIn("Packages: a 1.1.0, b 1.1.0 (all used", self.readme.read_text())

    def test_dependency_pinned_by_its_parent_is_reported_but_not_counted(self):
        self.upstream.packages["a"].pop("1.1.0")
        report, outdated = self.run_tool(update=False)
        self.assertEqual(outdated, 0)
        self.assertTrue(any(l.startswith("b: 1.0.0 (dependency, newest is 2.0.0") for l in report))

    def test_current_state_is_stable(self):
        self.upstream.packages["a"].pop("1.1.0")
        self.upstream.packages["b"].pop("2.0.0")
        self.upstream.packages["b"].pop("1.1.0")
        _, outdated = self.run_tool(update=True)
        self.assertEqual(outdated, 0)
        self.assertEqual(self.template.read_text(), '#import "@preview/a:1.0.0": f\n')
        self.assertTrue((self.vendor / "b/1.0.0").is_dir())


if __name__ == "__main__":
    unittest.main()
