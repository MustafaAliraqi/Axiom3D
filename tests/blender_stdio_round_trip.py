import json
import os
import select
import subprocess
import sys
import tempfile
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
BLENDER_SCRIPT = os.path.join(ROOT, "integrations", "blender", "axiom_blender_bridge.py")
BLENDER = os.environ.get("BLENDER_EXECUTABLE", "blender")


def request(process, request_id, operation, args):
    payload = {
        "protocol": 1,
        "request_id": request_id,
        "operation": operation,
        "args": args,
    }
    process.stdin.write(json.dumps(payload, separators=(",", ":")) + "\n")
    process.stdin.flush()
    ready, _, _ = select.select([process.stdout], [], [], 30)
    if not ready:
        raise TimeoutError(f"Blender did not answer {request_id} within 30 seconds")
    line = process.stdout.readline()
    if not line:
        raise RuntimeError(f"Blender closed stdout during {request_id}")
    try:
        response = json.loads(line)
    except json.JSONDecodeError as error:
        raise AssertionError(f"Non-JSON stdout from Blender during {request_id}: {line!r}") from error
    assert response.get("protocol") == 1, response
    assert response.get("request_id") == request_id, response
    return response


def main():
    with tempfile.TemporaryDirectory(prefix="axiom3d-blender-stdio-") as workspace:
        env = os.environ.copy()
        env["AXIOM3D_WORKSPACE"] = workspace
        process = subprocess.Popen(
            [BLENDER, "--background", "--factory-startup", "--python", BLENDER_SCRIPT, "--", "--stdio"],
            cwd=workspace,
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            bufsize=1,
        )
        try:
            caps = request(process, "stdio-caps", "capabilities", {})
            assert caps["ok"] is True, caps
            assert "object.create_mesh" in caps["result"]["operations"], caps

            name = "Axiom3DHostSmoke"
            created = request(process, "stdio-create", "object.create_mesh", {
                "name": name,
                "vertices": [[0, 0, 0], [1, 0, 0], [0, 1, 0]],
                "faces": [[0, 1, 2]],
            })
            assert created["ok"] is True, created

            matrix = [[1, 0, 0, 2], [0, 1, 0, 3], [0, 0, 1, 4], [0, 0, 0, 1]]
            moved = request(process, "stdio-transform", "object.set_transform", {
                "name": name,
                "matrix": matrix,
            })
            assert moved["ok"] is True, moved

            duplicate = request(process, "stdio-create-duplicate", "object.create_mesh", {
                "name": name,
                "vertices": [[0, 0, 0], [1, 0, 0], [0, 1, 0]],
                "faces": [[0, 1, 2]],
            })
            assert duplicate["ok"] is True, duplicate
            duplicate_name = duplicate["result"]["name"]
            assert duplicate_name != name, duplicate

            duplicate_matrix = [[1, 0, 0, 5], [0, 1, 0, 6], [0, 0, 1, 7], [0, 0, 0, 1]]
            duplicate_moved = request(process, "stdio-transform-duplicate", "object.set_transform", {
                "name": duplicate_name,
                "matrix": duplicate_matrix,
            })
            assert duplicate_moved["ok"] is True, duplicate_moved

            snapshot = request(process, "stdio-snapshot", "scene.snapshot", {})
            objects = snapshot["result"]["objects"]
            found = next(item for item in objects if item["name"] == name)
            assert found["matrix_world"][0][3] == 2.0, found
            assert found["matrix_world"][1][3] == 3.0, found
            assert found["matrix_world"][2][3] == 4.0, found
            duplicate_found = next(item for item in objects if item["name"] == duplicate_name)
            assert duplicate_found["matrix_world"][0][3] == 5.0, duplicate_found
            assert duplicate_found["matrix_world"][1][3] == 6.0, duplicate_found
            assert duplicate_found["matrix_world"][2][3] == 7.0, duplicate_found

            saved = request(process, "stdio-save", "project.save", {"path": "host-smoke.blend"})
            assert saved["ok"] is True, saved
            artifact = os.path.join(workspace, "host-smoke.blend")
            assert os.path.isfile(artifact) and os.path.getsize(artifact) > 0
            print("Blender persistent JSONL stdio round-trip passed: capabilities, duplicate mesh naming, per-object transform, snapshot and project save.")
        finally:
            if process.stdin:
                process.stdin.close()
            try:
                process.wait(timeout=30)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=10)


if __name__ == "__main__":
    main()
