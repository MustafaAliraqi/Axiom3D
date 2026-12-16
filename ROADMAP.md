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

### Phase 9 — Final stabilization, gap closure and release
Perform systematic bug hunting and correction across serialization, geometry, agents, adapters, UI, security, performance, and recovery. Revisit every earlier phase as if gaps may remain: identify missing behavior, implement justified gaps, add regression tests, re-review the complete result, verify all target builds, and publish the first appropriately labeled prerelease only after the acceptance checks pass.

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

- **Phase 4 — IMPLEMENTED AND RUNTIME-VERIFIED:** Blender 5.0.1 background integration round-trip, protocol tests, and artifact checks passed on GitHub Actions run 49700511760 (https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49700511760): added the bounded JSONL Blender background bridge, capability negotiation, mesh snapshot/create, affine world-transform write, render capture, project save, path/input limits, Rust host protocol crate, protocol schema, and a real Blender round-trip fixture. CPython protocol tests and the real Blender round-trip fixture passed: mesh create/snapshot, affine transform, PNG render, .blend save, and artifact verification.
- **Phase 5 — IMPLEMENTED:** added axiom-spatial with explicit rooted coordinate-frame transforms, frame-aware point/vector conversion, supported constraint residual checks, explicit Unsupported results, relation/constraint impact traversal, and non-mutating translation counterfactual previews with an impact budget. Rust workspace tests, formatting, and Clippy passed on commit 32d90c48d3344b9d527f282b108b904a7a48b06f.
- **Phase 6 — UI/desktop foundation implemented; integration incomplete:** the Three.js viewport, scene explorer, selection, transform inspector, scene JSON editor, script export, deterministic local command console, revision history/diff, and Tauri 2 shell are present. The IDE is connected to the Blender JSONL host bridge through a persistent Tauri-managed background process: it negotiates capabilities, reads scene snapshots and sends the selected preview primitive with an explicit Y-up to Z-up mapping. The protocol/process round-trip passed in [run 49705912162](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49705912162), and the Tauri build containing the host commands passed in [run 49705532273](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49705532273). The IDE's **Ask Agent** path is connected to `axiom-agent-runtime` and an environment-configured OpenAI-compatible provider. Agent tool calls stage edits in the preview-scene JSON; after the final scene is validated, the UI submits the resulting scene through the revision-checked canonical transaction command. This is a single commit per completed agent response, not a transaction per intermediate tool call. The initial allow-listed tools inspect the preview scene and add or move cube/sphere/plane preview primitives. The separate local command console remains deterministic and is not an LLM agent; scripts are editable/exportable but not executed. Tauri save/load still persists one `project.axiom.json` preview-scene file in AppData; it does not yet persist the full project manifest, arbitrary assets, semantic relations, constraints or all hybrid representations. Blender synchronization remains explicit, selected-primitive and one-way. Phase 6 remains open for complete authoritative hybrid-scene editing, multi-file asset/project persistence, bidirectional application synchronization, richer agent tools and packaged desktop UI verification.
- **Phase 7 — IMPLEMENTED core verification and first solver integration:** added axiom-verification for mesh/topology reports, tolerance-based scalar comparisons, raw-RGBA pixel diffs and repeatable timing summaries; added axiom-simulation backed by Rapier 3D with bounded fixed-step rigid-body simulation. Workspace tests, formatting, and Clippy passed on commit 32d90c48d3344b9d527f282b108b904a7a48b06f. Visual diff currently compares supplied RGBA buffers; it does not render or align scenes itself. Simulation is rigid-body only.
- **Phase 8 — SDK and packaging workflow implemented; validation/release pending:** the versioned axiom-adapter-sdk, authenticated loopback Godot 4 editor plugin, sample project/scene, migration policy, Tauri packaging, and tagged Linux/Windows/macOS release workflow are present. SDK tests run with workspace verification. The expanded Godot 4.4.1 headless editor runtime test passed on 2026-12-16 in [run 49709749354](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49709749354). It verifies plugin startup, authenticated loopback, fragmented JSONL requests, capabilities, scene snapshot, transform write and read-back, invalid mesh-index rejection, triangle-mesh creation and snapshot visibility, PackedScene save and saved-content verification, incorrect-token rejection, and operation allow-list enforcement. It does not yet establish multi-client concurrency, lifecycle stress, arbitrary packet-boundary fuzzing or complete Axiom semantic round-trip. The first all-platform package matrix passed in [run 49706208468](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49706208468), producing Axiom3D-windows, Axiom3D-macos and Axiom3D-linux artifacts. That run predates the Ask Agent provider integration, so the latest source must pass the matrix again before release. The release workflow was also corrected so one publisher job attaches installer assets only after all three platform builds succeed. No published release is claimed until a v* tag triggers and completes that job.

The above records distinguish code present in the repository from runtime integrations that still need an application installation or release runner. Phase 9 is now in progress: the first confirmed findings and fixes are recorded below; the full security, data-integrity, regression and performance audit is not complete until all required checks pass.


## Verification correction — 2026-12-16

The earlier Phase 6 paragraph incorrectly said the Tauri build and npm audit were still running. They completed successfully on commit 29ec11a14ec03a65b9aff6c63220fd44f27b8fa0, workflow run [49700898979](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49700898979). This verifies the Linux desktop build at that commit only; it does not verify Windows/macOS packaging or the missing agent/Blender UI integrations.

The Blender runtime round-trip is verified on the current main history: workflow run [49701096525](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49701096525) completed successfully for commit a63ab8d6a7c63fa06357a762cc95841c3cf0ea52. It creates/snapshots a mesh, applies an affine transform, captures a PNG render, saves a .blend project and archives the outputs. The Blender adapter documentation was corrected to reflect this.

At the same main commit, Rust CI run [49701096725](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49701096725) and dedicated workspace verification run [49701096592](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49701096592) completed successfully.

**Historical status note:** this earlier checkpoint is superseded. Phase 9 is now active and includes the remaining integration-gap review, cross-platform validation and release preparation.


Godot runtime evidence: [Godot 4 Runtime Verification run 49705005816](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49705005816) passed on commit 81228645767210595e3bcaabb7215a7515d8ae9e.


Blender desktop-host evidence: the persistent stdio bridge test passed in [run 49705912162](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49705912162); the Tauri build containing the embedded bridge host passed in [run 49705532273](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49705532273). The real IDE screenshots are committed under docs/screenshots/ and are generated by the [IDE Screenshot Capture workflow](https://github.com/MustafaAliraqi/Axiom3D/actions/workflows/screenshots.yml).


Desktop release process and current artifact evidence: [docs/release.md](docs/release.md), [cross-platform build run 49706208468](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49706208468).


## Phase 9 regression and release hardening — 2026-12-16

- **Godot lifecycle regression added and merged:** PR [#1](https://github.com/MustafaAliraqi/Axiom3D/pull/1), merge commit [0a13b97](https://github.com/MustafaAliraqi/Axiom3D/commit/0a13b97d7c7ee689b34cc4e2f543fc6e9dc8776e). The Godot 4.4.1 runtime test now performs three sequential disconnect/reconnect cycles against the same editor process. The updated Godot runtime workflow passed in [run 49821566115](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49821566115). Rust CI also passed on that main commit in [run 49821565923](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49821565923), including formatting, workspace tests, Clippy with warnings denied and Windows workspace tests.
- **Agent tool regression coverage added (pending CI):** tests exercise add → move → inspect on one staged scene and verify malformed/non-finite vectors and zero scale are rejected without partial mutation. These tests are part of the current Phase 9 change branch; do not count them as passed until the PR workflow completes.
- **Release workflow trigger gap corrected (pending CI):** the desktop matrix now watches Godot integration, workspace crates, tests, Cargo manifests/lockfile and release documentation in addition to the desktop host. This ensures relevant non-IDE source changes can trigger a fresh Linux/Windows/macOS package build. The release matrix itself has not yet been run on the current candidate.
- **Documentation corrected:** README and Godot adapter docs now distinguish sequential reconnect verification from still-unverified concurrent clients, packet-boundary fuzzing and full semantic round-trip. Release notes retain the alpha limitations.
- **Remaining Phase 9 acceptance gates:** review and merge the current regression/docs PR only after CI passes; run the latest desktop release matrix on Linux, Windows and macOS; inspect all produced installer artifacts; confirm no missing release assets; then publish v0.1.0-alpha.1 through the existing single-publisher workflow. Do not create the release tag before the candidate matrix is green.

**Phase 9 status: IN PROGRESS.** The successful Godot and Rust runs above are confirmed. The new agent tests, latest desktop package matrix, complete packaged UI smoke test and release publication remain unverified.
