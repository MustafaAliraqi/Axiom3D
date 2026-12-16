import json
import os
import socket
import subprocess
import sys
import time
import tempfile

GODOT = sys.argv[1]
PROJECT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "integrations", "godot"))
HOST = "127.0.0.1"
PORT = 39177
TOKEN = "axiom3d-ci-runtime-token"


def request(sock, payload):
    sock.sendall((json.dumps(payload) + "\n").encode("utf-8"))
    data = bytearray()
    while not data.endswith(b"\n"):
        chunk = sock.recv(65536)
        if not chunk:
            raise RuntimeError("Godot closed the bridge connection before replying")
        data.extend(chunk)
        if len(data) > 4 * 1024 * 1024:
            raise RuntimeError("Godot response exceeded 4 MiB")
    return json.loads(data.decode("utf-8"))


def main():
    log_file = tempfile.TemporaryFile()
    process = subprocess.Popen(
        [GODOT, "--headless", "--editor", "--path", PROJECT],
        stdout=log_file,
        stderr=subprocess.STDOUT,
    )
    try:
        deadline = time.time() + 45
        connected = None
        while time.time() < deadline:
            if process.poll() is not None:
                log_file.seek(0)
                details = log_file.read().decode("utf-8", errors="replace")[-12000:]
                raise RuntimeError(f"Godot exited early with status {process.returncode}. Editor log:\n{details}")
            try:
                connected = socket.create_connection((HOST, PORT), timeout=1)
                break
            except OSError:
                time.sleep(0.25)
        if connected is None:
            log_file.seek(0)
            details = log_file.read().decode("utf-8", errors="replace")[-12000:]
            raise RuntimeError(f"Godot editor plugin did not open its loopback listener. Editor log:\n{details}")
        with connected as sock:
            sock.settimeout(5)
            caps = request(sock, {
                "protocol": 1, "request_id": "ci-capabilities", "token": TOKEN,
                "operation": "capabilities", "args": {},
            })
            assert caps["ok"] is True, caps
            assert caps["request_id"] == "ci-capabilities", caps
            assert "scene.snapshot" in caps["result"]["operations"], caps

            unauthorized = request(sock, {
                "protocol": 1, "request_id": "ci-unauthorized", "token": "wrong",
                "operation": "capabilities", "args": {},
            })
            assert unauthorized["ok"] is False, unauthorized
            assert unauthorized["error"]["code"] == "unauthorized", unauthorized

            unsupported = request(sock, {
                "protocol": 1, "request_id": "ci-unsupported", "token": TOKEN,
                "operation": "arbitrary.execute", "args": {},
            })
            assert unsupported["ok"] is False, unsupported
            assert unsupported["error"]["code"] == "unsupported_operation", unsupported

        print("Godot 4 editor runtime bridge smoke test passed: listener, capability negotiation, token rejection, and operation allow-list.")
    finally:
        process.terminate()
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)
        log_file.close()


if __name__ == "__main__":
    main()
