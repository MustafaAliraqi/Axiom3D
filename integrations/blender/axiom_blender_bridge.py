"""Axiom3D Blender bridge: bounded JSON Lines protocol for Blender background mode."""
from __future__ import annotations
import json, os, sys, traceback
from contextlib import contextmanager
from pathlib import Path

PROTOCOL_VERSION = 1
MAX_LINE_BYTES = 4 * 1024 * 1024
MAX_OBJECTS = 10000
MAX_VERTICES = 2_000_000
MAX_FACES = 2_000_000
MAX_SNAPSHOT_OBJECTS = 2_000
MAX_SNAPSHOT_VERTICES = 25_000
MAX_SNAPSHOT_FACES = 25_000
MAX_SNAPSHOT_INDICES = 100_000
SUPPORTED_OPERATIONS = {"capabilities", "scene.snapshot", "object.create_mesh",
                        "object.set_transform", "render.capture", "project.save"}

class BridgeError(Exception):
    def __init__(self, code, message):
        super().__init__(message)
        self.code = code

def finite_number(value, field):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise BridgeError("invalid_argument", field + " must be numeric")
    if not (-1.0e100 < float(value) < 1.0e100):
        raise BridgeError("invalid_argument", field + " must be finite and bounded")
    return float(value)

def validate_request(request):
    if not isinstance(request, dict):
        raise BridgeError("invalid_request", "request must be an object")
    if request.get("protocol") != PROTOCOL_VERSION:
        raise BridgeError("protocol_mismatch", "unsupported protocol version")
    rid = request.get("request_id")
    if not isinstance(rid, str) or not rid or len(rid) > 128:
        raise BridgeError("invalid_request_id", "request_id must be 1..128 characters")
    op = request.get("operation")
    if op not in SUPPORTED_OPERATIONS:
        raise BridgeError("unsupported_operation", "operation is not supported")
    args = request.get("args", {})
    if not isinstance(args, dict):
        raise BridgeError("invalid_arguments", "args must be an object")
    if op == "object.create_mesh":
        name, vertices, faces = args.get("name"), args.get("vertices"), args.get("faces")
        if not isinstance(name, str) or not name or len(name) > 256:
            raise BridgeError("invalid_argument", "name must be 1..256 characters")
        if not isinstance(vertices, list) or not vertices or len(vertices) > MAX_VERTICES:
            raise BridgeError("invalid_argument", "vertices count outside supported bounds")
        if not isinstance(faces, list) or not faces or len(faces) > MAX_FACES:
            raise BridgeError("invalid_argument", "faces count outside supported bounds")
        for i, point in enumerate(vertices):
            if not isinstance(point, list) or len(point) != 3:
                raise BridgeError("invalid_argument", "vertex must contain three coordinates")
            for axis, value in enumerate(point):
                finite_number(value, "vertices[%d][%d]" % (i, axis))
        for i, face in enumerate(faces):
            if not isinstance(face, list) or len(face) < 3 or len(face) > 1024:
                raise BridgeError("invalid_argument", "face must contain 3..1024 indices")
            if any(isinstance(x, bool) or not isinstance(x, int) or x < 0 or x >= len(vertices) for x in face):
                raise BridgeError("invalid_argument", "face contains invalid vertex index")
    elif op == "object.set_transform":
        matrix = args.get("matrix")
        if not isinstance(args.get("name"), str) or not args["name"] or not isinstance(matrix, list) or len(matrix) != 4:
            raise BridgeError("invalid_argument", "name and 4x4 matrix are required")
        for row in matrix:
            if not isinstance(row, list) or len(row) != 4:
                raise BridgeError("invalid_argument", "matrix must be 4x4")
            for value in row:
                finite_number(value, "matrix entry")
        if any(abs(float(matrix[3][i])) > 1e-12 for i in range(3)) or abs(float(matrix[3][3])-1.0) > 1e-12:
            raise BridgeError("invalid_argument", "only affine matrices are supported")
    elif op in ("render.capture", "project.save"):
        if not isinstance(args.get("path"), str) or not args["path"]:
            raise BridgeError("invalid_argument", "path is required")
    return request

def snapshot_mesh(mesh, remaining_vertices, remaining_faces, remaining_indices):
    vertex_count = len(mesh.vertices)
    face_count = len(mesh.polygons)
    if vertex_count > remaining_vertices or face_count > remaining_faces:
        return {
            "vertices": [], "faces": [],
            "vertex_count": vertex_count, "face_count": face_count,
            "index_count": None, "truncated": True,
        }, remaining_vertices, remaining_faces, remaining_indices
    index_count = 0
    for polygon in mesh.polygons:
        index_count += len(polygon.vertices)
        if index_count > remaining_indices:
            return {
                "vertices": [], "faces": [],
                "vertex_count": vertex_count, "face_count": face_count,
                "index_count": None, "index_count_lower_bound": index_count, "truncated": True,
            }, remaining_vertices, remaining_faces, remaining_indices
    return {
        "vertices": [[float(c) for c in vertex.co] for vertex in mesh.vertices],
        "faces": [[int(index) for index in polygon.vertices] for polygon in mesh.polygons],
        "vertex_count": vertex_count, "face_count": face_count,
        "index_count": index_count, "truncated": False,
    }, remaining_vertices - vertex_count, remaining_faces - face_count, remaining_indices - index_count

def response(rid, result=None, error=None):
    out = {"protocol": PROTOCOL_VERSION, "request_id": rid, "ok": error is None}
    out["result" if error is None else "error"] = (result or {}) if error is None else {"code": error.code, "message": str(error)}
    return out

@contextmanager
def suppress_blender_stdout():
    """Keep Blender operator status messages out of the JSONL protocol stream."""
    sys.stdout.flush()
    saved_stdout = os.dup(1)
    null_stdout = os.open(os.devnull, os.O_WRONLY)
    try:
        os.dup2(null_stdout, 1)
        yield
    finally:
        sys.stdout.flush()
        os.dup2(saved_stdout, 1)
        os.close(null_stdout)
        os.close(saved_stdout)

def workspace_path(raw):
    root = Path(os.environ.get("AXIOM3D_WORKSPACE", os.getcwd())).resolve()
    target = (root / raw).resolve()
    try:
        target.relative_to(root)
    except ValueError:
        raise BridgeError("unsafe_path", "artifact path must remain inside workspace")
    target.parent.mkdir(parents=True, exist_ok=True)
    return target

def execute(request):
    validate_request(request)
    op, args = request["operation"], request.get("args", {})
    if op == "capabilities":
        import bpy
        return {"protocol": PROTOCOL_VERSION, "application": "Blender",
                "blender_version": ".".join(map(str, bpy.app.version[:3])),
                "operations": sorted(SUPPORTED_OPERATIONS),
                "features": ["mesh.read", "mesh.write", "transform.write", "render.capture", "project.save"],
                "limits": {"objects": MAX_OBJECTS, "vertices": MAX_VERTICES, "faces": MAX_FACES}}
    import bpy
    if op == "scene.snapshot":
        scene_objects = list(bpy.context.scene.objects)
        objects = []
        remaining_vertices = MAX_SNAPSHOT_VERTICES
        remaining_faces = MAX_SNAPSHOT_FACES
        remaining_indices = MAX_SNAPSHOT_INDICES
        truncated = len(scene_objects) > MAX_SNAPSHOT_OBJECTS
        for obj in scene_objects[:MAX_SNAPSHOT_OBJECTS]:
            item = {"name": obj.name, "type": obj.type,
                    "matrix_world": [[float(v) for v in row] for row in obj.matrix_world]}
            if obj.type == "MESH":
                mesh_data, remaining_vertices, remaining_faces, remaining_indices = snapshot_mesh(
                    obj.data, remaining_vertices, remaining_faces, remaining_indices
                )
                item["mesh"] = mesh_data
                truncated = truncated or mesh_data["truncated"]
            objects.append(item)
        return {"scene": bpy.context.scene.name, "objects": objects,
                "truncated": truncated,
                "snapshot_limits": {
                    "objects": MAX_SNAPSHOT_OBJECTS,
                    "vertices": MAX_SNAPSHOT_VERTICES,
                    "faces": MAX_SNAPSHOT_FACES,
                    "indices": MAX_SNAPSHOT_INDICES,
                }}
    if op == "object.create_mesh":
        mesh = bpy.data.meshes.new(args["name"] + "Mesh")
        mesh.from_pydata(args["vertices"], [], args["faces"])
        mesh.update()
        obj = bpy.data.objects.new(args["name"], mesh)
        bpy.context.collection.objects.link(obj)
        return {"name": obj.name, "type": obj.type, "vertex_count": len(mesh.vertices), "face_count": len(mesh.polygons)}
    if op == "object.set_transform":
        obj = bpy.data.objects.get(args["name"])
        if obj is None:
            raise BridgeError("not_found", "object does not exist")
        from mathutils import Matrix
        obj.matrix_world = Matrix(args["matrix"])
        return {"name": obj.name, "matrix_world": [[float(v) for v in row] for row in obj.matrix_world]}
    if op in ("render.capture", "project.save"):
        target = workspace_path(args["path"])
        if op == "render.capture":
            scene, old = bpy.context.scene, bpy.context.scene.render.filepath
            try:
                scene.render.filepath = str(target)
                with suppress_blender_stdout():
                    bpy.ops.render.render(write_still=True)
            finally:
                scene.render.filepath = old
        else:
            with suppress_blender_stdout():
                bpy.ops.wm.save_as_mainfile(filepath=str(target))
        if not target.is_file():
            raise BridgeError("artifact_missing", "Blender did not produce the requested artifact")
        root = Path(os.environ.get("AXIOM3D_WORKSPACE", os.getcwd())).resolve()
        return {"path": str(target.relative_to(root)), "bytes": target.stat().st_size}
    raise BridgeError("unsupported_operation", "operation is not supported")

def encode_response_line(payload):
    encoded = json.dumps(payload, separators=(",", ":"))
    if len(encoded.encode("utf-8")) + 1 > MAX_LINE_BYTES:
        request_id = payload.get("request_id") if isinstance(payload, dict) else None
        encoded = json.dumps(
            response(request_id, error=BridgeError("response_too_large", "Response exceeds 4 MiB.")),
            separators=(",", ":"),
        )
    return encoded

def handle_line(line):
    rid = None
    try:
        if len(line.encode("utf-8")) > MAX_LINE_BYTES:
            raise BridgeError("request_too_large", "request exceeds maximum line size")
        request = json.loads(line)
        rid = request.get("request_id") if isinstance(request, dict) else None
        validate_request(request)
        return response(rid, execute(request))
    except BridgeError as exc:
        return response(rid, error=exc)
    except (json.JSONDecodeError, UnicodeError) as exc:
        return response(rid, error=BridgeError("invalid_json", str(exc)))
    except Exception as exc:
        traceback.print_exc(file=sys.stderr)
        return response(rid, error=BridgeError("application_error", str(exc)))

def main():
    if "--self-test" in sys.argv:
        req = {"protocol": 1, "request_id": "test", "operation": "object.create_mesh",
               "args": {"name": "tri", "vertices": [[0,0,0],[1,0,0],[0,1,0]], "faces": [[0,1,2]]}}
        assert validate_request(req)
        try:
            validate_request(dict(req, protocol=99))
        except BridgeError:
            pass
        else:
            raise AssertionError("protocol mismatch accepted")
        try:
            validate_request(dict(req, args={"name":"x","vertices":[[0,0,float("inf")]],"faces":[[0,0,0]]}))
        except BridgeError:
            pass
        else:
            raise AssertionError("non-finite coordinate accepted")
        return 0
    if "--stdio" not in sys.argv:
        print("Launch through Blender with -- --stdio", file=sys.stderr)
        return 2
    for raw in sys.stdin:
        print(encode_response_line(handle_line(raw.rstrip("\n"))), flush=True)
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
