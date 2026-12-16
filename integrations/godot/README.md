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

The integrations/godot directory is also a minimal Godot 4 editor test project (project.godot and main.tscn) and contains the plugin in its actual addons path. CI uses this same project with tests/godot_bridge_runtime.py. The workflow downloads the pinned Godot 4.4.1 editor, opens the test project headlessly, and checks that the plugin starts its loopback listener, negotiates capabilities, rejects an incorrect token, and rejects an operation outside the allow-list. The expanded runtime test passed on 2026-12-16 in [run 49709749354](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49709749354). A subsequent Phase 9 regression adds three sequential disconnect/reconnect cycles on the same editor process; that exact test passed in [run 49821566115](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49821566115). Coverage includes fragmented JSONL handling, scene snapshot, transform write/read-back, invalid-index rejection, triangle mesh creation, saved PackedScene content, authentication, operation allow-list enforcement and sequential reconnect. Multi-client concurrency, arbitrary packet-boundary fuzzing and complete Axiom semantic round-trip remain unverified. The [Godot runtime workflow](https://github.com/MustafaAliraqi/Axiom3D/actions/workflows/godot-runtime.yml) repeats the test on relevant changes.
