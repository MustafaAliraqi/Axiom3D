# Axiom3D Blender adapter (Phase 4)

The adapter runs inside Blender's Python runtime and communicates with the host over
bounded JSON Lines on stdin/stdout.

## Requirements and launch

Requires Blender 3.6+. Set AXIOM3D_WORKSPACE to the project root.

~~~sh
blender --background --factory-startup --python integrations/blender/axiom_blender_bridge.py -- --stdio
~~~

Send one JSON object per line. Each request has protocol version 1, a unique
request ID, an operation and args. Each response echoes the request ID. Stdout is
reserved for protocol responses; diagnostics go to stderr.

~~~json
{"protocol":1,"request_id":"cap-1","operation":"capabilities","args":{}}
~~~

## Operations

- capabilities: Blender version, operations and explicit limits.
- scene.snapshot: object names/types/world matrices and mesh vertices/faces.
- object.create_mesh: creates a mesh from bounded vertices and polygon indices.
- object.set_transform: applies a finite affine 4x4 world matrix.
- render.capture: renders to a path inside the configured workspace.
- project.save: saves a .blend file inside the configured workspace.

Unknown operations, malformed indices, non-finite numbers, oversized requests and
paths escaping the workspace are rejected. There is no arbitrary Python execution,
shell access, network access, file read API, or implicit permission escalation.

## Round-trip boundary

Current snapshots preserve Blender object name, type, world transform and polygon
mesh data. Axiom stable node IDs, typed constraints, non-mesh representations,
materials, modifiers, animation, collections, custom properties and dependency
graphs are not round-tripped yet. Names are not stable identities. Coordinate and
unit conversion must be explicit in the host. Mesh snapshots may be truncated.

## Verification

Run protocol checks with CPython:

~~~sh
python integrations/blender/axiom_blender_bridge.py --self-test
~~~

A real integration test must launch Blender in background mode, negotiate
capabilities, create and snapshot a mesh, apply a transform, render an image,
save a .blend file and verify the artifacts. CI does not claim this Blender
runtime test until a Blender runner has actually executed it.
