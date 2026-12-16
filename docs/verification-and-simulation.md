# Verification and simulation — Phase 7

## Geometric reports

axiom-verification::verify_mesh runs the existing mesh validator and packages
topology counts, surface area, signed volume and validation issues. Boundary
edges remain diagnostics rather than automatic errors because open surfaces may
be intentional. A report is only as strong as the underlying triangle-mesh
validator; it does not prove absence of self-intersections or solid validity.

## Numerical reports

compare_scalar uses the explicit bound:
absolute_error <= absolute_tolerance + relative_tolerance * max(|expected|, |actual|).
Non-finite inputs and negative tolerances are rejected.

## Visual reports

compare_rgba compares equal-sized raw RGBA buffers and reports changed pixel
fraction, mean absolute channel error, root-mean-square channel error and maximum
channel error. It does not decode image files, align cameras, or perform perceptual
similarity. The caller must supply images rendered with matching dimensions,
camera, color management and sampling settings.

## Simulation integration

axiom-simulation wraps Rapier 3D with a fixed timestep, bounded total step budget,
explicit gravity, box rigid bodies and structured final-state reports. It rejects
invalid configurations, body dimensions, duplicate IDs and step-budget overruns.
It is the first rigid-body integration, not a universal physics system.

The current wrapper does not yet import/export canonical scene nodes, solve CAD
constraints, simulate fluids/soft bodies/structures, or claim deterministic
bit-identical results across platforms and Rapier versions. A report records
actual final states; callers must persist the exact configuration and solver
version for reproducibility.

## Benchmark harness

The benchmark helper performs warmups, records per-iteration wall-clock durations,
and reports median, p95, min, max and operations per second. Results are
environment-dependent performance observations, not correctness proofs or
cross-machine comparisons. Benchmarks should record hardware, compiler, build
profile, input sizes and solver settings alongside the report.
