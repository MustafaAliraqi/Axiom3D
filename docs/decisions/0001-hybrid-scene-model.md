# ADR 0001: Hybrid scene model with representation registry

- Status: Accepted
- Date: 2026-12-16

## Context
Axiom3D targets procedural modeling, game development, CAD, animation, VFX, and simulation. These domains use different geometric representations and cannot safely be reduced to one universal mesh format.

## Decision
The canonical scene model owns stable identity, semantic node kinds, transforms, relationships, constraints, and references to representations. Geometry payloads remain owned by specialized systems. A representation record tracks kind, schema version, asset location, authority, source revision, validity, units, coordinate frame, tolerance, and derivation lineage.

Hybrid means multiple representations may coexist when needed; it does not mean eagerly generating or synchronizing every representation.

## Consequences
- Conversion is explicit and declares approximation and information loss.
- Derived data can become stale and is invalidated through dependencies.
- A representation is not authoritative merely because it is available.
- Adapters may report unsupported or lossy features instead of silently discarding them.
