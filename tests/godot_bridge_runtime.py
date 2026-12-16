import json
import os
import socket
import subprocess
import sys
import tempfile
import time

GODOT = sys.argv[1]
PROJECT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "integrations", "godot"))
HOST = "127.0.0.1"
PORT = 39177
TOKEN = "axiom3d-ci-runtime-token"


def read_response(sock):
    data = bytearray()
    while not data.endswith(b"\n"):
        chunk = sock.recv(65536)
        if not chunk:
            raise RuntimeError("Godot closed the bridge connection before replying")
        data.extend(chunk)
        if len(data) > 4 * 1024 * 1024:
            raise RuntimeError("Godot response exceeded 4 MiB")
    return json.loads(data.decode("utf-8"))


def request(sock, payload, fragmented=False, split_utf8=False):
    encoded = (json.dumps(payload, ensure_ascii=False) + "\n").encode("utf-8")
    if split_utf8:
        first_non_ascii = next(index for index, byte in enumerate(encoded) if byte >= 0x80)
        split = first_non_ascii + 1
        sock.sendall(encoded[:split])
        time.sleep(0.05)
        sock.sendall(encoded[split:])
    elif fragmented:
        split = max(1, len(encoded) // 2)
        sock.sendall(encoded[:split])
        time.sleep(0.05)
        sock.sendall(encoded[split:])
    else:
        sock.sendall(encoded)
    return read_response(sock)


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
            operations = caps["result"]["operations"]
            for operation in ["scene.snapshot", "node.set_transform", "mesh.create_triangles", "project.save"]:
                assert operation in operations, caps

            snapshot = request(sock, {
                "protocol": 1, "request_id": "ci-snapshot-1", "token": TOKEN,
                "operation": "scene.snapshot", "args": {},
            }, fragmented=True)
            assert snapshot["ok"] is True, snapshot
            assert snapshot["result"]["root"] == "Axiom3DTestScene", snapshot
            assert any(item["name"] == "TestNode" for item in snapshot["result"]["objects"]), snapshot

            transformed = request(sock, {
                "protocol": 1, "request_id": "ci-transform", "token": TOKEN,
                "operation": "node.set_transform",
                "args": {
                    "path": "TestNode",
                    "translation": [4, 5, 6],
                    "rotation": [0, 0, 0],
                    "scale": [1, 1, 1],
                },
            })
            assert transformed["ok"] is True, transformed
            snapshot_after_transform = request(sock, {
                "protocol": 1, "request_id": "ci-snapshot-transform", "token": TOKEN,
                "operation": "scene.snapshot", "args": {},
            })
            assert snapshot_after_transform["ok"] is True, snapshot_after_transform
            test_node = next(item for item in snapshot_after_transform["result"]["objects"] if item["name"] == "TestNode")
            assert test_node["translation"] == [4.0, 5.0, 6.0], test_node

            invalid_mesh = request(sock, {
                "protocol": 1, "request_id": "ci-invalid-mesh-index", "token": TOKEN,
                "operation": "mesh.create_triangles",
                "args": {
                    "name": "InvalidTriangle",
                    "vertices": [[0, 0, 0], [1, 0, 0], [0, 1, 0]],
                    "faces": [[0.5, 1, 2]],
                },
            })
            assert invalid_mesh["ok"] is False, invalid_mesh
            assert invalid_mesh["error"]["code"] == "invalid_index", invalid_mesh

            created = request(sock, {
                "protocol": 1, "request_id": "ci-mesh", "token": TOKEN,
                "operation": "mesh.create_triangles",
                "args": {
                    "name": "مكعب Axiom",
                    "vertices": [[0, 0, 0], [1, 0, 0], [0, 1, 0]],
                    "faces": [[0, 1, 2]],
                },
            }, split_utf8=True)
            assert created["ok"] is True, created
            assert created["result"]["name"] == "مكعب Axiom", created
            assert created["result"]["triangles"] == 1, created
            snapshot_after_mesh = request(sock, {
                "protocol": 1, "request_id": "ci-snapshot-mesh", "token": TOKEN,
                "operation": "scene.snapshot", "args": {},
            })
            assert snapshot_after_mesh["ok"] is True, snapshot_after_mesh
            assert any(item["name"] == "مكعب Axiom" for item in snapshot_after_mesh["result"]["objects"]), snapshot_after_mesh

            saved = request(sock, {
                "protocol": 1, "request_id": "ci-save", "token": TOKEN,
                "operation": "project.save", "args": {"path": "runtime-smoke.tscn"},
            })
            assert saved["ok"] is True, saved
            saved_path = os.path.join(PROJECT, "axiom3d_exports", "runtime-smoke.tscn")
            assert os.path.isfile(saved_path), saved_path
            with open(saved_path, "r", encoding="utf-8") as saved_scene:
                saved_text = saved_scene.read()
            assert "مكعب Axiom" in saved_text, "saved scene did not contain the created mesh"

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

            malformed_args = request(sock, {
                "protocol": 1, "request_id": "ci-malformed-args", "token": TOKEN,
                "operation": "capabilities", "args": [],
            })
            assert malformed_args["ok"] is False, malformed_args
            assert malformed_args["error"]["code"] == "invalid_arguments", malformed_args

            malformed_protocol = request(sock, {
                "protocol": "1", "request_id": "ci-malformed-protocol", "token": TOKEN,
                "operation": "capabilities", "args": {},
            })
            assert malformed_protocol["ok"] is False, malformed_protocol
            assert malformed_protocol["error"]["code"] == "protocol_mismatch", malformed_protocol

        # Exercise disconnect/reconnect lifecycle on the same editor process.
        # The plugin must release a closed peer and accept the next client.
        for cycle in range(3):
            deadline = time.time() + 10
            last_error = None
            while time.time() < deadline:
                try:
                    with socket.create_connection((HOST, PORT), timeout=1) as reconnect:
                        reconnect.settimeout(3)
                        reply = request(reconnect, {
                            "protocol": 1, "request_id": f"ci-reconnect-{cycle}",
                            "token": TOKEN, "operation": "capabilities", "args": {},
                        })
                        assert reply["ok"] is True, reply
                        assert reply["request_id"] == f"ci-reconnect-{cycle}", reply
                    last_error = None
                    break
                except (OSError, RuntimeError, AssertionError) as error:
                    last_error = error
                    time.sleep(0.2)
            if last_error is not None:
                raise RuntimeError(f"Godot bridge failed reconnect cycle {cycle}: {last_error}")
            time.sleep(0.1)

        print("Godot 4 editor runtime test passed: startup, capabilities, fragmented JSONL, scene snapshot, transform read-back, mesh creation, PackedScene save, auth/allow-list rejection, and three reconnect cycles.")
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
