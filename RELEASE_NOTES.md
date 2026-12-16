# Axiom3D v0.1.0-alpha.1

Axiom3D is an early, architecture-first 3D engineering environment. This prerelease
makes the current desktop, agent and adapter foundations available for evaluation.
It is not a claim that every planned 3D/CAD/VFX subsystem is complete.

## Included

- Representation-neutral scene model with stable node identity, transforms,
  relations, constraints, representation metadata and revision-checked transactions.
- Geometry primitives, affine transforms, units, triangle meshes, topology
  diagnostics, tolerances and conversion provenance.
- Provider-neutral agent runtime with bounded execution, deny-by-default tool
  permissions, confirmation grants, cancellation and execution journaling.
- OpenAI-compatible desktop provider adapter, configured through host environment
  variables, with a limited preview-scene tool allow-list.
- Blender background bridge with persistent JSONL session, capability negotiation,
  scene snapshot, selected primitive mesh creation, transform write, render capture
  and project save.
- Godot 4 editor bridge with authenticated loopback protocol, scene snapshot,
  transform write, triangle mesh creation and project save.
- Three.js IDE viewport, scene explorer, inspector, local commands, agent console,
  scene validation, history and structural/transform diff.
- Geometric/visual verification foundations, bounded Rapier rigid-body simulation
  and versioned adapter SDK.
- Linux, Windows and macOS desktop installer packages.

## Configure the model agent

Set `AXIOM3D_API_KEY` and `AXIOM3D_MODEL` before launching the native app.
`AXIOM3D_API_BASE_URL` is optional and defaults to
`https://api.openai.com/v1`. The endpoint must implement the OpenAI-compatible
Chat Completions tool-calling contract. The key is read by the native host and is
not stored in the project or browser UI.

## Important limitations

- The initial agent tools only inspect, add and move preview primitives. They
  cannot delete nodes, execute scripts, access arbitrary files or invoke Blender.
- Blender synchronization is explicit and one-way for the selected preview
  primitive; arbitrary Blender projects, materials, animation, rigs and bidirectional
  live synchronization are not included.
- The IDE preview is a validated projection into the core scene model, not yet the
  complete authoritative hybrid representation/asset editor.
- Godot runtime verification is bounded to the tested bridge operations and includes
  three sequential disconnect/reconnect cycles. Multi-client concurrency, arbitrary
  packet-boundary fuzzing and complete semantic round-trip remain future work.
- Simulation currently focuses on bounded rigid-body behavior. Fluid, soft-body,
  structural and general-purpose constraint solving are not claimed.
- Comprehensive cross-module bug, security, performance and recovery auditing is
  reserved for Phase 9.

This is an alpha prerelease intended for evaluation and integration feedback.
