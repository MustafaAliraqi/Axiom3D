# Spatial intelligence core — Phase 5

The axiom-spatial crate implements deterministic spatial services over the canonical
scene model. It is not an automatic constraint solver.

## Coordinate frames

FrameGraph is an explicit rooted tree. Each child stores a finite affine
child-to-parent matrix. Point and vector conversions compose frame transforms and
invert the destination transform. Missing frames, singular transforms and cycles
are errors; no implicit unit or handedness conversion is performed.

SpatialContext maps scene nodes to coordinate frames. Nodes without an explicit
mapping are interpreted in the declared world frame.

## Constraint evaluation

The evaluator reports Satisfied, Violated or Unsupported with a numeric residual
where implemented. Implemented checks: distance, coincidence, three-point angle,
parallel axes, perpendicular axes and one-node axis alignment. Axis checks use the
node's local X axis transformed through its quaternion and frame.

FixedTransform, Custom and unsupported participant layouts are explicitly marked
Unsupported. An unsupported constraint is never reported as satisfied. The
evaluator does not solve driving constraints or move geometry to satisfy them.

## Impact analysis and previews

Impact analysis traverses scene relations and shared constraint participants and
records the reasons for affected nodes. Representation dependency metadata is
reported for the changed node; the current scene schema does not express
cross-node representation dependencies.

A counterfactual translation preview clones the scene, applies a translation to
the clone, and compares constraint reports before/after. It enforces an affected
node budget and never mutates the source scene. It is a preview, not a solver or
a prediction of collision/physics behavior.

## Verification boundary

Unit tests cover nested-frame conversion, distance checks, unsupported constraints,
impact traversal, preview immutability and impact budgets. This crate does not
implement collision detection, global optimization, rigid-body simulation,
B-Rep constraints or proof-grade geometric guarantees.
