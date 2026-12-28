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


# Only the exact simulated images reviewed for the READMEs may enter Git.
# Retain older pairs to validate history. Package checks are separate.
REVIEWED_SCREENS = {
    ("docs/screens/cards-de-dark.png", "3f828a86f0e428d9212cf3e965b88780cdab9a75b44f89e6a391d7096db230b3"),
    ("docs/screens/cards-de-light.png", "701305ffaec09255a8bdba1a848f9322b19fb8c4dbb0a761eb4eb374d426c799"),
    ("docs/screens/cards-en-dark.png", "fe20570429f1631116d94bede5e413c56e877f15b61f6cdcbb9949754bb5412e"),
    ("docs/screens/cards-en-light.png", "27e6b67251509768579fb0aa25c22c965c78b07439457280e96355d418b87a49"),
    ("docs/screens/editor-de-dark.png", "312f40033961540a656274e8926dea596dfe1bd92f793186024eaf456f1bdf32"),
    ("docs/screens/editor-de-light.png", "9455255c395354f17d075cde7dfbe33e4ffa0e389e395b93266b2a0aa2a185b4"),
    ("docs/screens/editor-en-dark.png", "0aa0b5cc8b6138abe7c7b560f84719a3d210087ce555d0f972d9d8af28bba06d"),
    ("docs/screens/editor-en-light.png", "2f0da28cd4d28e68a00929796427daedc69e84d0471190411239fba4bb082648"),
    ("docs/screens/history-de-dark.png", "eb7ae20587a0e9813cf4bae64066498eced264be7b739fb4fc9713045c71ba03"),
    ("docs/screens/history-de-light.png", "78a74b327fd90623e98505f903223a246ade807926cebb0d0e1ab94548e6830c"),
    ("docs/screens/history-en-dark.png", "8545cd4e11c03a350aae0bfd29825b56d9ee0071a7f0a21943411b83f1f71ee8"),
    ("docs/screens/history-en-light.png", "9a719c928991ac6d575e895fecc875a6ff368b407bece5b1b51521024e4a71e8"),
    ("docs/screens/home-de-dark.png", "ef40bda162e02141c3791d3c84d1eba59de947d2ffcfc1a7e98ac795a7d476a4"),
    ("docs/screens/home-de-light.png", "26f4f4a77b8f1c06f3532ba9537d36c6846d0c6b7ad18bdef33cc29471006347"),
    ("docs/screens/home-en-dark.png", "67fc7712459774605ae32f960db12a03ef9d4729fe6c86e2a7f1abed0653b922"),
    ("docs/screens/home-en-light.png", "9080751c4b5d712333a1ccec67e442476dc5224eef2c6c2a9fb0ebc44403f8bb"),
    ("docs/screens/import-de-dark.png", "7ac63026452e848666c1ede7c878b45d21f747ada2777d027b8a29e6c5afff10"),
    ("docs/screens/import-de-light.png", "b3a5c1cb1e7366540bba5557b1042fe3856feb8860af0abb7c3e2a54432822fc"),
    ("docs/screens/import-en-dark.png", "8b8af646bd48fcb0f515cff4c34749194c874b28c7db12857439f1d9c376d605"),
    ("docs/screens/import-en-light.png", "6b05c317018bf5c1ac0bef8530c3fe618dafb072a993b639e7b3aa3cdbcac520"),
    ("docs/screens/sync-de-dark.png", "a4496af6ee21d89bf51bbe539bf2e42580ecc347c2a3b212a7506b073d03b107"),
    ("docs/screens/sync-de-light.png", "22e35bb6ef806c68a0ce420066c0f8b5e532555c3a12617343328eb670c0496d"),
    ("docs/screens/sync-en-dark.png", "cd69371a271601d5c14448fd65ff2bd13fd864c01299aede6d86821d3b79a805"),
    ("docs/screens/sync-en-light.png", "b539f850ea86c4333b73ff0530634dca0407c70dd7499a8f827cce2b9c09e792"),
    ("docs/screens/editor-de-dark.png", "6529f2564ec310c91255cc3cd181faf8c3c6cf9f7f670c892b74cd2493bbe477"),
    ("docs/screens/editor-de-light.png", "57e6877126124a940a69ba32b11ef2d411f997dac6814564262c22a9bcbf51eb"),
    ("docs/screens/editor-en-dark.png", "ce9e6321186fb4caefbb72443e820d678aa981da7f1928cc00dba481528ad311"),
    ("docs/screens/editor-en-light.png", "bf00b8a3c57acc7cefff0f4c5d8dd1200ff957162ecd51162373418710f4c0d9"),
    ("docs/screens/history-de-dark.png", "d021bc9a14246bb2816b584cc82bbaef9ec5b1ff9be211bcb673d4356e952072"),
    ("docs/screens/history-de-light.png", "0dc813c621e10f997f22becbc4704ddaa6357e04250cad981389f24f9fb1aa20"),
    ("docs/screens/history-en-dark.png", "411b3a27aa053f7f95c20a1d374abd9ed61d9e8f7f3b2f0bc4762fbc3831cfc0"),
    ("docs/screens/history-en-light.png", "0215f1fa7133ed05b32e86e31576bd1664be5f9cfc02485bec9bf653863eeda3"),
    ("docs/screens/home-de-dark.png", "9e0e23e7ed7eb455b1afe50a1eaab3c16d19e2db8ab74b8b8e9d46693acc52de"),
    ("docs/screens/home-de-light.png", "082adb866503fdad8af0590d0b143c46e9c82c65d9994df6f375beb1818f25d1"),
    ("docs/screens/home-en-dark.png", "099e058f8f2438221ca7b6992a2d37a20f3eaee49cea86e3124f0d11891f0fee"),
    ("docs/screens/home-en-light.png", "492526d6672b983392bdff9341a7aa613f98f4d8cf0efe5e8a5c749af40a0f12"),
    ("docs/screens/import-de-dark.png", "9d6a0094f9f5f9a639950707e39b67bb14e8a3cc945ca0beebb8b8c371d8a114"),
    ("docs/screens/import-de-light.png", "d81064e1c87486587e8a45f9a32d2787d954419325c821c3b4ca19b09a1d63d2"),
    ("docs/screens/import-en-dark.png", "2ca8aa98a789c7e77846ccbf2d90e0de997c1a00c9b842d578aa16a83b08e112"),
    ("docs/screens/import-en-light.png", "10b27e4803f07c22bfa2d2ecd8de365e483b1d00b51e969d54c054e0c2f3b177"),
    ("docs/screens/sync-de-dark.png", "835ce5fe5c7ef36181fe4f0f3005f6caf8901d418b244fe0ae43ffaad7587528"),
    ("docs/screens/sync-de-light.png", "80898d33392bc3de538f13d29faaf044864108c1351e97d34453cdf8d663d1f4"),
    ("docs/screens/sync-en-dark.png", "26de550632ad2c3bdb51367bd9c0579aa1ff58090fa345bcc021b0431301fdf7"),
    ("docs/screens/sync-en-light.png", "a5ac100bd864681ec33652239c273749bec05d17b93a4953d84dcc79790f5f47"),
    ("docs/screens/home-de-dark.png", "3e85657966c948382b0f524e9345d97a657febad383b30ad40c9f3a0414a0aec"),
    ("docs/screens/home-de-light.png", "6c7446b534ac32447bd76abed905d813ccf2a903c2835dd48a468d371390cb2f"),
    ("docs/screens/home-en-dark.png", "298041acee36466563d8ed292ae0e8d53780464ee12806b4177a3171951f801d"),
    ("docs/screens/home-en-light.png", "d5316477a8ff6c55c13166d7cebc8d2ce8da5bb34146b908901e312af81aa772"),
    ("docs/screens/tray-de-dark.png", "8c483c80a74963af5a7a5d7faa20129c38b8b62f427195543590efa79777d996"),
    ("docs/screens/tray-de-light.png", "f23b4db31411405660a9a07164417ba4cdfd714bb291befec43e5da35ab24a01"),
    ("docs/screens/tray-en-dark.png", "aa2bd53d754f1c8cb0a27b26c96be124fb036de0aa93987bd9399090fc58d8c5"),
    ("docs/screens/tray-en-light.png", "f988c358d2a2491bbd86316eeef94ee5a4f051722fb8c2498d12da1acd92d506"),
    ("docs/screens/home-de-dark.png", "a956cab07420d536500eb22aa588d6919cf360ae391311af9ac9e68a9575ad01"),
    ("docs/screens/home-de-light.png", "fec49784505d78ff78b201d10a68ddbb1c0b5f3565b52d9e9f883f7ac9e3cf06"),
    ("docs/screens/home-en-dark.png", "4f7136ddc083246a7b6b5fb96d72f5d8863c12b6ae24f3e5277375f17f2de5ea"),
    ("docs/screens/home-en-light.png", "95d955c9efd2406d1f230789d85e6a9b63e2038d4a421104cecaa6d8631b7e22"),
    ("docs/screens/editor-de-dark.png", "473c8be656efbb2c1b96b06ce10eeafc8343d78ce49b400e418bc0d5f625d7d6"),
    ("docs/screens/editor-de-light.png", "d76567c132492fbcae58b8750a8ad03d55fbc24187e65254cb451bf8d11b42d5"),
    ("docs/screens/editor-en-dark.png", "7cf6bdfbcbc1942c8e0a7307c7ede2c283c33b19ca165ec140b8a0deef97ff65"),
    ("docs/screens/editor-en-light.png", "bc6432a340295ebf6547caf01efe21c80f47ac19d57b51c0f5115a5a07163b22"),
    ("docs/screens/tray-de-dark.png", "e4eaedd6900d6a5bab36c965039e2d045e69076eaa06a33527157e46114fc42d"),
    ("docs/screens/tray-de-light.png", "80f37c9cc339377f0f3556682c1a0b3c4cc6f0492ad58f5743060f2554598c9a"),
    ("docs/screens/tray-en-dark.png", "9e808b41dc405db5f5b8f78e3dae5c80f838cf826b4c7560d6042f8ac476781c"),
    ("docs/screens/tray-en-light.png", "488fe75fa4f9917d580e5a2351f2b336e425d1e342736ee8b5cbdb7f58d29390"),
    ("docs/screens/history-de-dark.png", "69a4d5685d22d0d964eec54d72a9b5fe5d8e46a143657c2f1e2610dded240275"),
    ("docs/screens/history-de-light.png", "c8f98e80c336bc1016ca6a4cfbc152ce352b01884216e3da1dcfe3ff01309f68"),
    ("docs/screens/history-en-dark.png", "49a2574ee1b499b248ccdec67b7b35a7c1b62bcf518c42ba45735c538309a06b"),
    ("docs/screens/history-en-light.png", "a7caf1ecd5c7e11e36373a554b39d131091723ca74e0d35358de70a7b9685e80"),
    ("docs/screens/sync-de-dark.png", "d8527a5d6684e1b7681175ff6b182e436736c091effce3d40aaeabe031c875fa"),
    ("docs/screens/sync-de-light.png", "31154abd735f5b3559797eb3a5f243780e73a7943fc72021a8d98e6ba4143c1c"),
    ("docs/screens/sync-en-dark.png", "bbf752c75b7d26a18aebf36aa9591573af6354defdf289b74728acdd7a92e9d7"),
    ("docs/screens/sync-en-light.png", "8056a313d855984a6099adcf7a6416f651a30bf2a124e38ba6085ba44e9d7bcc"),
    ("docs/screens/import-de-dark.png", "bac55349123f75022948057809fecd96d1ad7f7881f92e06e929ebae7a591321"),
    ("docs/screens/import-de-light.png", "10ff4e38e3dcdda93c8354308d12c12f4dbbd3520885cf36e481d5712a89f082"),
    ("docs/screens/import-en-dark.png", "bc97205f045c93d51d744cdb85bfc2ccecf15067d6328ec91f43bff95a6cf923"),
    ("docs/screens/import-en-light.png", "4569b324a6c4822a8718bbaf071ed84172a92c209d776daedd5261aa67ed6310"),
}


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
        # Only this exact public setting may use a blocked config filename in Git.
        issue_chooser = path == ".github/ISSUE_TEMPLATE/config.yml" and mode == "100644"
        if mode not in ("100644", "100755") or (BLOCKED.search(path) and not issue_chooser):
            hits.add("excluded")
        elif (mode, path, oid) not in seen:
            data = git("cat-file", "blob", oid)
            if issue_chooser and data != b"blank_issues_enabled: false\n":
                hits.add("excluded")
            if path.startswith("docs/screens/"):
                if mode != "100644" or (path, hashlib.sha256(data).hexdigest()) not in REVIEWED_SCREENS:
                    hits.add("binary")
            else:
                hits |= inspect_bytes(data, names)
            seen.add((mode, path, oid))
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
