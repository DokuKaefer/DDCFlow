import io
import struct
import unittest
import zipfile
from unittest.mock import patch
import privacy as p


class Checks(unittest.TestCase):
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

    def test_index_uses_blob_not_working_copy(self):
        with patch.object(p, "git", return_value=b"user" + b"@example.invalid") as read:
            self.assertIn("email", p.tree(b"100644 abc 0\tREADME.md\0", [], set()))
            read.assert_called_once_with("cat-file", "blob", "abc")


if __name__ == "__main__":
    unittest.main()
