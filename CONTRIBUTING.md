# Contributing to `soroban-stream-vault`

Thank you for your interest in contributing to **Soroban Stream Vault**, maintained by **Stellar Dove Labs**! We welcome open-source contributors, including participants in the **Drips Wave (Stellar Wave Program)**.

## Getting Started

### Prerequisites
- **Rust 1.84+** (`rustup`) with the Soroban WASM target:
  ```bash
  rustup target add wasm32v1-none
  ```
- **Stellar CLI** (`stellar-cli`):
  ```bash
  curl -fsSL https://github.com/stellar/stellar-cli/raw/main/install.sh | sh
  ```

### Local Development Workflow
1. Fork the repository under your GitHub account and clone your fork.
2. Create a focused branch from `main`:
   ```bash
   git checkout -b feat/your-issue-slug
   ```
3. Run formatting, linting, unit tests, and the WASM build before opening a PR:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   stellar contract build
   ```

## Working on Drips Wave Issues
- **Apply before coding:** If an issue is part of an active Stellar Wave, apply through Drips Wave and wait to be assigned so multiple contributors do not duplicate work.
- **Meet every acceptance criterion:** Check every box in the issue description, including edge-case tests and event/error verification.
- **No `unsafe` or unchecked arithmetic:** All financial math (`i128` amounts, timestamps, basis points) must use checked arithmetic (`checked_add`, `checked_sub`, `checked_mul`, `checked_div`) and return explicit `#[contracterror]` variants.
- **Storage TTL hygiene:** Any new persistent or instance storage writes must extend TTL using the contract's shared TTL constants.
- **Keep PRs focused:** One PR per issue. Reference `Closes #<issue-number>` in your PR description.

## Code Review Standards
Maintainers review PRs daily during active Waves. PRs are evaluated on:
1. Correctness and adherence to Soroban security best practices (`require_auth`, reentrancy/CEI ordering, overflow safety).
2. Deterministic unit and integration test coverage.
3. Clean, idiomatic `no_std` Rust with passing CI checks.
