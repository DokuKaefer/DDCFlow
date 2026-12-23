"""Exercise the packaged module against a loopback host using only demo replies."""
import base64
import hashlib
import json
from pathlib import Path
import socket
import subprocess
import sys
import time
import zipfile

from installer import staging
from package import NAME, OUT, UUID


def handshake(stream):
    headers = {}
    assert stream.readline(2048).startswith(b"GET / ")
    for _ in range(64):
        line = stream.readline(4096)
        if line == b"\r\n":
            break
        name, value = line.split(b":", 1)
        headers[name.lower()] = value.strip()
    assert headers[b"upgrade"].lower() == b"websocket"
    # RFC 6455 handshake used by the local WebSocket server.
    value = headers[b"sec-websocket-key"] + b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"
    accept = base64.b64encode(hashlib.sha1(value).digest())
    stream.write(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n"
                 b"Connection: Upgrade\r\nSec-WebSocket-Accept: " + accept + b"\r\n\r\n")
    stream.flush()


def send(stream, event, saved="", context="test"):
    data = dict(event=event, context=context, action=UUID + ".activate",
                payload=dict(settings=dict(profile=saved)))
    msg = json.dumps(data).encode()
    assert 126 <= len(msg) < 65536
    stream.write(b"\x81\x7e" + len(msg).to_bytes(2, "big") + msg)
    stream.flush()


def receive(stream, expected):
    opcode, size = stream.read(2)
    assert opcode == 129 and 128 <= size <= 254
    count = size & 127
    if count == 126:
        count = int.from_bytes(stream.read(2), "big")
    key = stream.read(4)
    msg = json.loads(bytes(b ^ key[i % 4] for i, b in enumerate(stream.read(count))))
    assert msg["event"] == expected
    if expected != "registerPlugin":
        assert msg["context"] == "test"
    return msg


def exercise(stream):
    handshake(stream)
    assert receive(stream, "registerPlugin")["uuid"] == "demo"
    send(stream, "keyDown", context="dismissed")
    send(stream, "willDisappear", context="dismissed")
    send(stream, "keyUp", context="dismissed")
    send(stream, "keyDown")
    send(stream, "keyUp")
    first = receive(stream, "setSettings")["payload"]["profile"]
    title = receive(stream, "setTitle")["payload"]["title"]
    assert title and first
    send(stream, "willAppear", first)
    assert receive(stream, "setTitle")["payload"]["title"] == title
    send(stream, "keyDown", first)
    time.sleep(.95)
    send(stream, "keyUp", first)
    second = receive(stream, "setSettings")["payload"]["profile"]
    assert second and second != first
    assert receive(stream, "setTitle")["payload"]["title"] != title
    send(stream, "keyDown", second)
    send(stream, "keyUp", second)
    receive(stream, "setTitle")
    receive(stream, "showOk")
    send(stream, "keyDown", "missing")
    send(stream, "keyUp", "missing")
    receive(stream, "showAlert")


def main():
    with staging() as temp, socket.socket() as host:
        exe = Path(temp) / "DDCFlow.exe"
        with zipfile.ZipFile(OUT / (NAME + "-StreamDeck.zip")) as package:
            module = package.read(UUID + ".sdPlugin/DDCFlow.exe")
            if module != (OUT / (NAME + ".exe")).read_bytes():
                raise ValueError()
            exe.write_bytes(module)
        host.bind(("127.0.0.1", 0))
        host.settimeout(8)
        host.listen(1)
        app = subprocess.Popen([exe, "--sandbox", "-port", str(host.getsockname()[1]),
                                "-pluginUUID", "demo", "-registerEvent", "registerPlugin"],
                               cwd=temp)
        try:
            conn, _ = host.accept()
            with conn, conn.makefile("rwb") as stream:
                conn.settimeout(5)
                exercise(stream)
            assert app.wait(timeout=5) == 0
        finally:
            if app.poll() is None:
                app.terminate()
                app.wait(timeout=5)


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        import traceback
        print("Module test failed", type(error).__name__,
              [f.lineno for f in traceback.extract_tb(error.__traceback__)], "[masked]")
        sys.exit(1)
    print("Module registration, selection, title, hold, tap, dismissal and alert OK.")
