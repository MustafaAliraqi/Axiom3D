@tool
extends EditorPlugin

const PORT := 39177
const MAX_LINE_BYTES := 4 * 1024 * 1024
const PROTOCOL := 1

var _server := TCPServer.new()
var _peer: StreamPeerTCP
var _buffer := PackedByteArray()
var _token := ""

func _enter_tree() -> void:
    _token = str(ProjectSettings.get_setting("axiom3d/godot_bridge/token", ""))
    if _token.is_empty():
        push_warning("Axiom3D bridge disabled: configure project setting axiom3d/godot_bridge/token.")
        return
    var err := _server.listen(PORT, "127.0.0.1")
    if err != OK:
        push_error("Axiom3D bridge could not listen on 127.0.0.1:%d (error %d)." % [PORT, err])
        return
    set_process(true)
    print("Axiom3D Godot bridge listening on loopback port %d." % PORT)

func _exit_tree() -> void:
    set_process(false)
    if _peer != null:
        _peer.disconnect_from_host()
        _peer = null
    _server.stop()

func _process(_delta: float) -> void:
    if _peer == null and _server.is_connection_available():
        _peer = _server.take_connection()
        _buffer.clear()
    if _peer == null:
        return
    _peer.poll()
    if _peer.get_status() != StreamPeerTCP.STATUS_CONNECTED:
        _peer = null
        _buffer.clear()
        return
    var available := _peer.get_available_bytes()
    if available <= 0:
        return
    var packet := _peer.get_data(available)
    if packet[0] != OK:
        _peer = null
        _buffer.clear()
        return
    _buffer.append_array(packet[1] as PackedByteArray)
    while true:
        var split_at := _buffer.find(10)
        if split_at < 0:
            break
        if split_at > MAX_LINE_BYTES:
            _send_error("", "request_too_large", "Request exceeds 4 MiB.")
            _peer = null
            _buffer.clear()
            return
        var line_bytes := _buffer.slice(0, split_at)
        _buffer = _buffer.slice(split_at + 1)
        _handle_line(line_bytes.get_string_from_utf8())
    if _buffer.size() > MAX_LINE_BYTES:
        _send_error("", "request_too_large", "Request exceeds 4 MiB.")
        _peer = null
        _buffer.clear()

func _handle_line(line: String) -> void:
    var parser := JSON.new()
    var parse_error := parser.parse(line)
    if parse_error != OK or typeof(parser.data) != TYPE_DICTIONARY:
        _send_error("", "invalid_json", "Expected a JSON object.")
        return
    var request: Dictionary = parser.data
    var raw_request_id = request.get("request_id", "")
    if typeof(raw_request_id) != TYPE_STRING or raw_request_id.is_empty() or raw_request_id.length() > 128:
        _send_error("", "invalid_request_id", "request_id must be a string containing 1..128 characters.")
        return
    var request_id: String = raw_request_id
    var raw_protocol = request.get("protocol", -1)
    if typeof(raw_protocol) not in [TYPE_INT, TYPE_FLOAT] or not is_finite(float(raw_protocol)) or float(raw_protocol) != float(PROTOCOL):
        _send_error(request_id, "protocol_mismatch", "Unsupported protocol.")
        return
    var raw_token = request.get("token", "")
    if typeof(raw_token) != TYPE_STRING or raw_token != _token:
        _send_error(request_id, "unauthorized", "Bridge token is invalid.")
        return
    var raw_operation = request.get("operation", "")
    if typeof(raw_operation) != TYPE_STRING:
        _send_error(request_id, "invalid_operation", "operation must be a string.")
        return
    var operation: String = raw_operation
    var raw_args = request.get("args", {})
    if typeof(raw_args) != TYPE_DICTIONARY:
        _send_error(request_id, "invalid_arguments", "args must be a JSON object.")
        return
    var args: Dictionary = raw_args
    var result: Dictionary
    match operation:
        "capabilities":
            result = {"application":"Godot","version":Engine.get_version_info().string,
                "protocol":PROTOCOL,"operations":["capabilities","scene.snapshot","node.set_transform","mesh.create_triangles","project.save"],
                "features":["scene.read","transform.write","mesh.write","project.save"]}
        "scene.snapshot":
            result = _snapshot()
        "node.set_transform":
            result = _set_transform(args)
        "mesh.create_triangles":
            result = _create_mesh(args)
        "project.save":
            result = _save_project(args)
        _:
            _send_error(request_id, "unsupported_operation", "Operation is not allow-listed.")
            return
    if result.has("_error"):
        _send_error(request_id, str(result["_error"]), str(result.get("_message", "Operation failed.")))
    else:
        _send({"protocol":PROTOCOL,"request_id":request_id,"ok":true,"result":result})

func _snapshot() -> Dictionary:
    var root := get_editor_interface().get_edited_scene_root()
    if root == null:
        return {"_error":"no_scene","_message":"No edited scene is open."}
    var objects: Array[Dictionary] = []
    var nodes: Array[Node] = [root]
    nodes.append_array(root.find_children("*", "Node3D", true, false))
    for item in nodes:
        if item is Node3D:
            var n := item as Node3D
            objects.append({"path":str(root.get_path_to(n)),"name":n.name,"type":n.get_class(),
                "translation":[n.position.x,n.position.y,n.position.z],
                "rotation":[n.rotation.x,n.rotation.y,n.rotation.z],
                "scale":[n.scale.x,n.scale.y,n.scale.z]})
    return {"root":root.name,"objects":objects}

func _set_transform(args: Dictionary) -> Dictionary:
    var root := get_editor_interface().get_edited_scene_root()
    if root == null:
        return {"_error":"no_scene"}
    var path := str(args.get("path", ""))
    if path.is_empty() or path.contains(".."):
        return {"_error":"invalid_path"}
    var node := root.get_node_or_null(NodePath(path))
    if not node is Node3D:
        return {"_error":"not_found","_message":"Node3D path was not found."}
    var translation = args.get("translation", [])
    var rotation = args.get("rotation", [])
    var scale_value = args.get("scale", [])
    if not _valid_vector(translation) or not _valid_vector(rotation) or not _valid_vector(scale_value):
        return {"_error":"invalid_transform","_message":"translation, rotation and scale must be finite 3-vectors."}
    node.position = Vector3(translation[0], translation[1], translation[2])
    node.rotation = Vector3(rotation[0], rotation[1], rotation[2])
    node.scale = Vector3(scale_value[0], scale_value[1], scale_value[2])
    return {"path":path,"translation":translation,"rotation":rotation,"scale":scale_value}

func _create_mesh(args: Dictionary) -> Dictionary:
    var root := get_editor_interface().get_edited_scene_root()
    if root == null:
        return {"_error":"no_scene"}
    var name := str(args.get("name", ""))
    var vertices = args.get("vertices", [])
    var faces = args.get("faces", [])
    if name.is_empty() or name.length() > 128 or not vertices is Array or not faces is Array:
        return {"_error":"invalid_mesh"}
    if vertices.is_empty() or vertices.size() > 200000 or faces.is_empty() or faces.size() > 200000:
        return {"_error":"mesh_limit"}
    var points := PackedVector3Array()
    for point in vertices:
        if not _valid_vector(point):
            return {"_error":"invalid_vertex"}
        points.append(Vector3(point[0], point[1], point[2]))
    var indices := PackedInt32Array()
    for face in faces:
        if not face is Array or face.size() != 3:
            return {"_error":"triangles_only","_message":"Only triangle faces are supported by this operation."}
        for index in face:
            if typeof(index) != TYPE_INT and typeof(index) != TYPE_FLOAT:
                return {"_error":"invalid_index"}
            var numeric_index := float(index)
            if not is_finite(numeric_index) or numeric_index < 0.0 or numeric_index >= float(points.size()) or floor(numeric_index) != numeric_index:
                return {"_error":"invalid_index"}
            indices.append(int(numeric_index))
    var arrays := []
    arrays.resize(Mesh.ARRAY_MAX)
    arrays[Mesh.ARRAY_VERTEX] = points
    arrays[Mesh.ARRAY_INDEX] = indices
    var mesh := ArrayMesh.new()
    mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
    if mesh.get_surface_count() != 1:
        return {"_error":"mesh_creation_failed","_message":"ArrayMesh did not create the requested triangle surface."}
    var instance := MeshInstance3D.new()
    instance.name = name
    instance.mesh = mesh
    root.add_child(instance)
    instance.owner = root
    return {"name":instance.name,"vertices":points.size(),"triangles":indices.size() / 3}

func _save_project(args: Dictionary) -> Dictionary:
    var root := get_editor_interface().get_edited_scene_root()
    if root == null:
        return {"_error":"no_scene"}
    var relative := str(args.get("path", ""))
    if relative.is_empty() or relative.begins_with("/") or relative.contains("..") or not relative.ends_with(".tscn"):
        return {"_error":"unsafe_path","_message":"Use a relative .tscn path inside res://axiom3d_exports/."}
    var export_dir := ProjectSettings.globalize_path("res://axiom3d_exports")
    var dir_error := DirAccess.make_dir_recursive_absolute(export_dir)
    if dir_error != OK and dir_error != ERR_ALREADY_EXISTS:
        return {"_error":"directory_failed","_message":"Could not create export directory."}
    var target := "res://axiom3d_exports/" + relative.get_file()
    var packed := PackedScene.new()
    var pack_error := packed.pack(root)
    if pack_error != OK:
        return {"_error":"pack_failed","_message":"PackedScene.pack failed with %d." % pack_error}
    var save_error := ResourceSaver.save(packed, target)
    if save_error != OK:
        return {"_error":"save_failed","_message":"ResourceSaver.save failed with %d." % save_error}
    return {"path":target}

func _valid_vector(value: Variant) -> bool:
    if not value is Array or value.size() != 3:
        return false
    for component in value:
        if typeof(component) not in [TYPE_INT, TYPE_FLOAT] or not is_finite(float(component)):
            return false
    return true

func _send_error(request_id: String, code: String, message: String) -> void:
    _send({"protocol":PROTOCOL,"request_id":request_id,"ok":false,"error":{"code":code,"message":message}})

func _send(payload: Dictionary) -> void:
    if _peer != null and _peer.get_status() == StreamPeerTCP.STATUS_CONNECTED:
        _peer.put_data((JSON.stringify(payload) + "\n").to_utf8_buffer())
