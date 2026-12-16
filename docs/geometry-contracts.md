# Geometry contracts (Phase 2)

## Scope

The geometry crate provides deterministic, dependency-light value types and the first concrete polygon-mesh path. It is not a CAD kernel and does not implement B-Rep, parametric feature solving, SDF/CSG evaluation, point-cloud processing, or a renderer.

## Numeric policy

- Coordinates and calculations use IEEE-754 `f64`.
- Every tolerance has separate absolute and relative components; both must be finite and non-negative.
- A comparison threshold is `absolute + relative * max(|a|, |b|)`.
- Units are explicit through `LinearUnit`; conversion is performed through meters.
- Coordinate-frame identifiers are explicit metadata. This phase does not infer frame transforms or silently reinterpret coordinates.
- `Transform3` accepts finite affine 4x4 matrices only and rejects singular linear parts. Projective transforms are outside this geometry contract.

## Mesh contract

A mesh is indexed triangles over a vertex array. The validator reports:
- empty vertex/face arrays;
- non-finite vertices;
- out-of-range indices and repeated indices;
- near-zero-area triangles;
- boundary edges, edges shared by more than two faces, and adjacent faces with matching edge direction.

Boundary edges and winding inconsistencies are warnings because open surfaces can be intentional. Non-manifold edges and invalid indices are errors. The validator does not claim self-intersection detection, geometric watertightness under all tolerance models, or proof of a valid solid.

Available deterministic operations include bounds, triangle access, surface area, signed volume, affine transformation, and mesh concatenation. Reflection transforms reverse triangle winding so the signed orientation is preserved.

## Conversion provenance

A conversion declaration records source/target representation kinds, approximation class, topology/parameter preservation claims, optional tolerance, units, coordinate frames, source/output revisions, tool identity, and explicit information-loss notes.

Metadata validation checks completeness and internal consistency; it does not execute a conversion or independently prove the declared approximation bound. A conversion backend must provide that evidence.

## Phase 2 exit boundary

The implemented path is geometry contracts + triangle mesh + validation + conversion metadata. Other representation families remain registered in the scene model but are not advertised as operational geometry kernels.
