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

A real integration fixture is provided at tests/blender_round_trip.py. Run it from
the repository root with:

~~~sh
blender --background --factory-startup --python tests/blender_round_trip.py
~~~

It negotiates capabilities, creates and snapshots a triangle, applies a world
transform, renders an image, saves a .blend file and verifies both artifacts.
CI currently verifies protocol contracts only; this runtime fixture is not claimed
as passed until run on a machine with Blender installed.
