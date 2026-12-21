# Soroban Stream Vault

[![CI](https://github.com/stellar-dove-labs/soroban-stream-vault/actions/workflows/ci.yml/badge.svg)](https://github.com/stellar-dove-labs/soroban-stream-vault/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Modular **Stellar Soroban** smart contracts for **programmable SEP-41 token payment streaming**, **cliff vesting**, and **O(1) multi-recipient revenue splits**—built by [Stellar Dove Labs](https://github.com/stellar-dove-labs).

Designed for real-world USDC/XLM payroll, DAO contributor grants, treasury vesting, and automated protocol revenue sharing on Stellar.

---

## Contracts in This Workspace

| Contract | Path | Description |
|---|---|---|
| **`stream-vault`** | [`contracts/stream-vault`](contracts/stream-vault) | Linear SEP-41 token payment streaming with cliff periods, partial/full withdrawals, sender top-ups, pause/resume accrual freezing, fair early cancellation, and admin circuit-breaker pause. |
| **`revenue-splitter`** | [`contracts/revenue-splitter`](contracts/revenue-splitter) | Pull-based multi-recipient revenue splitter using basis points (`10,000 bps = 100%`), O(1) deposits, multi-deposit solvency accounting, and self-service recipient address rotation. |

---

## Key Features & Security Design

- **SEP-41 Native Compatibility:** Works seamlessly with Stellar Asset Contracts (USDC, wrapped XLM, and any custom Soroban token).
- **Pause-Safe Vesting Math:** Pausing a cancelable stream freezes accrual accurately; resuming shifts active elapsed time without losing or jumping a single stroop.
- **Zero-Dust Conservation Invariant:** On cancellation, `withdrawn + recipient_payout + sender_refund == total_amount` always holds.
- **Checks-Effects-Interactions (CEI):** Internal state is persisted before every external `TokenClient::transfer` invocation.
- **Explicit State Archival TTLs:** Instance and persistent storage entries automatically extend TTL on reads and writes.
- **Typed Protocol Interface:** Built with modern `soroban-sdk` v25 `#[contractevent]`, `#[contracterror]`, and `#[contracttype]` macros for clean client SDK generation.

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the full state machine, math formulas, and storage layout.

---

## Quickstart

### Prerequisites
- **Rust 1.84+** with `wasm32v1-none` target:
  ```bash
  rustup target add wasm32v1-none
  ```
- **Stellar CLI**:
  ```bash
  curl -fsSL https://github.com/stellar/stellar-cli/raw/main/install.sh | sh
  ```

### Build, Lint & Test
```bash
# Run formatting and Clippy checks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Run all unit & integration tests
cargo test --workspace

# Compile optimized Soroban WASM artifacts (wasm32v1-none)
stellar contract build
```

Compiled WASM binaries will be generated at:
- `target/wasm32v1-none/release/stream_vault.wasm`
- `target/wasm32v1-none/release/revenue_splitter.wasm`

### Live Stellar Testnet Deployments

Both contracts are deployed and verified on Stellar Testnet:

| Contract | Testnet Contract ID | WASM Hash | Explorer |
|---|---|---|---|
| **`stream-vault`** | `CDAHKYZJN6N62JRA44V3ARI3CUL4236QM2HRHISOFS5QBLRWMHW3WYST` | `4aba48438bd35d9c0459b208b3b523b4e29ef99ebe5c0dfb35ba2b335da11ac6` | [View on Stellar Lab](https://lab.stellar.org/r/testnet/contract/CDAHKYZJN6N62JRA44V3ARI3CUL4236QM2HRHISOFS5QBLRWMHW3WYST) |
| **`revenue-splitter`** | `CATBD6YESL3R2RS2M35B7O5MHN2BNARR3WU2XNXXJNE2FMVRC25F6ZPZ` | `c71d0be272365c73ed63ff306d970e60bbda780677536696bae70ccf4a8ab27b` | [View on Stellar Lab](https://lab.stellar.org/r/testnet/contract/CATBD6YESL3R2RS2M35B7O5MHN2BNARR3WU2XNXXJNE2FMVRC25F6ZPZ) |

Deploy your own instance to Stellar Testnet:
```bash
chmod +x scripts/deploy_testnet.sh
./scripts/deploy_testnet.sh
```

---

## Contributing & Drips Wave

We actively welcome open-source contributors, including builders participating in the **Stellar Wave Program on Drips Wave** ([drips.network/wave](https://www.drips.network/wave))!

- Read [`CONTRIBUTING.md`](CONTRIBUTING.md) for local setup, coding standards, and PR review criteria.
- Review [`SECURITY.md`](SECURITY.md) for security invariants and vulnerability reporting.
- Browse open issues labeled by complexity (**Trivial**, **Medium**, **High**) to get started.

---

## License

Licensed under the [MIT License](LICENSE).
