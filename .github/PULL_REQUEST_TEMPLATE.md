## Summary
<!-- Briefly describe what this PR changes and why. -->

Closes #

## Type of Change
- [ ] New smart contract feature
- [ ] Bug fix
- [ ] Security / math / TTL hardening
- [ ] Tests / fuzzing / invariant coverage
- [ ] Documentation / scripts / tooling

## Checklist
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace` passes (including new tests for edge cases)
- [ ] `stellar contract build` compiles cleanly for `wasm32v1-none`
- [ ] All financial arithmetic uses checked math (`checked_*`)
- [ ] All new auth-sensitive entrypoints call `require_auth()`
- [ ] All new persistent/instance storage writes extend TTL appropriately
- [ ] Relevant documentation (`README.md` / `docs/`) updated if interfaces changed

## Test Plan
<!-- Paste test command output or describe the test cases added/verified. -->
