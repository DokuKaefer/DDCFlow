"""Run a test-only wizard with unique paths and no live Run or shell locations."""
from pathlib import Path
import os
import subprocess
import sys
import time
import unittest
import uuid
import winreg

import installer
import privacy
from package import VERSION


class Setup(unittest.TestCase):
    maxDiff = 0
    def setUp(self):
        self.temp = installer.staging()
        self.base = Path(self.temp.name).resolve()
        self.assertEqual(self.base.parent, (installer.ROOT / ".tools/tmp").resolve())
        self.run_id = uuid.uuid4().hex
        self.work = self.base / ("DDCFlow-Setup-" + self.run_id)
        self.key = "Software\\DDCFlow-Rust-Test-" + self.run_id
        self.env = dict(os.environ, TEMP=str(self.base), TMP=str(self.base))
        self.start = self.work / "Start.lnk"
        self.desktop = self.work / "Desktop.lnk"
        self.install = self.work / "Programs/DDCFlow"
        self.moved = self.work / "App 2"
        self.entry = "DDCFlow-RustPreview"
        with self.assertRaises(FileNotFoundError):
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, self.key):
                pass

    def tearDown(self):
        for suffix in ("\\Options", "\\Install", ""):
            try:
                winreg.DeleteKeyEx(winreg.HKEY_CURRENT_USER, self.key + suffix,
                                   winreg.KEY_WOW64_64KEY)
            except FileNotFoundError:
                pass
        self.temp.cleanup()

    def get(self, section, key):
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, self.key + "\\" + section, 0,
                                winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as reg:
                return winreg.QueryValueEx(reg, key)[0]
        except FileNotFoundError:
            return None

    def wizard(self, version=VERSION, options=False, lang=1031):
        folder = self.base / uuid.uuid4().hex
        data = installer.compile_setup(folder, test=self.run_id, version=version,
                                       options=options, lang=lang)
        _, blocks = installer.unpack(data)
        self.assertIn(self.key.encode("utf-16le"), blocks[0])
        for forbidden in ("CurrentVersion\\Run", "CurrentVersion\\Uninstall"):
            self.assertNotIn(forbidden.encode("utf-16le"), blocks[0])
        self.assertFalse(installer.inspect_parts(data, privacy.local_names()))
        return folder / "candidate.exe"

    def execute(self, exe, folder=None, success=True):
        self.assertTrue(exe.resolve().is_relative_to(self.base))
        cmd = f'"{exe}" /S'
        if folder:
            self.assertTrue(folder.resolve().is_relative_to(self.base))
            cmd += f" /D={folder}"
        result = subprocess.run(cmd, env=self.env, cwd=self.base, timeout=40, capture_output=True)
        self.assertEqual(result.returncode == 0, success)

    def verify_install(self, target, version, options, foreign_link=False):
        self.assertTrue(self.start.exists())
        self.assertEqual(self.desktop.exists(), options or foreign_link)
        self.assertEqual(self.get("Install", "DisplayName"), "DDCFlow")
        self.assertEqual(self.get("Install", "DisplayVersion"), version)
        self.assertEqual(Path(self.get("Install", "InstallLocation")).resolve(), target.resolve())
        run = self.get("Options", self.entry)
        if options:
            self.assertTrue(run.endswith('" --login'))
            self.assertEqual(Path(run[1:-9]).resolve(), target / installer.PROGRAM)
        else:
            self.assertIsNone(run)
        for name, data in installer.payload().items():
            self.assertTrue((target / name).read_bytes() == data)

    @staticmethod
    def hold_image(path):
        import ctypes as c
        from ctypes import wintypes as w
        kernel = c.windll.kernel32
        kernel.CreateFileW.restype = w.HANDLE
        held = kernel.CreateFileW(str(path), 0x80000000, 1, None, 3, 0, None)
        if held == w.HANDLE(-1).value:
            raise OSError()
        return lambda: kernel.CloseHandle(w.HANDLE(held))

    def uninstall(self, target, wizard, delayed_unlock=False):
        un = target / "Uninstall-DDCFlow.exe"
        self.assertTrue(un.read_bytes() == installer.uninstaller(*installer.unpack(wizard.read_bytes())))
        if delayed_unlock:
            from threading import Timer
            unlock = Timer(1.5, self.hold_image(un))
            unlock.start()
            try:
                self.execute(un)
            finally:
                unlock.join()
        else:
            self.execute(un)
        # NSIS starts a second process from the test TEMP folder for removal.
        # The first process can exit before the second has even loaded.
        for _ in range(450):
            if not un.exists() and self.get("Install", "DisplayVersion") is None:
                break
            time.sleep(.1)
        if un.exists():
            print("Remaining test objects:", "exe", (target / installer.PROGRAM).is_file(),
                  "entry", self.get("Install", "DisplayVersion") is not None, "start", self.start.exists())
        self.assertFalse(un.exists())
        self.assertFalse((target / installer.PROGRAM).exists())
        self.assertFalse(self.start.exists())
        self.assertIsNone(self.get("Install", "DisplayVersion"))
        time.sleep(.3)

    def test_interactive_pages(self):
        import ctypes as c
        from ctypes import wintypes as w
        ui = c.windll.user32
        callback = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
        for language, code in ((1031, "de"), (1033, "en"), (1036, "fr"), (3082, "es")):
            print("Testing wizard", code, flush=True)
            wizard = self.wizard(lang=language)
            path = installer.ROOT / "language/setup" / (code + ".tsv")
            labels = dict(line.split("\t", 1) for line in path.read_text("utf8").splitlines())
            start = subprocess.STARTUPINFO()
            start.dwFlags |= subprocess.STARTF_USESHOWWINDOW
            start.wShowWindow = 0
            process = subprocess.Popen([wizard], cwd=self.base, env=self.env, startupinfo=start)
            windows, elements = [], {}

            @callback
            def owned(hwnd, _):
                pid = w.DWORD()
                ui.GetWindowThreadProcessId(hwnd, c.byref(pid))
                if pid.value == process.pid and ui.GetDlgItem(hwnd, 1):
                    windows.append(hwnd)
                return True

            @callback
            def text(hwnd, _):
                buf = c.create_unicode_buffer(512)
                if ui.GetWindowTextW(hwnd, buf, len(buf)):
                    elements[buf.value] = hwnd
                return True

            def page(key):
                expected = labels[key].replace("{version}", VERSION)
                for _ in range(160):
                    self.assertIsNone(process.poll())
                    windows.clear()
                    ui.EnumWindows(owned, 0)
                    for hwnd in windows:
                        elements.clear()
                        ui.EnumChildWindows(hwnd, text, 0)
                        button = ui.GetDlgItem(hwnd, 1)
                        if expected in elements and ui.IsWindowEnabled(button):
                            return hwnd
                    time.sleep(.05)
                self.fail(key)

            def advance(hwnd, control=1):
                self.assertTrue(ui.PostMessageW(hwnd, 273, control, ui.GetDlgItem(hwnd, control)))
                time.sleep(.12)

            try:
                welcome = page("WelcomeTitle")
                ui.GetWindowDpiAwarenessContext.restype = w.HANDLE
                ui.GetAwarenessFromDpiAwarenessContext.argtypes = [w.HANDLE]
                context = ui.GetWindowDpiAwarenessContext(w.HWND(welcome))
                self.assertGreaterEqual(ui.GetAwarenessFromDpiAwarenessContext(context), 1)
                advance(welcome)
                advance(page("DirectorySubtitle"))
                options = page("DesktopOption")
                for key in ("DesktopOption", "StartupOption"):
                    box = elements[labels[key]]
                    self.assertEqual(ui.SendMessageW(box, 240, 0, 0), 0)
                    ui.SendMessageW(box, 245, 0, 0)
                advance(options, 3)
                advance(page("DirectorySubtitle"))
                options = page("DesktopOption")
                for key in ("DesktopOption", "StartupOption"):
                    self.assertEqual(ui.SendMessageW(elements[labels[key]], 240, 0, 0), 1)
                advance(options)
                advance(page("FinishTitle"))
                self.assertEqual(process.wait(timeout=10), 0)
            finally:
                if process.poll() is None:
                    process.terminate()
                    process.wait(timeout=5)
            self.verify_install(self.install, VERSION, True)
            self.uninstall(self.install, wizard)

    def test_modified_packages_are_rejected(self):
        import struct
        import zlib
        original = self.wizard().read_bytes()
        stub, blocks = installer.unpack(original)
        self.assertEqual(installer.verify_setup(installer.SETUP, original, []),
                         {"installer-mismatch"})
        with self.assertRaises(ValueError):
            installer.unpack(original[:-1])
        for length in (0, len(blocks[0]) | 0x80000000, len(original)):
            damaged = bytearray(original)
            struct.pack_into("<I", damaged, len(stub) + 28, length)
            struct.pack_into("<I", damaged, len(damaged) - 4, zlib.crc32(damaged[512:-4]))
            with self.assertRaises(ValueError):
                installer.unpack(damaged)
        changed = bytearray(original)
        changed[original.index(blocks[5]) + 200] ^= 1
        struct.pack_into("<I", changed, len(changed) - 4, zlib.crc32(changed[512:-4]))
        self.assertEqual(installer.inspect_parts(changed, []), {"installer-content"})

    def test_preview_migration_and_name_conflict(self):
        old = self.work / "Programs/DDCFlow Rust"
        old.mkdir(parents=True)
        app = old / "DDCFlow-Rust.exe"
        un = old / "Uninstall-DDCFlow-Rust.exe"
        app.write_bytes(b"preview")
        un.write_bytes(b"previous")
        old_start = self.work / "PreviousStart.lnk"
        old_start.write_bytes(b"foreign")
        for section, entries in [
                ("Install", {"InstallLocation": str(old), "DisplayVersion": "0.3.15",
                             "UninstallString": f'"{un}"'}),
                ("Options", {self.entry: f'"{app}" --login'})]:
            with winreg.CreateKeyEx(winreg.HKEY_CURRENT_USER, self.key + "\\" + section, 0,
                                    winreg.KEY_WRITE | winreg.KEY_WOW64_64KEY) as key:
                for name, value in entries.items():
                    winreg.SetValueEx(key, name, 0, winreg.REG_SZ, value)
        wizard = self.wizard()
        other = old / installer.PROGRAM
        other.write_bytes(b"foreign")
        self.execute(wizard, success=False)
        self.assertEqual(other.read_bytes(), b"foreign")
        self.assertTrue(app.exists())
        other.unlink()
        release = self.hold_image(app)
        try:
            self.execute(wizard, success=False)
        finally:
            release()
        self.execute(wizard)
        self.assertEqual(self.get("Options", self.entry), f'"{other}" --login')
        self.assertEqual(self.get("Install", "DisplayName"), "DDCFlow")
        self.assertFalse(app.exists() or un.exists())
        self.assertTrue(other.is_file())
        self.assertEqual(old_start.read_bytes(), b"foreign")
        self.uninstall(old, wizard)
        self.assertIsNone(self.get("Options", self.entry))

    def test_update_repair_move_and_remove(self):
        previous = self.wizard("0.1.0", True)
        current = self.wizard(lang=1033)
        self.execute(previous)
        self.verify_install(self.install, "0.1.0", True)
        # Deny write sharing as Windows does while a program image is running.
        release = self.hold_image(self.install / installer.PROGRAM)
        try:
            self.execute(current, success=False)
            self.verify_install(self.install, "0.1.0", True)
        finally:
            release()
        self.execute(current)
        self.verify_install(self.install, VERSION, True)
        self.execute(previous, success=False)
        self.verify_install(self.install, VERSION, True)
        self.execute(current)
        self.verify_install(self.install, VERSION, True)
        for folder in ("DDCFlow-Rust.data", "DDCFlow.data"):
            data = self.install / folder
            data.mkdir()
            (data / ".portable").write_bytes(b"1")
            self.execute(current, self.moved, success=False)
            self.assertFalse(self.moved.exists())
            (data / ".portable").unlink()
        (self.install / "DDCFlow-Rust.data/.portable").write_bytes(b"1")
        (data / ".migrated-v1").write_bytes(b"1")
        keep = data / "note.txt"
        keep.write_bytes(b"test")
        self.execute(current, self.moved)
        self.verify_install(self.moved, VERSION, True)
        self.assertFalse((self.install / installer.PROGRAM).exists())
        self.assertEqual(keep.read_bytes(), b"test")
        self.uninstall(self.moved, current, delayed_unlock=True)
        self.assertFalse(self.desktop.exists())
        self.assertIsNone(self.get("Options", self.entry))

    def test_other_startup_entry_is_preserved(self):
        current = self.wizard(options=True)
        other = '"Another copy.exe" --login'
        with winreg.CreateKeyEx(winreg.HKEY_CURRENT_USER, self.key + "\\Options", 0,
                                winreg.KEY_WRITE | winreg.KEY_WOW64_64KEY) as key:
            winreg.SetValueEx(key, self.entry, 0, winreg.REG_SZ, other)
        self.execute(current, success=False)
        self.assertEqual(self.get("Options", self.entry), other)
        self.assertFalse(self.install.exists())
        plain = self.wizard()
        self.execute(plain)
        self.uninstall(self.install, plain)
        self.assertEqual(self.get("Options", self.entry), other)

    def test_defaults_conflicts_and_local_data(self):
        current = self.wizard()
        self.install.mkdir(parents=True)
        note = self.install / "note.txt"
        note.write_bytes(b"test")
        self.execute(current, success=False)
        self.assertEqual(note.read_bytes(), b"test")
        self.start.write_bytes(b"foreign")
        self.execute(current, self.moved, success=False)
        self.assertEqual(self.start.read_bytes(), b"foreign")
        self.start.unlink()
        self.desktop.write_bytes(b"foreign")
        self.execute(current, self.moved)
        self.verify_install(self.moved, VERSION, False, foreign_link=True)
        self.assertEqual(self.desktop.read_bytes(), b"foreign")
        marker = self.moved / "DDCFlow.data/.portable"
        marker.parent.mkdir()
        marker.write_bytes(b"1")
        self.uninstall(self.moved, current)
        self.assertEqual(self.desktop.read_bytes(), b"foreign")
        self.assertEqual(marker.read_bytes(), b"1")


if __name__ == "__main__":
    result = unittest.TestResult()
    unittest.defaultTestLoader.loadTestsFromTestCase(Setup).run(result)
    if not result.wasSuccessful():
        import re
        for test, trace in result.errors + result.failures:
            frames = re.findall(r'line (\d+), in (\w+)', trace)
            print(test._testMethodName, frames[-5:], "failed [masked]")
        sys.exit(1)
    print(result.testsRun, "setup tests OK (isolated wizard, upgrade, repair, move, uninstall and inspection).")
