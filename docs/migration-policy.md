# Project and adapter migration policy

Axiom project manifests and scenes carry explicit format/schema versions. Readers
must reject unknown future major versions and must never silently discard fields.
A migration must be a deterministic, separately tested transformation from one
declared schema version to another.

## Current policy

- Project manifest format: axiom3d-project, version 1.
- Scene schema version: 1.
- No automatic migration is currently implemented.
- Preserve the original file before running any future migration.
- Emit a migration report listing source version, target version, changed fields,
  unsupported data and any lossy conversion.
- Never rewrite authoritative representation data through an approximate
  conversion without explicit user approval.

Adapter SDK compatibility is governed by its own major/minor/patch version and
capability negotiation. Application versions are independent and must be reported
by the adapter at runtime.
