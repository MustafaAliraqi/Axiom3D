import importlib.util
import unittest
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

if __name__ == "__main__":
    unittest.main()
