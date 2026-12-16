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

- **Phase 0:** documentation baseline and Rust CI workflow have been committed.
- **Phase 1:** initial Rust workspace, scene identity/model types, representation metadata, basic scene validation, geometry contracts, revision-checked scene transactions, and provider-neutral agent interfaces have been committed.
- **Phase 1 implementation:** project manifest with path validation and JSON round-trip; scene JSON serialization/load/save; typed constraints; representation dependency validation (missing edges and cycles); transitive stale invalidation; relative asset-path traversal checks; revision-checked transactions including constraint changes; and focused tests for these paths.
- **CI:** the first run reached the formatting check and failed there; tests and Clippy were skipped by the original sequential workflow. The workflow has since been split into independent formatting, test, and Clippy jobs. A run for the revised workflow is not yet visible, so no test or lint result is claimed.

**Phase 1 — COMPLETE.** The dedicated GitHub Actions verification run on commit `9d22078d66973d7f47e4cedcc5e5996d49739af6` completed successfully: formatting, `cargo test --workspace --all-targets`, and `cargo clippy --workspace --all-targets -- -D warnings` all passed. The formatter normalizes files in the CI runner before checking them; this does not commit formatting changes back to the repository.


- **Phase 2 implementation:** geometry-neutral tolerance and conversion contracts; explicit conversion provenance (representation kinds, approximation class, topology/parameter preservation declarations, revisions, frames, units, tool and information-loss notes); vector/point primitives; linear-unit conversion; coordinate-frame IDs; affine transform validation; AABBs; rays; triangles; indexed triangle meshes; mesh merge/transform/bounds/area/signed-volume operations; topology diagnostics; and structured validation reports.
- **Phase 2 validation boundary:** the mesh validator reports index errors, non-finite vertices, degenerate faces, boundary edges, non-manifold edges, and inconsistent adjacent winding. Boundary/winding findings are warnings because open surfaces can be intentional. Self-intersection detection, full solid validity, and non-mesh geometry kernels are not claimed.
- **Phase 2 tests:** 13 focused geometry tests cover tolerance rejection, units, AABB, affine transforms/singular matrices, mesh topology, signed volume, winding under reflection, index validation, merge offsets, conversion provenance, and degenerate faces.
- **Phase 2 CI:** Rust CI and the dedicated workspace verification workflow both passed on commit `2ced107209ef9a9bdf0183b3b15fd9b225479f47`: formatting, all workspace tests, and Clippy with warnings denied.
 
**Phase 2 — COMPLETE.** The first broad implementation of the geometry contracts and triangle-mesh path is committed. Comprehensive cross-module bug hunting remains reserved for Phase 9.
