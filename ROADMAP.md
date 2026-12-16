# Axiom3D implementation roadmap

Work proceeds in sequence. Broad bug hunting, hardening, and systematic correction are reserved for Phase 9. During implementation, only blockers that prevent the next step are fixed.

| Phase | Scope | Estimate |
|---|---|---:|
| 0 | Product baseline, architecture, repository and CI | 3–5 workdays |
| 1 | Project/scene model, identity, relations, representations, dependencies, transactions | 12–17 |
| 2 | Geometry contracts, mesh path, conversion metadata, validation | 12–18 |
| 3 | Provider-neutral Agent Harness, context, planning, tools, permissions, recovery | 12–18 |
| 4 | Real Blender adapter and round-trip workflow | 10–16 |
| 5 | Spatial reasoning, constraints, impact analysis, intent planning | 14–22 |
| 6 | Integrated IDE, chat, code editor, viewport, inspector, history and diffs | 20–30 |
| 7 | Geometric/numerical/visual verification, first simulation integration, benchmark harness | 20–30 |
| 8 | Adapter SDK, one additional integration, packaging and first release | 15–25 |
| 9 | Dedicated bug hunt, regression, performance, security and release stabilization | 15–25 |

**First broad usable release estimate: 133–206 workdays.** At five workdays per week, approximately 27–41 weeks. This is a planning range, not a guaranteed delivery date. Advanced multi-engine support, deep CAD integrations, high-fidelity fluid/structural solvers, and broad formal guarantees are later expansion programs.

## Phase exit criteria

### Phase 0 — Baseline
Deliver architecture boundaries, repository conventions, license, CI, and explicit implementation-status vocabulary.

### Phase 1 — Core scene foundation
Deliver project metadata, stable node IDs, semantic nodes, transforms, typed relationships, constraints, representation registry, dependency invalidation, revisions, and transactions. A small scene must be representable, serialized, reloaded, inspected, and edited without making mesh the canonical scene model.

### Phase 2 — Geometry
Deliver geometry-neutral contracts, one concrete geometry path, conversion provenance, tolerance policies, and validation result types. Do not label unimplemented representations as working.

### Phase 3 — Agent Harness
Deliver provider abstraction, context inspection, planning, tool routing, cancellation, permissions, structured results, and recoverable execution. The agent must call deterministic tools rather than treating generated text as execution.

### Phase 4 — Blender
Deliver a real bridge/add-on, capability negotiation, bounded read/write operations, render capture, artifact exchange, and supported-feature round-trip fixtures.

### Phase 5 — Spatial intelligence
Deliver semantic scene inspection, coordinate-frame-aware relations, constraint evaluation, dependency impact analysis, and bounded counterfactual previews.

### Phase 6 — IDE
Deliver a unified desktop workflow: chat, code, viewport, scene explorer, inspector, selection synchronization, history, and visual/geometric diffs.

### Phase 7 — Verification and simulation
Deliver reproducible geometric, numerical, and visual reports; a solver integration; and a design-intelligence benchmark. State assumptions and limits for every verification claim.

### Phase 8 — First release
Deliver a versioned adapter SDK, one additional integration selected from actual demand, packaging, examples, migration policy, and release pipeline.

### Phase 9 — Final stabilization
Perform systematic bug hunting and correction across serialization, geometry, agents, adapters, UI, security, performance, and recovery. This is the planned comprehensive correction phase.

## Progress reporting
For every phase, record actual implementation, exact tests/commands and results, limitations, and remaining work. A stub, folder, or interface alone never satisfies an exit criterion.


## Live implementation status — 2026-12-16

- **Phase 0 — COMPLETE:** product baseline, architecture boundaries, repository conventions, MIT license, and Rust CI.
- **Phase 1 — COMPLETE:** project manifest and scene persistence; stable node identity; semantic nodes, transforms, relations and typed constraints; representation registry and dependency validation; transitive invalidation; revision-checked transactions; path validation. Dedicated workspace verification passed.
- **Phase 2 — COMPLETE:** geometry-neutral tolerance/conversion contracts; explicit conversion provenance; points, vectors, units, coordinate-frame IDs, affine transforms, AABBs, rays, triangles, indexed triangle meshes, mesh operations, topology diagnostics and structured validation. Rust CI and dedicated verification passed on commit `3ca1fa7e8dd265319d03e38a2d28d45d3164103a`.
- **Phase 3 — IMPLEMENTED:** provider-neutral request/response protocol; provider trait; registered deterministic tools; explicit deny-by-default allow-list and separate confirmation grants; bounded turn/tool/context/output limits; cancellation; JSON-validated structured tool I/O; duplicate call protection; execution journal export/import and interrupted-call marking; deterministic fake-provider tests. See [Agent Harness contract](docs/agent-harness.md).

### Phase 3 exit boundary

The core harness is implemented and its Rust CI verifies formatting, workspace tests and Clippy. This does **not** mean a commercial model provider, streaming transport, persistent journal database, user-confirmation UI, sandbox, or real 3D application tool has been integrated. Those require host/provider/adapter work in later phases. Interrupted external side effects are never replayed automatically.


- **Phase 3 tests:** 11 focused agent-runtime tests cover registered tool execution, deny-by-default permissions, separate confirmation gates, duplicate tool-call IDs, malformed JSON input, context bounds, cancellation, journal round-trip/interruption handling, duplicate tool registration, malformed tool output, and journal validation.
- **Phase 3 CI:** Rust CI and the dedicated workspace verification workflow both passed on commit `78532dc046f9634c2433b97e290e96b669969a1a`: formatting, all workspace tests, and Clippy with warnings denied. The dedicated run is [GitHub Actions run 49696070038](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49696070038).

**Phase 3 — COMPLETE (core harness).** Broad cross-module bug hunting remains reserved for Phase 9. Only implementation blockers are corrected before then.



## Phase 4–8 implementation log — 2026-12-16

- **Phase 4 — IMPLEMENTED AND RUNTIME-VERIFIED:** Blender 5.0.1 background integration round-trip, protocol tests, and artifact checks passed on GitHub Actions run 49700511760 (https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49700511760): added the bounded JSONL Blender background bridge, capability negotiation, mesh snapshot/create, affine world-transform write, render capture, project save, path/input limits, Rust host protocol crate, protocol schema, and a real Blender round-trip fixture. CPython protocol tests and the real Blender round-trip fixture passed. The fixture creates and snapshots a mesh, applies an affine transform, renders a PNG, saves a .blend file, and verifies both artifacts.
- **Phase 5 — IMPLEMENTED:** added axiom-spatial with explicit rooted coordinate-frame transforms, frame-aware point/vector conversion, supported constraint residual checks, explicit Unsupported results, relation/constraint impact traversal, and non-mutating translation counterfactual previews with an impact budget. Rust workspace tests, formatting, and Clippy passed on commit 32d90c48d3344b9d527f282b108b904a7a48b06f.
- **Phase 6 — IMPLEMENTED UI/desktop foundation; host integration pending:** added a Three.js scene viewport, synchronized selection, scene explorer, transform inspector, editable scene JSON, a safe script editor/export, deterministic local command console, revision history, and structural/transform diff. Added a Tauri 2 desktop shell and Linux build workflow. The console is not connected to a model provider or the Rust agent runtime; scripts are not executed; persistent scene save/load is wired through Tauri AppData; live Blender IPC is not yet wired into the UI. The Tauri native build and dependency-audit gate are still running in CI. Native build verification is pending.
- **Phase 7 — IMPLEMENTED core verification and first solver integration:** added axiom-verification for mesh/topology reports, tolerance-based scalar comparisons, raw-RGBA pixel diffs and repeatable timing summaries; added axiom-simulation backed by Rapier 3D with bounded fixed-step rigid-body simulation. Workspace tests passed on commit 9077464cf527d6b02e34c8f44e8cd7a2153e0f70; formatting and Clippy passed on that commit. Visual diff currently compares supplied RGBA buffers; it does not render or align scenes itself. Simulation is rigid-body only.
- **Phase 8 — IMPLEMENTATION ADDED; first release pending:** added the versioned axiom-adapter-sdk, a Godot 4 editor plugin using authenticated loopback JSONL, a sample project/scene, migration policy, Tauri desktop packaging, and a tagged cross-platform release workflow for Linux/Windows/macOS. SDK tests are part of workspace verification. The Godot plugin has not yet been run inside Godot, and the cross-platform release workflow has not yet produced a release. No release is claimed.

The above records distinguish code present in the repository from runtime integrations that still need an application installation or release runner. Phase 9 remains the dedicated comprehensive bug/security/performance audit.
