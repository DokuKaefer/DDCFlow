"""Generate Windows resources from the same artwork as the companion module."""
from pathlib import Path
import struct
import subprocess
import sys
import zlib

from package import VERSION, plugin_png


def icon():
    images = []
    sizes = [16, 24, 32, 48, 64, 128]
    directory = bytearray(struct.pack("<HHH", 0, 1, len(sizes)))
    offset = 6 + 16 * len(sizes)
    for n in sizes:
        image = plugin_png(n)
        assert image[37:41] == b"IDAT"
        raw = zlib.decompress(image[41:-16])
        stride = 4 * n + 1
        pixels, mask = bytearray(), bytearray()
        for row in reversed(range(n)):
            i = row * stride
            assert raw[i] == 0
            bits = bytearray((n + 31) // 32 * 4)
            for x in range(n):
                j = i + 1 + x * 4
                r, g, b, a = raw[j:j+4]
                if not a:
                    bits[x // 8] |= 128 >> (x % 8)
                pixels.extend((b, g, r, a))
            mask.extend(bits)
        header = struct.pack("<IiiHHIIiiII", 40, n, 2*n, 1, 32, 0, len(pixels), 0, 0, 0, 0)
        data = header + pixels + mask
        directory.extend(struct.pack("<BBBBHHII", n, n, 0, 0, 1, 32, len(data), offset))
        offset += len(data)
        images.append(data)
    return bytes(directory) + b"".join(images)


def build(folder):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "app.ico").write_bytes(icon())
    version = VERSION.replace(".", ",") + ",0"
    (folder / "app.rc").write_text(f'''1 ICON "app.ico"
1 VERSIONINFO
FILEVERSION {version}
PRODUCTVERSION {version}
FILETYPE 1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "DDCFlow Rust"
      VALUE "ProductName", "DDCFlow Rust"
      VALUE "FileVersion", "{VERSION}"
      VALUE "ProductVersion", "{VERSION}"
      VALUE "OriginalFilename", "DDCFlow-Rust.exe"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
''', "ascii")
    subprocess.run(["windres", "-F", "pe-x86-64", "-i", "app.rc", "-O", "coff", "-o", "app.o"],
                   cwd=folder, check=True, capture_output=True)


if __name__ == "__main__":
    try:
        build(Path(sys.argv[1]))
    except Exception:
        sys.exit("Windows resources failed [masked]")
