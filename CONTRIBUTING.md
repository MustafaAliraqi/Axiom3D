# Development guide

## Working principles
- Implement in roadmap order; do not build speculative subsystems ahead of dependencies.
- Keep interfaces small and domain-specific.
- A stub is not an implementation. Label planned and experimental functionality honestly.
- Never silently discard unsupported scene features during import/export.
- Keep units, coordinate frames, tolerances, and provenance explicit.
- Keep model-provider code outside deterministic core crates.
- Avoid broad refactors during a phase unless required to unblock it.

## Rust workspace
```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

## Change workflow
1. Identify the roadmap phase and acceptance criterion.
2. Implement the smallest coherent vertical slice.
3. Add focused tests for new behavior.
4. Document limitations and unsupported cases.
5. Update phase status only with concrete evidence.

## Reporting
Every progress report distinguishes implemented, tested (with exact command/result), not implemented, and blocked/dependent on external software.
