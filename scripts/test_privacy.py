import io
import struct
import unittest
import zipfile
from unittest.mock import patch
import privacy as p


class Checks(unittest.TestCase):
    def test_separate_companion_files_are_checked(self):
        import package
        folder = package.UUID + ".sdPlugin/"
        manifest = folder + "manifest.json"
        image = folder + "images/action.svg"
        for k, data in package.deck(b"").items():
            if k.endswith(".exe"):
                continue
            self.assertFalse(p.package(k, data, []))
        hires = folder + "images/plugin" + "@2x.png"
        self.assertIn("unknown", p.package(hires, package.plugin_png(56) + b"x", []))
        self.assertIn("email", p.package(hires.replace("plugin", "modified"), package.plugin_png(56), []))
        self.assertIn("identity", p.package(manifest, b"{}", []))
        self.assertIn("unknown", p.package(image, package.symbol(20) + b" ", []))
        self.assertIn("email", p.package(manifest, package.deck(b"")[manifest] + b"example" + b"@example.invalid", []))

    def test_examples_are_masked(self):
        cases = {
            "email": "fiction" + "@" + "sample.invalid",
            "personal": "realname" + '= "Example Person"',
            "local": "FictitiousHost42",
            "path": "Z:" + "\\fiction\\work\\document",
            "device": "serial" + " = DEMO98433",
            "config": ('{"pro' + 'files":["Synthetic"]}'),
            "position": '{"x":' + '-12,"y":44}',
            "log": ("[IN" + "FO] synthetic-log"),
            "secret": "gh" + "p_" + "Z" * 36,
            "debug": "fiction" + ".pdb",
        }
        for kind, value in cases.items():
            hits = p.inspect_text(value, ["FictitiousHost42"])
            self.assertTrue(kind in hits, kind)
            self.assertTrue(value not in p.report(hits) and "[maskiert]" in p.report(hits))

    def test_other_patterns(self):
        samples = [
            ("path", "\\" * 2 + "unit-lab" + "\\share"),
            ("secret", "-----BEGIN " + "PRIVATE KEY-----"),
            ("device", "00" + "ff" * 6 + "00"),
            ("secret", "pass" + "word=fictional"),
            ("personal", "host" + 'name="Fiction"'),
            ("config", '{"set' + 'tings":{"a":1}}'),
        ]
        for kind, value in samples:
            self.assertTrue(kind in p.inspect_text(value), kind)

    def test_exact_system_device_only(self):
        prefix = "\\" * 2 + ".\\"
        self.assertFalse(p.inspect_text(prefix + "NUL"))
        for tail in ["NULfake", "NUL\\folder", "server", "pipe\\another"]:
            self.assertIn("path", p.inspect_text(prefix + tail))
        self.assertIn("device", p.inspect_bytes(bytes([0]+[255]*6+[0]), [], True))

    def test_utf16_at_both_alignments(self):
        marker = ("fiction" + "@sample.invalid").encode("utf-16le")
        for a in [b"", b"!"]:
            self.assertIn("email", p.inspect_bytes(a+marker, [], True))

    def test_binary_debug_directory_and_sections(self):
        payload = bytearray(512)
        payload[:2] = b"MZ"
        struct.pack_into("<I", payload, 60, 80)
        payload[80:86] = b"PE\0\0\x64\x86"
        struct.pack_into("<H", payload, 86, 1)
        struct.pack_into("<H", payload, 100, 240)
        payload[344:349] = b".text"
        self.assertFalse(p.check_exe(bytes(payload), []))
        payload[344:350] = b".debug"
        self.assertIn("debug", p.check_exe(bytes(payload), []))
        payload[344:350] = b".text\0"
        payload[264] = 4
        self.assertIn("debug", p.check_exe(bytes(payload), []))

    def test_zip_content_and_excluded_files(self):
        data = io.BytesIO()
        with zipfile.ZipFile(data, "w") as archive:
            archive.writestr("readme.txt", "fiction" + "@example.invalid")
            archive.writestr("settings.json", "{}")
        self.assertTrue({"excluded", "email"} <= p.package("result.zip", data.getvalue(), []))

    def test_only_reviewed_screenshots_at_their_exact_paths_are_accepted(self):
        from pathlib import Path
        path = "docs/screens/home-de-light.png"
        data = (Path(__file__).resolve().parents[1] / path).read_bytes()
        seen = set()

        def scan(filename, mode="100644"):
            return p.tree(f"{mode} abc 0\t{filename}\0".encode(), [], seen)

        with patch.object(p, "git", return_value=data):
            self.assertFalse(scan(path))
            self.assertIn("binary", scan(path, "100755"))
            self.assertIn("binary", scan("docs/screens/home-en-dark.png"))
            self.assertIn("binary", scan("other.png"))
        with patch.object(p, "git", return_value=data + b"x"):
            self.assertIn("binary", p.tree(f"100644 def 0\t{path}\0".encode(), [], seen))
        with patch.object(p, "git", return_value=b"not an image"):
            self.assertIn("binary", p.tree(f"100644 alt 0\t{path}\0".encode(), [], seen))
        self.assertIn("unknown", p.package(path, data, []))

    def test_issue_chooser_accepts_only_the_fixed_public_setting(self):
        path = ".github/ISSUE_TEMPLATE/config.yml"
        setting = b"blank_issues_enabled: false\n"

        def scan(filename=path, data=setting, mode="100644"):
            with patch.object(p, "git", return_value=data):
                return p.tree(f"{mode} abc 0\t{filename}\0".encode(), [], set())

        self.assertFalse(scan())
        self.assertIn("excluded", scan(data=b"blank_issues_enabled: true\n"))
        self.assertIn("excluded", scan(data=setting + b"# added\n"))
        self.assertIn("excluded", scan(mode="100755"))
        self.assertIn("excluded", scan(mode="120000"))
        for name in ["config.yml", ".github/config.yml", path.lower(), path + ".bak"]:
            self.assertIn("excluded", scan(filename=name))
        self.assertIn("excluded", p.package(path, setting, []))
        self.assertIn("email", scan(filename=".github/ISSUE_TEMPLATE/bug.yml",
                                    data=b"fiction" + b"@example.invalid"))

    def test_index_uses_blob_not_working_copy(self):
        with patch.object(p, "git", return_value=b"user" + b"@example.invalid") as read:
            self.assertIn("email", p.tree(b"100644 abc 0\tREADME.md\0", [], set()))
            read.assert_called_once_with("cat-file", "blob", "abc")


if __name__ == "__main__":
    unittest.main()
