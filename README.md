# Axiom3D

**An AI-native 3D engineering environment.**

Axiom3D is an agentic development environment for procedural modeling, game development, CAD, animation, VFX, and simulation. It combines a provider-neutral AI harness with a visual IDE, viewport, scene intelligence, hybrid geometry representations, and explicit verification.

Axiom3D is not a text-to-3D generator and does not attempt to replace every 3D application with one monolithic engine. Its core provides shared project, scene, identity, relationship, constraint, transaction, and verification concepts. Domain-specific geometry and execution remain in specialized systems connected through adapters.

## Status

The repository has completed **Phases 0–3**. Phases 4–8 now have substantial implementations in the repository; their remaining runtime and release verification is tracked in the [live roadmap](ROADMAP.md). A directory, interface, or design document does not mean a subsystem is implemented.

- [Roadmap](ROADMAP.md)
- [Blender adapter](integrations/blender/README.md)
- [Spatial intelligence](docs/spatial-intelligence.md)
- [IDE frontend](apps/ide/README.md)
- [Verification and simulation](docs/verification-and-simulation.md)
- [Adapter SDK](docs/adapter-sdk.md)
- [Godot adapter](integrations/godot/README.md)
- [Architecture](ARCHITECTURE.md)
- [Development guide](CONTRIBUTING.md)
- [Architecture decisions](docs/decisions/)

## Principles

1. The scene model is not a mesh.
2. Representations have explicit ownership, provenance, validity, and conversion semantics.
3. AI orchestrates work; deterministic systems own geometric truth.
4. Adapters preserve domain semantics and report unsupported/lossy features.
5. Edits are inspectable, scoped, reversible, and attributable.
6. Formal, numerical, geometric, simulation, and perceptual verification make different claims.
7. Core project and geometry operations do not require an LLM provider.

## Initial stack

- Rust workspace for core contracts and deterministic systems.
- TypeScript UI with a desktop shell.
- Blender as the first real application adapter.
- Provider-neutral agent runtime with bounded tool orchestration, explicit permissions, cancellation, and an exportable execution journal.

These are implementation choices, not claims that integrations are already complete.

## License

MIT. See [LICENSE](LICENSE).
