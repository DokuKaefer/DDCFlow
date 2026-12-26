"""Build the per-user Windows wizard in an isolated folder with a fixed payload."""
from pathlib import Path
import os
import re
import shutil
import subprocess

from package import NAME, VERSION, ROOT, OUT, notices
from resources import icon

SETUP = NAME + "-Setup-x64.exe"
PROGRAM = "DDCFlow.exe"
LANGS = dict(de="GERMAN", en="ENGLISH", fr="FRENCH", es="SPANISH")


def strings():
    entries, reference = [], None
    for code, language in LANGS.items():
        lines = (ROOT / "language/setup" / (code + ".tsv")).read_text("utf8").splitlines()
        keys = {}
        for line in lines:
            key, text = line.split("\t", 1)
            if not re.fullmatch("[A-Za-z]+", key) or key in keys or not text:
                raise ValueError("Invalid setup translation")
            keys[key] = sorted(re.findall(r"{\w+}", text))
            if set(keys[key]) - {"{previous}", "{version}"} or any(ch in text for ch in '$"\t'):
                raise ValueError("Invalid template")
            text = text.replace("{previous}", "$PreviousVersion").replace("{version}", "${VERSION}")
            text = text.replace(r"\n", r"$\r$\n")
            entries.append('LangString ' + key + ' ${LANG_' + language + '} "' + text + '"')
        if reference is None:
            reference = keys
        if reference != keys:
            raise ValueError("Mismatched translations")
    return "\n".join(entries)


def payload():
    return {PROGRAM: (OUT / (NAME + ".exe")).read_bytes(),
            **notices(), "licenses/NSIS.txt": (ROOT / "licenses/NSIS.txt").read_bytes()}


def compile_setup(folder, *, test=None, options=False, lang=None, version=VERSION):
    exe = os.environ.get("DDCFLOW_NSIS") or shutil.which("makensis")
    if not exe:
        raise RuntimeError("NSIS missing")
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError()
    folder = folder.resolve()
    folder.mkdir(exist_ok=True, parents=True)
    for name in ("installer.nsi", "options.nsh"):
        shutil.copyfile(ROOT / "scripts" / name, folder / name)
    (folder / "app.ico").write_bytes(icon())
    (folder / "translations.nsh").write_text(strings(), "utf-8-sig")
    install = ["!macro InstallFiles", "SetOverwrite on"]
    remove = ["!macro RemoveFiles DIR APP UNINSTALLER"]
    for name, data in payload().items():
        target = folder / "files" / name
        target.parent.mkdir(exist_ok=True, parents=True)
        target.write_bytes(data)
        dest = str(Path(name))
        install.append(r'SetOutPath "$INSTDIR\licenses"' if "/" in name else r'SetOutPath "$INSTDIR"')
        install.append('File "files\\' + dest + '"')
        installed = "${APP}" if name == PROGRAM else dest
        remove.append('!insertmacro DeleteInstalledFile "${DIR}\\' + installed + '"')
    install.extend([r'SetOutPath "$INSTDIR"', "!macroend"])
    remove.extend([r'RMDir "${DIR}\licenses"', r'!insertmacro DeleteInstalledFile "${DIR}\${UNINSTALLER}"',
                   'RMDir "${DIR}"', "!macroend"])
    params = [f'!define VERSION "{version}"']
    if test:
        if not re.fullmatch("[a-f0-9]{32}", test):
            raise ValueError()
        params.append("!define TEST_SETUP " + test)
        if options:
            params.append("!define TEST_OPTIONS")
        if lang:
            params.append("!define TEST_LANG " + str(int(lang)))
    (folder / "build.nsh").write_text("\n".join(params + install + remove), "ascii")
    result = subprocess.run([exe, "/NOCONFIG", "/INPUTCHARSET", "UTF8", "/V2", "installer.nsi"],
                            cwd=folder, capture_output=True, timeout=90)
    if result.returncode or b"warning " in result.stdout.lower():
        codes = re.findall(rb"(?:line |warning )(\d+)", result.stdout + result.stderr)
        raise RuntimeError("NSIS build rejected " + str(codes[:8]))
    return (folder / "candidate.exe").read_bytes()


# The Unicode NSIS 3.13 wizard, nsDialogs and System are build inputs.
# A different NSIS release must be reviewed before its binaries can be shipped.
WIZARD = "3ad2dc318056d0a2024af1804ea741146cfc18cc404649a44610cbf8b2056cf2"
DIALOGS = "9c76f4d53ceee2a471c936e0899688405e1009ce962d140e9acb49ed68d114cb"
SYSTEM = "afe032f942e2ed0bf7494ec08ba813f5739fb522c640bde81d30ecaf9f894432"


def unpack(data, uninstall=False):
    import struct
    import zlib
    offset = data.index(b"\xef\xbe\xad\xdeNullsoftInst") - 4
    flags, = struct.unpack_from("<I", data, offset)
    header_size, total = struct.unpack_from("<II", data, offset + 20)
    crc, = struct.unpack_from("<I", data, len(data) - 4)
    if (offset < 512 or offset % 512 or flags != 8 + int(uninstall)
            or total != len(data) - offset or crc != zlib.crc32(data[512:-4])):
        raise ValueError("Invalid installer structure")
    pos = offset + 28
    blocks = []
    while pos < len(data) - 4:
        size, = struct.unpack_from("<I", data, pos)
        pos += 4
        if not size or size & 0x80000000 or pos + size > len(data) - 4:
            raise ValueError("Unknown compression or truncated data")
        blocks.append(data[pos:pos + size])
        pos += size
    if not blocks or len(blocks[0]) != header_size or pos != len(data) - 4:
        raise ValueError("Invalid installer header")
    return data[:offset], blocks


def uninstaller(stub, blocks):
    import struct
    # Setup and uninstall use the same icon. Each replacement must be identical.
    icons, body = blocks[-2:]
    pos = 0
    while pos < len(icons) - 4:
        size, dest = struct.unpack_from("<II", icons, pos)
        pos += 8
        if (not size or pos + size > len(icons) - 4 or dest + size > len(stub)
                or icons[pos:pos+size] != stub[dest:dest+size]):
            raise ValueError("Unexpected uninstall resource")
        pos += size
    if icons[pos:] != bytes(4):
        raise ValueError("Invalid icon table")
    return stub + body


def inspect_parts(data, names):
    from hashlib import sha256
    import privacy
    stub, blocks = unpack(data)
    executable = uninstaller(stub, blocks)
    _, inner = unpack(executable, True)
    files = payload()
    if (len(blocks) != 7 + len(files) or len(inner) != 2 or inner[1] != blocks[3]
            or [sha256(v).hexdigest() for v in blocks[1:5]] != [WIZARD, DIALOGS, SYSTEM, WIZARD]
            or blocks[5:-2] != list(files.values())):
        return {"installer-content"}
    # Only the NSIS bootstrapper and its pinned plugins are 32-bit.
    # The payload must still pass the full x64 application check.
    hits = set()
    for part in (stub, blocks[2], blocks[3]):
        hits |= privacy.pe_metadata(part, nsis=True)
    for name, content in files.items():
        hits |= privacy.package(name, content, names)
    for control in blocks[1:5] + [blocks[-2]]:
        hits |= privacy.inspect_bytes(control, names, True)
    # Two fixed NSIS/Windows literals resemble a secret and a personal path.
    # Match the complete manifest attribute and the complete NUL-terminated
    # standard folder, only within the byte-for-byte reproduced wizard.
    common = b'publicKeyToken=' + b'"6595b64144ccf1df"'
    default_dir = ("C:" + chr(92) + "Program Files\0").encode("utf-16le")
    hits |= privacy.inspect_bytes(stub.replace(common, bytes(len(common))), names, True)
    for header in (blocks[0], inner[0]):
        hits |= privacy.inspect_bytes(header.replace(default_dir, bytes(len(default_dir))), names, True)
    return hits


def staging():
    import tempfile
    temp = ROOT / ".tools/tmp"
    temp.mkdir(parents=True, exist_ok=True)
    return tempfile.TemporaryDirectory(prefix="setup-", dir=temp)


def verify_setup(name, data, names):
    if name != SETUP:
        return {"installer-needs-unpacking"}
    try:
        # No installer is launched during package inspection.
        with staging() as temp:
            if data != compile_setup(Path(temp)):
                return {"installer-mismatch"}
        return inspect_parts(data, names)
    except Exception:
        return {"installer-needs-unpacking"}


def build_checked(names):
    import privacy
    with staging() as temp:
        data = compile_setup(Path(temp))
        hits = privacy.package(SETUP, data, names)
        if hits:
            raise SystemExit(privacy.report(hits))
        destination = OUT / SETUP
        (Path(temp) / "candidate.exe").replace(destination)
    return destination
