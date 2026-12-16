# Axiom3D

**An AI-native 3D engineering environment.**

Axiom3D is an agentic development environment for game development, 3D modeling, CAD, animation, VFX and simulation. It combines a provider-neutral agent runtime with a visual IDE, hybrid scene representations, spatial intelligence, application adapters and explicit verification.

It is not a text-to-3D generator or a monolithic replacement for Blender, Godot, Unreal, Unity or CAD systems. Axiom3D coordinates specialist tools while keeping scene identity, geometry, constraints, provenance and validation explicit.

## Current implementation status

The core foundations (Phases 0–5) are implemented. Phase 6 has a working desktop/UI foundation, a persistent Blender background-session bridge, and an Ask Agent path connected to the provider-neutral runtime through a configurable OpenAI-compatible endpoint. Preview edits, agent changes and history restores are committed through the canonical scene model and revision-checked transaction layer. The current IDE still operates on bounded preview primitives rather than the complete hybrid geometry/asset model. Phase 7 has core geometric/visual verification and a bounded rigid-body simulation integration. Phase 8 has an adapter SDK and a Godot plugin with an expanded Godot 4.4.1 runtime test. Cross-platform packaging is being re-verified against the stabilized source before the first prerelease. Phase 9 is active and covers the final gap review, regression audit and release readiness.

See the [implementation roadmap](ROADMAP.md) for phase exit boundaries and verified CI evidence. Do not interpret a UI control or adapter interface as proof that an external application or model provider is connected.

## Interface preview

These screenshots are captured from the running IDE frontend in CI, not hand-drawn mockups.

![Axiom3D IDE overview](docs/screenshots/ide-overview.png)

![Axiom3D scene inspector](docs/screenshots/ide-inspector.png)

![Axiom3D revision history and visual diff](docs/screenshots/ide-history.png)

## What the repository currently provides

- **Scene foundation:** stable node identity, semantic relationships, typed constraints, representation registry, dependency validation/invalidation and revision-checked transactions.
- **Geometry foundation:** vectors, points, units, affine transforms, bounds, rays, triangle meshes, topology diagnostics, tolerance policies and conversion provenance.
- **Agent runtime core:** provider-neutral model contract, deterministic tool registry, deny-by-default permissions, separate confirmation grants, bounded execution, cancellation and execution journal. No production model provider is bundled.
- **Blender adapter:** bounded JSONL bridge for capability negotiation, mesh snapshot/create, world-transform write, render capture and project save. A real Blender round-trip fixture is exercised in CI.
- **Spatial intelligence:** coordinate-frame graph, frame-aware conversions, supported constraint evaluation, impact traversal and bounded non-mutating counterfactual previews.
- **IDE:** Three.js viewport, scene explorer, selection, transform inspector, scene JSON editor, script export, local deterministic scene commands, revision history/diff, Tauri desktop shell and a persistent Blender bridge for selected primitive sync. The local command console is not an LLM agent.
- **Verification and simulation:** mesh/topology reports, tolerance comparisons, RGBA pixel diff, timing summaries and bounded Rapier rigid-body simulation.
- **Adapter SDK and Godot bridge:** versioned SDK contracts and an authenticated loopback Godot 4 editor plugin. The expanded Godot 4.4.1 editor runtime test passed: plugin startup, authenticated loopback, fragmented JSONL request handling, scene snapshot, transform write/read-back, triangle-mesh creation, PackedScene save, invalid requests and three sequential disconnect/reconnect cycles were exercised. Multi-client concurrency, arbitrary packet-boundary fuzzing and full semantic round-trip remain unverified.

## Architecture and development

- [Architecture](ARCHITECTURE.md)
- [Roadmap and verified status](ROADMAP.md)
- [Agent Harness contract](docs/agent-harness.md)
- [Blender adapter](integrations/blender/README.md)
- [Spatial intelligence](docs/spatial-intelligence.md)
- [IDE](apps/ide/README.md)
- [Verification and simulation](docs/verification-and-simulation.md)
- [Adapter SDK](docs/adapter-sdk.md)
- [Godot adapter](integrations/godot/README.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Desktop release process](docs/release.md)

## Verification

- [Rust workspace CI](https://github.com/MustafaAliraqi/Axiom3D/actions/workflows/ci.yml)
- [IDE desktop build and screenshot capture](https://github.com/MustafaAliraqi/Axiom3D/actions/workflows/ide.yml)
- [Blender runtime round-trip](https://github.com/MustafaAliraqi/Axiom3D/actions/workflows/phase4-blender.yml)
- [Desktop release workflow](https://github.com/MustafaAliraqi/Axiom3D/actions/workflows/desktop-release.yml)
- [Cross-platform package build run 49706208468](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49706208468)

## License

MIT. See [LICENSE](LICENSE).
