"""Offline checks. Never echo a match, path, Git diagnostic or exception."""
import argparse
import ctypes
import getpass
import hashlib
import io
import os
from pathlib import Path
import re
import socket
import struct
import subprocess
import sys
import zipfile


def git(*args):
    return subprocess.check_output(["git", *args], stderr=subprocess.DEVNULL)


def config(key, local=False):
    try:
        return git("config", *(["--local"] if local else []), "--get", key).decode().strip()
    except subprocess.CalledProcessError:
        return ""


def local_names():
    values = [getpass.getuser(), socket.gethostname(), os.environ.get("COMPUTERNAME", ""),
              Path.home().name]
    if os.name == "nt":
        buf = ctypes.create_unicode_buffer(512)
        if ctypes.windll.secur32.GetUserNameExW(3, buf, ctypes.byref(ctypes.c_ulong(512))):
            values.append(buf.value)
    for key in ["user.name", "author.name", "committer.name"]:
        try:
            values.append(git("config", "--global", "--get", key).decode().strip())
        except subprocess.CalledProcessError:
            pass
    values += os.environ.get("DDCFLOW_PRIVATE_TERMS", "").split("|")
    return [s for s in values if len(s) >= 3 and s.lower() != "dokukaefer"]


RULES = {
    "email": r"[\w.+%-]{1,100}@[\w.-]+\.[a-z]{2,}",
    "path": r"(?<!\w)[a-z]:[\\/](?:[\w. -]+[\\/]|[\w.-]{3,})|/(?:home|users|mnt|volumes)/[^/\s]+/|\\\\[\w.-]+\\[\w$.-]+|file:/[/]/",
    "personal": r"""(?i:\b(?:user(?:name)?|computername|hostname|real.?name|author|full.?name|owner))["']?\s*[:=]\s*["']?[A-Za-z][\w.-]+""",
    "secret": r"""(?:gh[pousr]_|github_pat_|sk-|AKIA|glpat-)[a-z0-9_-]{12,}|-----BEGIN [\w ]*PRIVATE KEY-----|(?:password|passwd|secret|api[_-]?key|token)["']?\s*[:=]\s*["']?[\w./+-]{5,}|bearer\s+[\w.-]{8,}|://[^/\s]+:[^/\s]+@""",
    "device": r"""(?:\b(?:monitor[_-]?)?(?:serial(?:number)?|edid|device[_-]?path|physical[_-]?id))["']?\s*[:=]\s*["']?[\w+/\\=-]{3,}|display#[\w&]+#|edid(?:[ _-]?raw)?["']?\s*[:=]\s*\[\s*\d+|00(?:[ :\-]?ff){6}[ :\-]?00""",
    "config": r"""["'](?:profiles?|monitors?|settings|hotkeys?|shortcuts?|mappings?|inputMap|devices|config|preferences|logs?)["']\s*:\s*[\[{"']""",
    "position": r"""["']?(?:x|left|latitude|lat)["']?\s*[:=]\s*-?\d+[^}\n]{0,60}["']?(?:y|top|longitude|lon)["']?\s*[:=]\s*-?\d+|[-+]?\d{1,3}\.\d{5,},\s*[-+]?\d{1,3}\.\d{5,}""",
    "log": r"\b\d{4}-\d\d-\d\d[T ][0-9]{2}:[0-9]{2}:[0-9]{2}|\[(?:info|warn|debug|error|trace)\]\s+\S",
    "debug": r"\b[^\s/\\]{1,100}\.pdb\b",
}
BLOCKED = re.compile(r"(?i)(^|/)(?:\.git|\.tools|\.local|\.env[^/]*|out|target|backup|logs?|credentials|secrets?|profiles?|settings|config|diagnostics?|edid)(?:[/._-]|$)|\.(?:bak|dmp|log|ini|db|sqlite|pem|key|pdb|tmp|reg|env|cfg|der|pfx|old)$")


def inspect_text(text, names=()):
    # Windows device class prefix and this application's fixed local IPC endpoint.
    # No computer name, user directory or network location is allowed here.
    text = text.replace(r"\\.\DISPLAY", "DISPLAY").replace(
        r"\\.\pipe\DDCFlow.RustPreview.v1", "DDCFlow.RustPreview.v1")
    # Rust uses the reserved Windows null device. Only the exact device
    # name is safe. Continue flagging any suffix, share or directory.
    text = re.sub(r"\\\\\.\\NUL(?![\w$./\\-])", "NUL", text)
    hits = {key for key, pattern in RULES.items()
            if re.search(pattern, text, re.I)}
    lowered = text.casefold()
    if any(n.casefold() in lowered for n in names):
        hits.add("local")
    return hits


def inspect_bytes(data, names, binary=False):
    if not binary:
        if b"\0" in data:
            return {"binary"}
        return inspect_text(data.decode("utf-8-sig"), names)
    hits = set()
    for name in names:
        if name.encode("utf-16le") in data or name.encode() in data:
            hits.add("local")
    for part in re.findall(rb"[\x20-\x7e\x80-\xff]{4,}", data):
        hits.update(inspect_text(part.decode("utf8", "replace"), names))
    for offset in (0, 1):
        for part in re.findall(r"[\x20-\x7e\u00a0-\u024f]{4,}", data[offset:].decode("utf-16le", "replace")):
            hits.update(inspect_text(part, names))
    if b"\x00\xff\xff\xff\xff\xff\xff\x00" in data:
        hits.add("device")
    return hits


def check_exe(data, names):
    return inspect_bytes(data, names, True) | pe_metadata(data)


def pe_metadata(data, nsis=False):
    hits = set()
    machine = b"\x4c\x01" if nsis else b"\x64\x86"
    directory = 96 if nsis else 112
    pe = struct.unpack_from("<I", data, 60)[0]
    if data[:2] != b"MZ" or data[pe:pe+6] != b"PE\0\0" + machine:
        return hits | {"format"}
    count = struct.unpack_from("<H", data, pe+6)[0]
    table = pe+24+struct.unpack_from("<H", data, pe+20)[0]
    if not count or table + count*40 > len(data):
        return hits | {"format"}
    sections = [data[i:i+8] for i in range(table, table+count*40, 40)]
    if (any(data[pe+12:pe+20]) or any(data[pe+24+directory+6*8:pe+24+directory+7*8])
            or b"RSDS" in data or b"NB10" in data or any(s.startswith((b".debug", b".zdebug")) for s in sections)):
        hits.add("debug")
    return hits


def package(name, data, names):
    hits = inspect_text(name, names)
    if BLOCKED.search(name) or ".." in Path(name).parts or Path(name).is_absolute():
        hits.add("excluded")
    suffix = Path(name).suffix.lower()
    if suffix == ".zip":
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            for entry in archive.infolist():
                if not entry.is_dir():
                    hits |= package(entry.filename, archive.read(entry), names)
    elif suffix == ".exe" and name.endswith("-Setup-x64.exe"):
        from installer import verify_setup
        hits |= verify_setup(name, data, names)
    elif suffix == ".exe":
        hits |= check_exe(data, names)
        if b"NullsoftInst" in data or b"Inno Setup Setup Data" in data:
            hits.add("installer-needs-unpacking")
    elif name == "com.dokukaefer.ddcflowrust.sdPlugin/manifest.json":
        # The fixed public project identity is the only permitted manifest author.
        identity_field = b'"Author": "' + b"DokuKaefer" + b'"'
        if data.count(identity_field) != 1:
            hits.add("identity")
        hits |= inspect_bytes(data.replace(identity_field, b""), names)
    elif name in {"com.dokukaefer.ddcflowrust.sdPlugin/images/plugin" + k + ".png"
                  for k in ("", "@2x")}:
        from package import plugin_png
        if data != plugin_png(56 if "@2x" in name else 28):
            hits.add("unknown")
        elif "@2x" in name:
            # The exact high-DPI asset name looks like an email address.
            # Its full path and every byte, including PNG chunks, matched above.
            hits.discard("email")
    elif name in {"com.dokukaefer.ddcflowrust.sdPlugin/images/" + k + ".svg"
                  for k in ("key", "action")}:
        from package import symbol
        label = Path(name).stem
        if data != symbol({"key": 72, "action": 20}[label], label == "key"):
            hits.add("unknown")
        hits |= inspect_bytes(data, names)
    elif suffix in {".txt", ".md", ".json"} or Path(name).name == "LICENSE":
        hits |= inspect_bytes(data, names)
    else:
        hits.add("unknown")
    return hits


def identity():
    mail = config("user.email", True)
    if (not re.fullmatch(r"(?:\d+\+)?DokuKaefer@users\.noreply\.github\.com", mail, re.I)
            or hashlib.sha256(mail.encode()).hexdigest() != config("privacy.confirmedEmailHash", True)
            or config("user.name", True) != "DokuKaefer"
            or any(os.getenv(k, "DokuKaefer") != "DokuKaefer" for k in
                   ("GIT_AUTHOR_NAME", "GIT_COMMITTER_NAME"))
            or any(os.getenv(k, mail) != mail for k in
                   ("GIT_AUTHOR_EMAIL", "GIT_COMMITTER_EMAIL", "EMAIL"))
            or any(config(k) != "false" for k in ("commit.gpgsign", "tag.gpgsign"))):
        raise ValueError()
    expected = f"DokuKaefer <{mail}>"
    for role in ["GIT_AUTHOR_IDENT", "GIT_COMMITTER_IDENT"]:
        if not git("var", role).decode().startswith(expected + " "):
            raise ValueError()
    return expected


def tree(entries, names, seen):
    hits = set()
    for entry in entries.rstrip(b"\0").split(b"\0"):
        if not entry:
            continue
        meta, raw = entry.split(b"\t", 1)
        mode, a, b = meta.decode().split()
        oid = b if a == "blob" else a
        path = raw.decode()
        hits |= inspect_text(path, names)
        if mode not in ("100644", "100755") or BLOCKED.search(path):
            hits.add("excluded")
        elif oid not in seen:
            hits |= inspect_bytes(git("cat-file", "blob", oid), names)
            seen.add(oid)
    return hits


def history(names, expected, seen):
    hits = set()
    for rev in git("rev-list", "--all").decode().splitlines():
        hits |= tree(git("ls-tree", "-r", "-z", rev), names, seen)
        headers, body = git("cat-file", "commit", rev).decode().split("\n\n", 1)
        for role in ("author", "committer"):
            if f"\n{role} {expected} " not in headers:
                hits.add("identity")
        hits |= inspect_text(headers.replace(expected, "") + "\n" + body, names)
    for ref in git("for-each-ref", "--format=%(refname)").decode().splitlines():
        hits |= inspect_text(ref, names)
        if git("cat-file", "-t", ref).strip() == b"tag":
            headers, body = git("cat-file", "tag", ref).decode().split("\n\n", 1)
            if f"\ntagger {expected} " not in headers:
                hits.add("identity")
            hits |= inspect_text(headers.replace(expected, "") + "\n" + body, names)
    return hits


def report(hits):
    return "Datenschutz: " + (", ".join(sorted(hits)) + " [maskiert]" if hits else "OK")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--staged", action="store_true")
    parser.add_argument("--history", action="store_true")
    parser.add_argument("--message")
    parser.add_argument("--package", nargs="+")
    args = parser.parse_args()
    names, hits, seen = local_names(), set(), set()
    if args.staged or not any(vars(args).values()):
        identity()
        hits |= tree(git("ls-files", "-s", "-z"), names, seen)
    if args.history:
        hits |= history(names, identity(), seen)
    if args.message:
        hits |= inspect_bytes(Path(args.message).read_bytes(), names)
    for path in args.package or []:
        hits |= package(Path(path).name, Path(path).read_bytes(), names)
    print(report(hits))
    return int(bool(hits))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception:
        sys.exit("Datenschutz: Identität, Datenformat oder Prüfung ungültig [maskiert]")
