# Blender adapter contract — Phase 4

The adapter is an out-of-process Blender Python bridge using JSON Lines. The host
owns process lifetime, timeouts, cancellation, permissions and workspace policy.
Blender does not receive arbitrary agent-generated Python code.

- Protocol version is explicit; negotiate capabilities before use.
- Each request has a host-generated ID echoed by one response.
- Each request line is bounded to 4 MiB.
- Operations are allow-listed and arguments validated before bpy access.
- Errors are structured; tracebacks are stderr-only.
- Artifacts are confined to AXIOM3D_WORKSPACE.
- Missing responses, process exit or mismatched IDs mean interrupted execution.

Blender coordinates are returned without silently converting units or handedness.
The host maps frames and units explicitly and records conversion provenance.
Object names are descriptive, not durable Axiom IDs. A persistent custom-property
mapping remains necessary for full semantic round-trip.

Advertised features are mesh read/write, world-transform write, render capture and
project save. B-Rep, CAD history, materials, animation and simulation are not
advertised.

The bridge has no arbitrary Python, shell, network or file-read operation. A
trusted host must still enforce sandboxing, resource limits, timeouts and approval
for destructive actions.
