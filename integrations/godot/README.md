# Godot 4 adapter

Copy addons/axiom3d_bridge into a Godot 4 project's addons directory and enable
Axiom3D Bridge in Project Settings > Plugins.

Before enabling, configure a non-empty project setting:
axiom3d/godot_bridge/token

The editor plugin listens only on 127.0.0.1:39177 and requires that shared token
on every request. Do not expose the port beyond loopback or reuse a production
secret. The plugin supports capability negotiation, scene snapshot, Node3D
transform updates, triangle-mesh creation and saving a PackedScene under
res://axiom3d_exports/.

Requests use newline-delimited JSON with protocol version 1, request_id, token,
operation and args. Operations are allow-listed. There is no arbitrary script
execution, shell command, network fetch, or arbitrary file path operation.

## Supported data and limits

The snapshot reads Node3D paths, names, class names, position, Euler rotation and
scale. Mesh creation accepts triangle faces only. Project save writes a packed
scene under the fixed export directory. The plugin does not yet preserve Axiom
stable IDs, constraints, materials, modifiers, animation, imported resources or
non-Node3D semantics. It does not implement render capture.

## Verification boundary

The GDScript is provided as an integration artifact. It must be enabled and
exercised in a real Godot 4 editor before the adapter can be claimed runtime-
verified. CI currently verifies Rust SDK contracts, not a Godot editor session.
