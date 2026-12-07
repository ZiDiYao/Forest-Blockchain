# Cross-component verification

Use crate-local tests for implemented invariants. Add shared world snapshots in
`fixtures/`, SDK/runtime compatibility cases in `compatibility/`, and multi-object
scenarios in `scenarios/` as those features are implemented.

This foundation does not claim end-to-end player-code, ownership, or networking
coverage. CI checks compilation, existing Rust tests, the trusted engine smoke
check, TypeScript contracts, and native graphics compilation.
