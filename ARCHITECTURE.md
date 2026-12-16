# Axiom3D architecture

## System boundary
Axiom3D is an agentic engineering environment around external 3D applications and specialized geometry/simulation systems. It is not initially a replacement renderer, CAD kernel, game engine, or universal physics solver.

## Layers
1. **Experience:** chat, code editor, viewport, scene explorer, inspector, timeline, history, diffs.
2. **Agent harness:** provider abstraction, context, planning, tool routing, permissions, execution, cancellation, trace, recovery.
3. **Spatial intelligence:** semantic interpretation, coordinate frames, spatial relations, constraints, impact analysis, geometry planning.
4. **Universal scene model:** stable identity, semantic nodes, relationships, transforms, constraints, representation registry, provenance.
5. **Geometry systems:** mesh, B-Rep, parametric, SDF, CSG, point clouds, volumes; each retains its domain semantics.
6. **Simulation systems:** rigid body, fluids, structural mechanics, lighting, materials, animation. These are pluggable solvers, not one universal solver.
7. **Execution and verification:** transactions, build/render jobs, geometric checks, numerical checks, visual comparisons, reports.
8. **Adapters:** Blender first; later Unreal, Unity, Godot, and CAD/VFX tools through versioned capabilities.
9. **Infrastructure:** project storage, asset references, cache, workers, logs, artifacts.
10. **External compute:** LLMs, vision models, GPU workers, remote services, and MCP-compatible tools.

## Canonical scene model
The canonical model stores scene identity and meaning, not one universal geometry payload. A scene node may contain a stable ID, semantic kind, local transform, coordinate-frame reference, typed relationships, constraints, parameters, representation records, and provenance/revision metadata.

A representation record identifies:
- representation kind and schema version;
- owning system and source-of-truth status;
- storage/asset reference;
- source revision and dependency revisions;
- units, coordinate frame, and tolerance metadata;
- conversion lineage and known information loss;
- validity state: current, stale, invalid, or unavailable.

Derived representations are invalidated when dependencies change. They are regenerated lazily or by an explicit job. An approximation must never silently overwrite an authoritative representation.

## Hybrid policy
Hybrid does not mean eagerly storing every object in every representation. It means multiple representations may coexist when needed. Initial families: polygon mesh, B-Rep, parametric feature history, CSG, SDF/implicit fields, point clouds, volumes, skeletons, and procedural graphs.

Conversions are explicit and declare input/output kinds, units, coordinate frames, tolerance, approximation class, and provenance. A conversion may be unsupported or lossy.

## Agent execution
1. Inspect project and relevant scene context.
2. Translate intent into explicit goals and constraints.
3. Produce a bounded plan.
4. Request tools through capability-checked interfaces.
5. Execute edits inside a transaction or isolated job.
6. Collect structured outputs and visual artifacts.
7. Run the required verification level.
8. Present a diff and evidence.
9. Commit only under the configured approval policy.

A model response is not proof of execution. Tool results and artifact state are authoritative.

## Verification claims
- **Formal:** proof of a precisely stated property under explicit assumptions.
- **Numerical:** bounded error, uncertainty, or convergence evidence.
- **Geometric:** topology, dimensions, intersections, clearances, and constraint checks.
- **Simulation:** solver-specific stability and physical-model checks.
- **Perceptual:** visual similarity, image quality, or human/model assessment.

Success at one level must not be represented as success at another.

## Adapter contract
Adapters declare application/version support, read/write capabilities, scene features and representations, unit/frame mapping, loss behavior, execution/cancellation semantics, and artifact/error reporting. The core must not assume all adapters can round-trip all features.

## Security
External tools and scripts are untrusted by default. Execution must be permission-scoped and isolated where feasible. Project paths, network access, destructive operations, and secrets require explicit policies.

## Initial implementation choices
Rust workspace for core contracts and deterministic systems; TypeScript for UI; desktop shell selected before UI integration; Blender as first application adapter; provider-neutral AI interfaces. Core project and geometry operations must work without a hosted LLM.
