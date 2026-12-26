"""Assemble only the explicit local application and optional Stream Deck payloads."""
from hashlib import sha256
import json
from pathlib import Path
import re
import sys
import struct
import zlib
import zipfile

import privacy

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "out"
VERSION = re.search(r'^version = "([0-9.]+)"', (ROOT / "Cargo.toml").read_text("utf8"), re.M)[1]
NAME = "DDCFlow-" + VERSION
UUID = "com.dokukaefer.ddcflowrust"


def symbol(size, key=False):
    shapes = dict(row.split(" ", 1) for row in (ROOT / "src/icons.txt").read_text("utf8").splitlines())
    art = []
    for name, shade in [("mark", "#f4fffe"), ("mark-arrow", "#7cf9cf")]:
        for seg in shapes[name].split(";"):
            points = " ".join(str(int(v)) for v in seg.split())
            art.append(f'<polyline points="{points}" stroke="{shade}"/>')
    bounds = "-240 -125 2880 2880" if key else "0 0 2400 2400"
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="{bounds}">'
           '<rect width="2400" height="2400" fill="#08786f" rx="480"/>'
           '<g fill="none" stroke-width="150" stroke-linecap="round" stroke-linejoin="round">'
           + "".join(art) + "</g></svg>")
    return svg.encode()


def plugin_png(size):
    # Rasterize the monitor mark at both required sizes, without ancillary metadata.
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    def sample(x, y):
        if max(5 - min(x, 24 - x), 0)**2 + max(5 - min(y, 24 - y), 0)**2 > 25:
            return 0, 0, 0, 0
        if ((3.5 <= x <= 20.5 and 4.5 <= y <= 16.5 and
             not (5 <= x <= 19 and 6 <= y <= 15)) or
                (11.25 <= x <= 12.75 and 16 <= y <= 19) or
                (8.5 <= x <= 15.5 and 18.5 <= y <= 20)):
            return 244, 255, 254, 255
        if ((7 <= x < 16 and abs(y - 10.5) <= .74) or
                (abs(x + abs(y - 10.5) - 16) < 1 and 7 <= y <= 14)):
            return 124, 249, 207, 255
        return 8, 120, 111, 255

    data = bytearray()
    for y in range(size):
        data.append(0)
        for x in range(size):
            samples = [sample((x + i / 4 + .125) * 24 / size, (y + j / 4 + .125) * 24 / size)
                       for i in range(4) for j in range(4)]
            data.extend(sum(c) // len(samples) for c in zip(*samples))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) +
            chunk(b"IDAT", zlib.compress(bytes(data), 0)) + chunk(b"IEND", b""))


def deck(exe):
    manifest = dict(UUID=UUID, Name="DDCFlow", Version=VERSION + ".0",
                    Description="Select and activate a saved DDCFlow profile.",
                    Icon="images/plugin", Category="DDCFlow", CategoryIcon="images/action",
                    CodePath="DDCFlow.exe", SDKVersion=2,
                    OS=[dict(Platform="windows", MinimumVersion="10")],
                    Software=dict(MinimumVersion="7.1"),
                    Actions=[dict(UUID=UUID + ".activate", Name="Activate profile",
                                  Icon="images/action", Controllers=["Keypad"],
                                  Tooltip="First press selects a profile. Hold to cycle. Tap to activate.",
                                  SupportedInMultiActions=False,
                                  States=[dict(Image="images/key", TitleAlignment="bottom", FontSize=10)])])
    manifest["Author"] = "DokuKaefer"
    items = {"DDCFlow.exe": exe, "manifest.json": json.dumps(manifest, indent=2).encode()}
    items["images/plugin.png"] = plugin_png(28)
    items["images/plugin" + "@2x.png"] = plugin_png(56)
    for name, size in [("action", 20), ("key", 72)]:
        items["images/" + name + ".svg"] = symbol(size, name == "key")
    return {UUID + ".sdPlugin/" + k: v for k, v in items.items()}


def checked_zip(path, files, names):
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for k, v in files.items():
            z.writestr(k, v)
    with zipfile.ZipFile(path) as check:
        if check.namelist() != list(files) or any(check.read(k) != v for k, v in files.items()):
            raise ValueError()
    hits = privacy.package(path.name, path.read_bytes(), names)
    if hits:
        sys.exit(privacy.report(hits))


NOTICES = ["LICENSE", "README.md", "CHANGELOG.md", "licenses/Dependencies.md",
              "licenses/Lucide.txt", "licenses/Rust-MIT.txt", "licenses/windows-link-0.2.1-MIT.txt",
              "licenses/windows-sys-0.61.2-MIT.txt", "licenses/Runtime.txt"]


def notices():
    # Keep the offline manual self-contained, without GitHub navigation or images.
    sources = {"README.md": "GUIDE.md", "licenses/Runtime.txt": f"licenses/Runtime-{VERSION}.txt"}
    return {name: (ROOT / sources.get(name, name)).read_bytes() for name in NOTICES}


def main():
    names = privacy.local_names()
    binary = OUT / (NAME + ".exe")
    exe = binary.read_bytes()
    if privacy.package(binary.name, exe, names):
        sys.exit("EXE gesperrt [maskiert]")
    portable = {binary.name: exe, **notices()}
    plugin = deck(exe)
    for k in NOTICES:
        if k not in ("README.md", "CHANGELOG.md"):
            plugin[UUID + ".sdPlugin/" + k] = portable[k]
    app_zip, deck_zip = OUT / (NAME + ".zip"), OUT / (NAME + "-StreamDeck.zip")
    checked_zip(app_zip, portable, names)
    checked_zip(deck_zip, plugin, names)
    artifacts = [binary, app_zip, deck_zip]
    if sys.argv[1:] == ["--setup"]:
        from installer import build_checked
        artifacts.append(build_checked(names))
        print("Setup and uninstaller verified.")
    elif sys.argv[1:]:
        sys.exit("Unknown package option")
    sums = "".join(f"{sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in artifacts)
    (OUT / (NAME + "-SHA256SUMS.txt")).write_text(sums, "ascii", newline="\n")
    print("EXE und zwei ZIP-Dateien abgeglichen. Lokale Paketprüfung bestanden.")


if __name__ == "__main__":
    try:
        main()
    except Exception:
        sys.exit("Paketaufbau fehlgeschlagen [maskiert]")
