"""Run inside Blender: blender --background --factory-startup --python tests/blender_round_trip.py"""
import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "integrations" / "blender"))
import axiom_blender_bridge as bridge  # noqa: E402
import bpy  # noqa: E402

def call(operation, args=None):
    return bridge.execute({"protocol":1,"request_id":"integration-"+operation,
                           "operation":operation,"args":args or {}})

def main():
    os.environ.setdefault("AXIOM3D_WORKSPACE", str(ROOT))
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.object.camera_add(location=(4, -6, 5))
    bpy.context.scene.camera = bpy.context.object
    bpy.ops.object.light_add(type="AREA", location=(2, -3, 5))
    bpy.context.object.data.energy = 500
    capabilities = call("capabilities")
    assert capabilities["application"] == "Blender"
    created = call("object.create_mesh", {"name":"AxiomTriangle",
        "vertices":[[0,0,0],[1,0,0],[0,1,0]],"faces":[[0,1,2]]})
    assert created["vertex_count"] == 3 and created["face_count"] == 1
    call("object.set_transform", {"name":"AxiomTriangle",
        "matrix":[[1,0,0,2],[0,1,0,3],[0,0,1,4],[0,0,0,1]]})
    snapshot = call("scene.snapshot")
    triangle = next(item for item in snapshot["objects"] if item["name"]=="AxiomTriangle")
    assert len(triangle["mesh"]["vertices"]) == 3
    assert triangle["matrix_world"][0][3] == 2.0
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x = 64
    scene.render.resolution_y = 64
    scene.render.resolution_percentage = 100
    image = call("render.capture", {"path":"artifacts/blender/roundtrip.png"})
    project = call("project.save", {"path":"artifacts/blender/roundtrip.blend"})
    assert image["bytes"] > 0 and project["bytes"] > 0
    assert (ROOT / image["path"]).is_file()
    assert (ROOT / project["path"]).is_file()
    print(json.dumps({"ok":True,"blender":capabilities["blender_version"],
                      "mesh":created,"render":image,"project":project}))

if __name__ == "__main__":
    main()
