import importlib.util
import unittest
from types import SimpleNamespace
from pathlib import Path

MODULE = Path(__file__).parents[1] / "integrations" / "blender" / "axiom_blender_bridge.py"
SPEC = importlib.util.spec_from_file_location("axiom_blender_bridge", MODULE)
BRIDGE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BRIDGE)

class ProtocolTests(unittest.TestCase):
    def setUp(self):
        self.valid = {"protocol": 1, "request_id": "test-1", "operation": "object.create_mesh",
                      "args": {"name": "tri", "vertices": [[0,0,0],[1,0,0],[0,1,0]], "faces": [[0,1,2]]}}

    def test_valid_mesh_request(self):
        self.assertEqual(BRIDGE.validate_request(self.valid)["request_id"], "test-1")

    def test_rejects_protocol_mismatch(self):
        with self.assertRaises(BRIDGE.BridgeError):
            BRIDGE.validate_request(dict(self.valid, protocol=2))

    def test_rejects_invalid_face_index(self):
        bad = dict(self.valid, args=dict(self.valid["args"], faces=[[0,1,9]]))
        with self.assertRaises(BRIDGE.BridgeError):
            BRIDGE.validate_request(bad)

    def test_rejects_non_finite_coordinate(self):
        bad = dict(self.valid, args=dict(self.valid["args"], vertices=[[0,0,float("inf")]]))
        with self.assertRaises(BRIDGE.BridgeError):
            BRIDGE.validate_request(bad)

    def test_rejects_projective_matrix(self):
        bad = {"protocol":1,"request_id":"t","operation":"object.set_transform",
               "args":{"name":"Cube","matrix":[[1,0,0,0],[0,1,0,0],[0,0,1,0],[1,0,0,1]]}}
        with self.assertRaises(BRIDGE.BridgeError):
            BRIDGE.validate_request(bad)

    def test_unknown_operation_is_rejected(self):
        with self.assertRaises(BRIDGE.BridgeError):
            BRIDGE.validate_request(dict(self.valid, operation="python.exec"))

    def test_response_size_is_bounded(self):
        payload = {"protocol":1,"request_id":"large","ok":True,"result":{"data":"x" * BRIDGE.MAX_LINE_BYTES}}
        encoded = BRIDGE.encode_response_line(payload)
        self.assertLessEqual(len(encoded.encode("utf-8")) + 1, BRIDGE.MAX_LINE_BYTES)
        decoded = __import__("json").loads(encoded)
        self.assertFalse(decoded["ok"])
        self.assertEqual(decoded["error"]["code"], "response_too_large")

    def test_response_echoes_request_id(self):
        request = {"protocol":1,"request_id":"test-1","operation":"unsupported","args":{}}
        result = BRIDGE.handle_line(__import__("json").dumps(request))
        self.assertEqual(result["request_id"], "test-1")
        self.assertFalse(result["ok"])
        self.assertEqual(result["error"]["code"], "unsupported_operation")

    def test_snapshot_mesh_respects_global_geometry_budget(self):
        mesh = SimpleNamespace(
            vertices=[SimpleNamespace(co=(0.0, 0.0, 0.0)) for _ in range(3)],
            polygons=[SimpleNamespace(vertices=(0, 1, 2))],
        )
        snapshot, remaining_vertices, remaining_faces, remaining_indices = BRIDGE.snapshot_mesh(mesh, 3, 1, 3)
        self.assertFalse(snapshot["truncated"])
        self.assertEqual(snapshot["vertex_count"], 3)
        self.assertEqual(snapshot["face_count"], 1)
        self.assertEqual(snapshot["index_count"], 3)
        self.assertEqual(remaining_vertices, 0)
        self.assertEqual(remaining_faces, 0)
        self.assertEqual(remaining_indices, 0)

    def test_oversized_snapshot_mesh_omits_geometry_explicitly(self):
        mesh = SimpleNamespace(
            vertices=[SimpleNamespace(co=(0.0, 0.0, 0.0)) for _ in range(4)],
            polygons=[SimpleNamespace(vertices=(0, 1, 2))],
        )
        snapshot, remaining_vertices, remaining_faces, remaining_indices = BRIDGE.snapshot_mesh(mesh, 3, 1, 3)
        self.assertTrue(snapshot["truncated"])
        self.assertEqual(snapshot["vertices"], [])
        self.assertEqual(snapshot["faces"], [])
        self.assertEqual(snapshot["vertex_count"], 4)
        self.assertEqual(remaining_vertices, 3)
        self.assertEqual(remaining_faces, 1)
        self.assertEqual(remaining_indices, 3)

    def test_snapshot_mesh_rejects_excessive_polygon_indices(self):
        mesh = SimpleNamespace(
            vertices=[SimpleNamespace(co=(0.0, 0.0, 0.0)) for _ in range(4)],
            polygons=[SimpleNamespace(vertices=(0, 1, 2, 3))],
        )
        snapshot, remaining_vertices, remaining_faces, remaining_indices = BRIDGE.snapshot_mesh(mesh, 4, 1, 3)
        self.assertTrue(snapshot["truncated"])
        self.assertIsNone(snapshot["index_count"])
        self.assertEqual(snapshot["index_count_lower_bound"], 4)
        self.assertEqual(snapshot["vertices"], [])
        self.assertEqual(remaining_vertices, 4)
        self.assertEqual(remaining_faces, 1)
        self.assertEqual(remaining_indices, 3)

if __name__ == "__main__":
    unittest.main()
