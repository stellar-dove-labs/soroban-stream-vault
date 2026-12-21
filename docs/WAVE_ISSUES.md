# Curated 63-Issue Roadmap for Drips Wave (Stellar Wave Program)

This backlog contains **63 distinct, well-scoped engineering issues** for `stellar-dove-labs/soroban-stream-vault` across 9 tracks (20 Trivial / 32 Medium / 11 High).

> **Maintainer Tip for Drips Wave:** Publish this backlog on GitHub to showcase a real multi-month roadmap, leave all issues **unassigned**, and tag **10–15 non-conflicting issues per monthly Wave sprint** in **Maintainers → Issues** so contributors do not collide on the same files during a 7-day Wave.

---

## Track 1: `stream-vault` Core Streaming & Vesting Features

### 1. `[feat]: Add view helper stream_progress_bps to stream-vault`
- **Complexity:** Trivial (100 pts)
- **Labels:** `enhancement`, `good first issue`, `stream-vault`
- **Scope:** Add a read-only entrypoint `stream_progress_bps(env, stream_id) -> Result<u32, StreamVaultError>` returning current vesting progress in basis points (`0..=10_000`) using checked math.
- **Acceptance Criteria:**
  - Returns `0` before cliff, `5_000` at 50% active elapsed time, and `10_000` at/after completion.
  - Correctly accounts for paused intervals via `math::compute_vested_amount`.
  - Unit tests cover pre-cliff, midpoint, paused, and completed states.

### 2. `[feat]: Implement batch_withdraw for recipients across multiple streams`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `stream-vault`
- **Scope:** Add `batch_withdraw(env, recipient, stream_ids: Vec<u64>) -> Result<Vec<i128>, StreamVaultError>` in `contracts/stream-vault/src/lib.rs` so a recipient can withdraw all available funds across up to 10 streams in a single transaction.
- **Acceptance Criteria:**
  - Enforces `MAX_BATCH_SIZE = 10` to bound Soroban ledger footprint.
  - Verifies `recipient.require_auth()` once and ensures every stream in the batch belongs to `recipient`.
  - Preserves CEI ordering and emits `StreamWithdrawn` per withdrawn stream.
  - Unit tests cover multi-stream claims, unauthorized stream rejection, and batch-size overflow.

### 3. `[feat]: Add opt-in recipient transferability (transfer_stream_recipient)`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `stream-vault`
- **Scope:** Add an opt-in `transferable: bool` field to `Stream` and implement `transfer_stream_recipient(env, stream_id, new_recipient)` so recipients can reassign payout rights when enabled at creation.
- **Acceptance Criteria:**
  - Rejects transfer if `transferable == false`, stream is `Canceled`/`Completed`, or `new_recipient == sender`.
  - Updates `RecipientStreams` persistent indexes cleanly for both old and new recipients.
  - Emits a structured `StreamRecipientTransferred` event.
  - Unit tests cover allowed transfers, blocked transfers, and post-transfer withdrawal auth.

### 4. `[feat]: Implement batch_create_streams for atomic payroll disbursements`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `stream-vault`
- **Scope:** Add `batch_create_streams(env, sender, token, items: Vec<BatchStreamItem>) -> Result<Vec<u64>, StreamVaultError>` so DAOs and employers can fund an entire payroll cycle in one atomic Soroban transaction.
- **Acceptance Criteria:**
  - Enforces `MAX_BATCH_SIZE = 10` and validates every schedule/amount before state writes.
  - Transfers the summed token total in a single `TokenClient::transfer` call after validating zero overflow.
  - Unit tests verify atomic failure when any single item has an invalid schedule or zero amount.

### 5. `[feat]: Add paginated stream query helpers for senders and recipients`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `stream-vault`
- **Scope:** Add `get_sender_streams_paginated(env, sender, offset: u32, limit: u32)` and `get_recipient_streams_paginated(...)` to avoid oversized return values for active treasuries.
- **Acceptance Criteria:**
  - Caps page size with `MAX_PAGE_SIZE = 50`.
  - Safely returns empty `Vec` when `offset >= total` or `limit == 0` without panicking.
  - Unit tests verify pagination boundaries across 0, 1, and 25 streams.

### 6. `[feat]: Add milestone-based tranche vesting curves alongside linear streams`
- **Complexity:** High (200 pts)
- **Labels:** `enhancement`, `architecture`, `stream-vault`
- **Scope:** Support discrete milestone vesting schedules (`Vec<Milestone { unlock_time: u64, amount: i128 }>`) for grant tranches and contractor deliverables in `stream-vault`.
- **Acceptance Criteria:**
  - Validates strictly ascending timestamps, positive tranche amounts, and `sum(amount) == total_amount`.
  - Integrates cleanly with `withdraw`, `cancel_stream`, and `pause_stream`.
  - Preserves exact conservation invariant across partial withdrawals and early cancellation.
  - Comprehensive unit tests cover single-tranche, multi-tranche, and mid-tranche cancel cases.

### 7. `[feat]: Support cancel-by-recipient (renounce_stream) to return unvested funds early`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `stream-vault`
- **Scope:** Add `renounce_stream(env, stream_id)` callable by `recipient` to voluntarily terminate an Active/Paused stream, claiming accrued funds and returning unvested funds to `sender` (even on non-cancelable streams).
- **Acceptance Criteria:**
  - Requires `stream.recipient.require_auth()`.
  - Uses `compute_cancel_split` and preserves exact conservation invariant.
  - Emits `StreamCanceled` (or `StreamRenounced`) and marks status `Canceled`.
  - Unit tests verify recipient renounce on both cancelable and non-cancelable streams.

### 8. `[feat]: Add optional stream metadata hash field for off-chain invoice linking`
- **Complexity:** Trivial (100 pts)
- **Labels:** `enhancement`, `good first issue`, `stream-vault`
- **Scope:** Add an optional `memo_hash: Option<BytesN<32>>` field (e.g., SHA-256 hash of an off-chain payroll invoice or grant agreement) stored on `Stream` and emitted on `StreamCreated`.
- **Acceptance Criteria:**
  - Accepts `None` or a 32-byte digest without bloating storage for streams that omit it.
  - Exposed via `get_stream` and verified in unit tests.

---

## Track 2: `stream-vault` Rate Curves, Scheduling & Extensions

### 9. `[feat]: Support dynamic end_time extension on top_up to preserve streaming rate`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `stream-vault`
- **Scope:** Add `top_up_and_extend(env, stream_id, added_amount, new_end_time)` so senders can extend a payroll stream's duration while funding additional tokens.
- **Acceptance Criteria:**
  - Validates `new_end_time > stream.end_time` and `added_amount > 0`.
  - Guarantees `vested_amount` after extension is never less than `withdrawn_amount` or pre-extension vested balance.
  - Unit tests verify rate preservation and reject invalid `new_end_time` values.

### 10. `[feat]: Add back-weighted (quadratic/exponential) vesting curve option`
- **Complexity:** High (200 pts)
- **Labels:** `enhancement`, `architecture`, `stream-vault`
- **Scope:** Introduce a `VestingCurve` enum (`Linear`, `QuadraticBackWeighted`) in `contracts/stream-vault/src/math.rs` for long-term contributor/founder retention grants using integer-only checked math.
- **Acceptance Criteria:**
  - Computes `vested = total_amount * active_elapsed^2 / total_duration^2` safely without intermediate `i128` overflow (using checked scaling or `u128`/wide-math helper).
  - Guarantees monotonicity (`vested(t1) <= vested(t2)`) and exact boundary hits (`0` at start, `total_amount` at end).
  - Unit tests verify 25%, 50%, 75%, and 100% curve checkpoints and large-amount overflow safety.

### 11. `[feat]: Add discrete step-interval unlock mode for weekly or monthly payroll`
- **Complexity:** High (200 pts)
- **Labels:** `enhancement`, `architecture`, `stream-vault`
- **Scope:** Add a stepped vesting option where tokens unlock in discrete intervals (`step_seconds`, e.g., every 7 days or 30 days) instead of per-second continuous streaming.
- **Acceptance Criteria:**
  - Validates `step_seconds > 0` and `step_seconds <= (end_time - start_time)`.
  - Floors `active_elapsed` to completed step multiples while still reaching 100% at `end_time`.
  - Unit tests cover mid-step (no unlock), exact step boundary, pause-across-step, and final remainder unlock.

### 12. `[feat]: Add view helper estimate_completion_timestamp accounting for pauses`
- **Complexity:** Trivial (100 pts)
- **Labels:** `enhancement`, `good first issue`, `stream-vault`
- **Scope:** Add `estimate_completion_timestamp(env, stream_id) -> Result<u64, StreamVaultError>` returning the projected Unix timestamp when the stream reaches 100% vested (`end_time + total_paused_duration`, plus active pause delta if currently paused).
- **Acceptance Criteria:**
  - Uses checked `u64` arithmetic returning `MathOverflow` on saturation risk.
  - Unit tests cover unpaused, paused, and resumed streams.

### 13. `[feat]: Add withdraw_to entrypoint allowing recipient to route payout to another address`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `stream-vault`
- **Scope:** Add `withdraw_to(env, stream_id, requested_amount, destination: Address)` so a recipient can claim directly into a cold wallet, exchange deposit address, or multisig without changing stream ownership.
- **Acceptance Criteria:**
  - Requires `stream.recipient.require_auth()` (destination does not need to sign).
  - Transfers funds to `destination` while keeping `stream.recipient` unchanged.
  - Emits event including both `recipient` and `destination` and verified via unit tests.

### 14. `[feat]: Enforce optional max_pause_duration cap on cancelable streams`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `security`, `stream-vault`
- **Scope:** Allow stream creation to specify `max_pause_duration: u64` (0 = unlimited) so recipients are protected against indefinite sender freezes; anyone can auto-resume once the pause cap elapses.
- **Acceptance Criteria:**
  - Adds permissionless `force_resume_if_expired(env, stream_id)` when `now - paused_at + total_paused_duration >= max_pause_duration`.
  - Caps effective pause duration in `compute_vested_amount` so vesting automatically resumes after cap expiry.
  - Unit tests verify cap enforcement, premature force-resume rejection, and exact vesting recovery.

### 15. `[feat]: Add total_locked_by_token vault accounting metric`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `stream-vault`
- **Scope:** Track aggregate active locked balance per SEP-41 token address in persistent storage (`DataKey::TokenLocked(Address)`) updated on `create_stream`, `top_up`, `withdraw`, and `cancel_stream`.
- **Acceptance Criteria:**
  - Exposes `total_locked(env, token: Address) -> i128`.
  - Extends TTL on every update and stays strictly equal to contract custody liability across all lifecycle operations.
  - Unit tests assert `total_locked(token) == token_client.balance(&vault_id)` across multiple concurrent streams.

---

## Track 3: `revenue-splitter` Features & Accounting

### 16. `[feat]: Add explicit dust-sweep entrypoint for unallocatable rounding stroops`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `revenue-splitter`
- **Scope:** Add `sweep_dust(env, pool_id, to: Address) -> Result<i128, SplitterError>` callable by `pool.creator` to recover exact unallocatable rounding dust (`total_deposited - sum(entitled_i)`) without touching any recipient's claimable share.
- **Acceptance Criteria:**
  - Tracks `swept_dust` on `SplitPool` so the same dust can never be swept twice.
  - Emits `DustSwept` event.
  - Unit tests prove every recipient still claims 100% of their entitled share before and after `sweep_dust`.

### 17. `[feat]: Implement batch_claim for a recipient across multiple split pools`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `revenue-splitter`
- **Scope:** Add `batch_claim(env, recipient, pool_ids: Vec<u64>) -> Result<Vec<i128>, SplitterError>` so contributors or DAOs in multiple split pools can claim all accrued revenue in one transaction.
- **Acceptance Criteria:**
  - Enforces `MAX_BATCH_SIZE = 10` and single `recipient.require_auth()`.
  - Maintains strict CEI ordering and emits `ShareClaimed` per pool.
  - Unit tests cover multi-pool claims and partial/invalid pool ID error handling.

### 18. `[feat]: Add permissionless distribute_all push helper for small pools`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `revenue-splitter`
- **Scope:** Add `distribute_all(env, pool_id) -> Result<i128, SplitterError>` for pools with `recipients.len() <= 8` so any caller (e.g., an automated cron keeper) can push pending shares to all recipients at once.
- **Acceptance Criteria:**
  - Rejects pools with `> 8` recipients with a dedicated `PoolTooLargeForPush` error to protect Soroban resource budgets.
  - Skips recipients with `0` claimable balance cleanly and returns total distributed.
  - Unit tests cover full distribution, idempotent second call (`NothingToClaim`), and oversized pool rejection.

### 19. `[feat]: Support multi-token split pools sharing one immutable recipient share table`
- **Complexity:** High (200 pts)
- **Labels:** `enhancement`, `architecture`, `revenue-splitter`
- **Scope:** Extend `revenue-splitter` (or add `deposit_token` / `claim_token`) so a single share configuration (e.g., 50/30/20 team split) can accept and split multiple SEP-41 tokens (USDC, XLM, EURC) independently.
- **Acceptance Criteria:**
  - Stores per-token `total_deposited` and per-`(pool_id, token, recipient)` claimed balances with TTL extensions.
  - Preserves backward compatibility or cleanly migrates `SplitPool` accounting.
  - Unit tests verify concurrent deposits and claims across 2 distinct SEP-41 tokens in one pool.

### 20. `[feat]: Add editable draft pool mode with explicit finalize_pool lock`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `revenue-splitter`
- **Scope:** Allow pool creators to create a `draft` pool, adjust recipient shares via `set_recipients` before any deposit occurs, and lock it permanently via `finalize_pool` (or auto-lock on first deposit).
- **Acceptance Criteria:**
  - Rejects `set_recipients` once `total_deposited > 0` or `finalized == true`.
  - Validates sum == `10_000` bps and uniqueness on every update.
  - Unit tests cover draft edits, auto-lock on deposit, and post-finalization immutability.

### 21. `[feat]: Add creator and recipient reverse indexes with pagination to revenue-splitter`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `revenue-splitter`
- **Scope:** Index pool IDs per creator and per recipient (`get_creator_pools`, `get_recipient_pools`) with `(offset, limit)` pagination and automatic index updates on `update_recipient`.
- **Acceptance Criteria:**
  - Updates recipient reverse indexes cleanly when `update_recipient` migrates an address.
  - Extends persistent TTL on all index writes.
  - Unit tests verify index accuracy across pool creation, pagination, and recipient rotation.

### 22. `[feat]: Add optional pool name/label metadata field to SplitPool`
- **Complexity:** Trivial (100 pts)
- **Labels:** `enhancement`, `good first issue`, `revenue-splitter`
- **Scope:** Add a human-readable `name: String` (capped at `<= 64` bytes) to `SplitPool` and `PoolCreated` so frontends and explorers can display meaningful treasury pool labels.
- **Acceptance Criteria:**
  - Validates `name.len() <= 64` returning `InvalidPoolName` if exceeded.
  - Unit tests verify valid names, empty name handling, and over-length rejection.

### 23. `[feat]: Add view helper pool_accounting_summary to revenue-splitter`
- **Complexity:** Trivial (100 pts)
- **Labels:** `enhancement`, `good first issue`, `revenue-splitter`
- **Scope:** Add a `PoolSummary` struct and `pool_accounting_summary(env, pool_id)` returning `total_deposited`, `total_claimed`, `total_unclaimed_entitled`, and `unallocatable_dust`.
- **Acceptance Criteria:**
  - Satisfies `total_claimed + total_unclaimed_entitled + unallocatable_dust == total_deposited`.
  - Unit tests verify exact values on evenly divisible and odd (dust-producing) deposits.

---

## Track 4: Cross-Contract Composability & Governance

### 24. `[feat]: Add two-step admin ownership transfer (propose_admin / accept_admin)`
- **Complexity:** Medium (150 pts)
- **Labels:** `security`, `enhancement`, `stream-vault`
- **Scope:** Implement safe two-step admin handover in `stream-vault` using `DataKey::PendingAdmin` so mistyped admin addresses cannot permanently brick governance.
- **Acceptance Criteria:**
  - Only current `admin` can call `propose_admin(env, new_admin)`.
  - Only `pending_admin` can call `accept_admin(env)` to finalize transfer and clear `PendingAdmin`.
  - Emits `AdminProposed` and `AdminTransferred` events with full unit tests.

### 25. `[feat]: Composable cross-contract bridge — stream tokens directly into a revenue-splitter pool`
- **Complexity:** High (200 pts)
- **Labels:** `enhancement`, `cross-contract`
- **Scope:** Add a composable integration allowing a `stream-vault` stream to route vested payouts directly into a `revenue-splitter` pool via cross-contract invocation (`deposit`) in one atomic call.
- **Acceptance Criteria:**
  - Integration test registers both `StreamVaultContract` and `RevenueSplitterContract` in the same `Env`.
  - Proves end-to-end flow: employer streams USDC → splitter pool receives funds → 3 team members claim proportional shares with zero lost stroops.
  - Documents cross-contract authorization and ledger footprint in `docs/ARCHITECTURE.md`.

### 26. `[feat]: Add admin-gated Soroban WASM contract upgrade entrypoint`
- **Complexity:** High (200 pts)
- **Labels:** `enhancement`, `architecture`, `stream-vault`
- **Scope:** Implement `upgrade(env, new_wasm_hash: BytesN<32>)` in `stream-vault` invoking `env.deployer().update_current_contract_wasm(new_wasm_hash)` gated by `admin.require_auth()`.
- **Acceptance Criteria:**
  - Emits `ContractUpgraded { new_wasm_hash }` event and bumps instance TTL.
  - Rejects non-admin callers.
  - Includes an integration test verifying auth checks and state preservation across upgrade flow.

### 27. `[feat]: Add optional capped protocol fee (<= 100 bps) with treasury recipient`
- **Complexity:** High (200 pts)
- **Labels:** `enhancement`, `architecture`, `stream-vault`
- **Scope:** Support an optional admin-configured protocol fee (`fee_bps <= 100`, defaulting to `0`) collected into a configurable `fee_treasury: Address` upon stream creation or withdrawal.
- **Acceptance Criteria:**
  - Hard-caps `fee_bps <= 100` (1.00% max) at the contract level with `FeeTooHigh` error.
  - Ensures existing streams lock their fee rate at creation time so retroactive fee hikes are impossible.
  - Unit tests verify 0 bps default, 50 bps collection, >100 bps rejection, and exact balance conservation.

### 28. `[feat]: Add optional token allowlist mode for institutional vaults`
- **Complexity:** Medium (150 pts)
- **Labels:** `enhancement`, `security`, `stream-vault`
- **Scope:** Add an opt-in `allowlist_enabled: bool` config flag and `set_token_allowed(env, token, allowed)` admin method so enterprise/regulated deployments can restrict streams to approved assets (e.g., USDC/EURC).
- **Acceptance Criteria:**
  - Disabled by default (`allowlist_enabled = false`) to keep permissionless usage intact.
  - When enabled, `create_stream` rejects non-allowlisted tokens with `TokenNotAllowed`.
  - Unit tests verify toggling allowlist on/off without disrupting existing streams' withdrawals.

### 29. `[feat]: Add StreamVaultFactory contract for deploying isolated per-organization vaults`
- **Complexity:** High (200 pts)
- **Labels:** `enhancement`, `architecture`
- **Scope:** Add a third workspace contract `contracts/vault-factory` using `env.deployer().with_current_contract(salt).deploy_v2(...)` to deploy and initialize isolated `stream-vault` instances for DAOs or payroll companies.
- **Acceptance Criteria:**
  - Deterministic deployment via `(deployer, salt)` and registry lookup `get_org_vaults(org)`.
  - Compiles cleanly with `stellar contract build` and passes cross-contract deployment tests.
  - Added to workspace `Cargo.toml` and CI.

### 30. `[feat]: Add admin circuit-breaker pause for revenue-splitter deposits`
- **Complexity:** Medium (150 pts)
- **Labels:** `security`, `enhancement`, `revenue-splitter`
- **Scope:** Add optional admin initialization and `set_paused(env, paused)` to `revenue-splitter` that halts new pool creation/deposits during emergencies while keeping `claim` permanently open.
- **Acceptance Criteria:**
  - `claim` and `update_recipient` remain functional while paused so recipient funds are never trapped.
  - Unit tests verify paused deposit rejection and uninterrupted claims.

---

## Track 5: Security Hardening, Fuzzing & Formal Invariants

### 31. `[security]: Add property-based randomized invariant test suite for vesting & cancel math`
- **Complexity:** High (200 pts)
- **Labels:** `security`, `testing`
- **Scope:** Add deterministic property/fuzz tests (`proptest` or seeded PRNG in `dev-dependencies`) exercising >= 1,000 randomized combinations of `(total_amount, start, cliff, end, pauses, partial_withdrawals, top_ups, cancel_time)`.
- **Acceptance Criteria:**
  - Proves across all 1,000+ scenarios:
    1. `withdrawn + recipient_payout + sender_refund == total_amount`
    2. `vested(t1) <= vested(t2)` for all `t1 <= t2`
    3. Vault token balance equals exact remaining liability
    4. Zero panics or integer overflows.

### 32. `[security]: Add strict auth-matrix tests verifying exact required signers via env.auths()`
- **Complexity:** Medium (150 pts)
- **Labels:** `security`, `testing`
- **Scope:** Add dedicated authorization tests inspecting `env.auths()` (without relying solely on `mock_all_auths()`) for every mutating entrypoint across both contracts.
- **Acceptance Criteria:**
  - Asserts exact authorized address and sub-invocation tree for `initialize`, `set_vault_paused`, `create_stream`, `withdraw`, `top_up`, `pause_stream`, `resume_stream`, `cancel_stream`, `create_pool`, `deposit`, `claim`, and `update_recipient`.
  - Includes negative `#[should_panic]` tests proving unauthorized callers fail when auth is not mocked.

### 33. `[security]: Add boundary tests for extreme i128 amounts and u64 timestamps`
- **Complexity:** Medium (150 pts)
- **Labels:** `security`, `testing`
- **Scope:** Test arithmetic boundaries near `i128::MAX`, very large `total_amount` (e.g., `10^24`), 1-stroop streams, 1-second durations, and 100-year durations (`u64` timestamps).
- **Acceptance Criteria:**
  - Confirms graceful `MathOverflow` error instead of panics whenever multiplication would overflow `i128`.
  - Confirms 1-stroop streams vest 0 until `end_time` and 1 at `end_time` without division errors.

### 34. `[security]: Add Soroban state-archival TTL lifecycle tests`
- **Complexity:** Medium (150 pts)
- **Labels:** `security`, `testing`
- **Scope:** Add tests advancing `env.ledger().set_sequence_number(...)` across TTL threshold boundaries to verify `extend_ttl` properly extends instance and persistent storage entries on reads and writes.
- **Acceptance Criteria:**
  - Covers `DataKey::Config`, `DataKey::Stream(id)`, `DataKey::SenderStreams`, `DataKey::Pool(id)`, and `DataKey::Claimed`.
  - Verifies TTL increases whenever remaining ledgers drop below threshold.

### 35. `[security]: Add reentrancy & malicious SEP-41 token mock tests confirming CEI safety`
- **Complexity:** High (200 pts)
- **Labels:** `security`, `testing`
- **Scope:** Implement a test-only malicious SEP-41 token contract that attempts to re-enter `withdraw`, `cancel_stream`, or `claim` during `transfer`, proving Checks-Effects-Interactions prevents double-withdrawals.
- **Acceptance Criteria:**
  - Demonstrates that re-entrant calls either fail with `NothingToWithdraw` / `InvalidStreamStatus` / `NothingToClaim` or cannot extract a single extra stroop.
  - Verifies contract solvency post-attack.

### 36. `[security]: Add multi-pause and pre-start pause edge-case test matrix`
- **Complexity:** Trivial (100 pts)
- **Labels:** `security`, `testing`, `good first issue`
- **Scope:** Add unit tests covering: pausing before `start_time` and resuming before `start_time`, pausing before `start_time` and resuming after `start_time`, consecutive pause/resume cycles (3+ cycles), and canceling while paused before cliff.
- **Acceptance Criteria:**
  - Verifies exact vested amounts, `total_paused_duration`, and zero-dust conservation in every case.

### 37. `[security]: Add solvency and rounding-dust invariant tests for revenue-splitter`
- **Complexity:** Medium (150 pts)
- **Labels:** `security`, `testing`, `revenue-splitter`
- **Scope:** Add randomized multi-deposit, interleaved-claim, and recipient-rotation tests proving `revenue-splitter` never overpays and never traps non-dust funds across up to `MAX_RECIPIENTS` (32) recipients.
- **Acceptance Criteria:**
  - Exercises 32-recipient prime-number share splits across 20 interleaved deposits and out-of-order claims.
  - Asserts `0 <= contract_balance - unclaimed_entitled < recipients.len()`.

---

## Track 6: Event Observability, Storage & Gas/Footprint Optimization

### 38. `[test]: Add event topic and payload assertions for all contract events`
- **Complexity:** Trivial (100 pts)
- **Labels:** `testing`, `good first issue`
- **Scope:** Assert emitted `#[contractevent]` topics and payload data via `env.events().all()` across both `stream-vault` and `revenue-splitter` test suites.
- **Acceptance Criteria:**
  - Verifies all 10 currently defined events (`StreamCreated`, `StreamWithdrawn`, `StreamCanceled`, `StreamPaused`, `StreamResumed`, `StreamToppedUp`, `PoolCreated`, `PoolFunded`, `ShareClaimed`, `RecipientUpdated`).

### 39. `[perf]: Add Soroban CPU instruction and memory budget benchmark tests`
- **Complexity:** Medium (150 pts)
- **Labels:** `performance`, `testing`
- **Scope:** Add a benchmark test module using `env.cost_estimate().budget()` to measure and assert upper bounds on CPU instructions and memory bytes for every core entrypoint (including 32-recipient split pool creation).
- **Acceptance Criteria:**
  - Prints a clean resource table when run with `cargo test -- --nocapture`.
  - Asserts well-bounded CPU/memory limits far below Soroban network transaction limits.

### 40. `[perf]: Optimize revenue-splitter duplicate-recipient check for large pools`
- **Complexity:** Trivial (100 pts)
- **Labels:** `performance`, `good first issue`, `revenue-splitter`
- **Scope:** Benchmark and optimize duplicate-recipient detection in `create_pool` (e.g., comparing `Map<Address, ()>` vs O(n²) scan for `MAX_RECIPIENTS = 32` under Soroban WASM CPU metering) and document the winning approach.
- **Acceptance Criteria:**
  - Includes before/after Soroban `budget().cpu_instruction_cost()` comparison in PR description.
  - Retains exact `DuplicateRecipient` error behavior and passes all tests.

### 41. `[perf]: Add archive_completed_stream cleanup entrypoint to reclaim ledger rent`
- **Complexity:** Medium (150 pts)
- **Labels:** `performance`, `stream-vault`
- **Scope:** Add `prune_stream(env, stream_id)` allowing `sender` or `recipient` to remove a `Completed` or `Canceled` stream's persistent storage entry (and optionally unlink it from indexes) once settled to reduce ledger bloat.
- **Acceptance Criteria:**
  - Rejects `Active` or `Paused` streams with `InvalidStreamStatus`.
  - Emits `StreamPruned { stream_id }` so indexers retain historical records.
  - Unit tests verify cleanup and subsequent `StreamNotFound` lookup.

### 42. `[feat]: Emit structured VaultPausedChanged event on admin pause toggle`
- **Complexity:** Trivial (100 pts)
- **Labels:** `enhancement`, `good first issue`, `stream-vault`
- **Scope:** Define `#[contractevent] pub struct VaultPausedChanged { #[topic] pub admin: Address, pub paused: bool }` and publish it inside `set_vault_paused`.
- **Acceptance Criteria:**
  - Event is verified in `test_top_up_and_vault_pause_circuit_breaker`.
  - Passes `cargo clippy -- -D warnings` and `stellar contract build`.

### 43. `[perf]: Audit and document WASM binary size and spec-shaking budgets`
- **Complexity:** Trivial (100 pts)
- **Labels:** `performance`, `documentation`, `good first issue`
- **Scope:** Add a CI check step (or script) reporting compiled `.wasm` byte sizes for every contract in the workspace and warning if any contract exceeds a target ceiling (e.g., 32 KB).
- **Acceptance Criteria:**
  - Outputs optimized byte sizes for `stream_vault.wasm` and `revenue_splitter.wasm` in GitHub Actions logs.
  - Fails CI only if an extreme regression (> 64 KB) occurs.

---

## Track 7: TypeScript Client SDK & Soroban Bindings

### 44. `[sdk]: Scaffold TypeScript bindings package (@stellar-dove-labs/stream-vault-sdk)`
- **Complexity:** Medium (150 pts)
- **Labels:** `sdk`, `typescript`, `enhancement`
- **Scope:** Create `sdk/` workspace package using `stellar contract bindings typescript` generated from the compiled `.wasm` artifacts, configured with `tsconfig.json`, ESM/CJS exports, and `package.json`.
- **Acceptance Criteria:**
  - `npm run build` and `npm run typecheck` pass cleanly.
  - Includes script `npm run generate-bindings` wired to `stellar contract bindings typescript`.

### 45. `[sdk]: Add ergonomic StreamVaultClient wrapper with decimal/stroop helpers`
- **Complexity:** Medium (150 pts)
- **Labels:** `sdk`, `typescript`, `enhancement`
- **Scope:** Build a high-level TypeScript wrapper around the generated `stream-vault` bindings providing typed schedule builders, human-readable token decimal conversions (`toStroops` / `fromStroops`), and clean error code decoding.
- **Acceptance Criteria:**
  - Maps all `StreamVaultError` numeric codes (`1..=13`) to descriptive TypeScript error classes.
  - Validates schedule invariants client-side before transaction simulation.

### 46. `[sdk]: Add RevenueSplitterClient wrapper with basis-point validation`
- **Complexity:** Medium (150 pts)
- **Labels:** `sdk`, `typescript`, `enhancement`
- **Scope:** Build a typed wrapper for `revenue-splitter` supporting percentage-to-bps conversion (e.g., `50% -> 5000 bps`), duplicate address detection, and claimable share queries.
- **Acceptance Criteria:**
  - Maps all `SplitterError` numeric codes (`1..=9`) cleanly.
  - Rejects invalid share totals client-side before sending RPC simulation requests.

### 47. `[sdk]: Add client-side real-time vesting math helper matching on-chain Rust logic`
- **Complexity:** Trivial (100 pts)
- **Labels:** `sdk`, `typescript`, `good first issue`
- **Scope:** Implement `computeVestedAmount` and `computeWithdrawableAmount` in BigInt TypeScript so frontend UIs can animate streaming balances per second without polling Soroban RPC.
- **Acceptance Criteria:**
  - Uses pure `bigint` integer division matching `contracts/stream-vault/src/math.rs` to the exact stroop.
  - Accounts for `cliff_time`, `paused_at`, and `total_paused_duration`.

### 48. `[sdk]: Add Soroban RPC event decoder for stream-vault and revenue-splitter`
- **Complexity:** Medium (150 pts)
- **Labels:** `sdk`, `typescript`, `enhancement`
- **Scope:** Implement an event parser using `@stellar/stellar-sdk` `getEvents` that decodes `StreamCreated`, `StreamWithdrawn`, `StreamCanceled`, `PoolCreated`, `PoolFunded`, and `ShareClaimed` into strongly typed TypeScript objects.
- **Acceptance Criteria:**
  - Handles pagination cursors and ledger range filters.
  - Unit tested against recorded Soroban XDR event fixtures.

### 49. `[sdk]: Add Vitest unit test suite verifying SDK math parity with Rust contracts`
- **Complexity:** Medium (150 pts)
- **Labels:** `sdk`, `testing`
- **Scope:** Add Vitest test coverage for `sdk/` validating decimal conversions, error decoding, basis-point checks, and stroop-exact vesting math parity against shared test vectors.
- **Acceptance Criteria:**
  - `npm test` runs in CI alongside Rust checks.
  - Covers >= 90% of SDK helper modules.

### 50. `[sdk]: Add runnable Testnet quickstart example in sdk/examples/`
- **Complexity:** Trivial (100 pts)
- **Labels:** `sdk`, `documentation`, `good first issue`
- **Scope:** Add `sdk/examples/testnet-demo.ts` querying the live deployed Testnet `stream-vault` (`get_config`) and `revenue-splitter` (`pool_count`) contracts and demonstrating transaction simulation.
- **Acceptance Criteria:**
  - Runs out-of-the-box with `npx tsx sdk/examples/testnet-demo.ts` against Stellar Testnet RPC.
  - Documented in `sdk/README.md`.

---

## Track 8: CLI Automation, Local Sandbox & Testnet Tooling

### 51. `[tooling]: Add end-to-end Testnet smoke test script (create -> withdraw -> cancel)`
- **Complexity:** Medium (150 pts)
- **Labels:** `tooling`, `testing`
- **Scope:** Add `scripts/smoke_test_testnet.sh` that funds ephemeral sender & recipient Testnet identities, wraps native XLM SAC, creates a short 60-second stream on the deployed Testnet `stream-vault`, withdraws partially, and cancels cleanly.
- **Acceptance Criteria:**
  - Verifies exact post-cancel balances on Testnet and exits non-zero on any mismatch.
  - Safe to re-run repeatedly with isolated identities.

### 52. `[tooling]: Add Stellar Asset Contract (SAC) address lookup helper script`
- **Complexity:** Trivial (100 pts)
- **Labels:** `tooling`, `good first issue`
- **Scope:** Add `scripts/get_sac_id.sh` wrapping `stellar contract id asset` to resolve and optionally deploy Testnet/Mainnet SAC contract IDs for native XLM and Circle USDC.
- **Acceptance Criteria:**
  - Supports `--network testnet|mainnet` and `--asset native|USDC:<issuer>`.
  - Prints clean contract IDs suitable for shell piping.

### 53. `[tooling]: Add Justfile / Makefile developer task runner`
- **Complexity:** Trivial (100 pts)
- **Labels:** `tooling`, `good first issue`
- **Scope:** Add a root `Makefile` (or `justfile`) providing unified commands: `make check`, `make test`, `make build`, `make deploy-testnet`, and `make clean`.
- **Acceptance Criteria:**
  - Every target matches the exact flags enforced in `.github/workflows/ci.yml`.
  - Documented in `README.md` and `CONTRIBUTING.md`.

### 54. `[tooling]: Add local Stellar Quickstart Docker Compose profile for RPC testing`
- **Complexity:** Medium (150 pts)
- **Labels:** `tooling`, `devops`
- **Scope:** Add `docker-compose.yml` running `stellar/quickstart:testing --local` with Soroban RPC and Horizon endpoints plus a helper script to deploy both workspace contracts to local standalone network.
- **Acceptance Criteria:**
  - `docker compose up -d` brings up local Soroban RPC on `http://localhost:8000/soroban/rpc`.
  - Verified with `scripts/deploy_testnet.sh` parameterized via `NETWORK=local`.

### 55. `[tooling]: Add contract test snapshot regression check in CI`
- **Complexity:** Medium (150 pts)
- **Labels:** `tooling`, `devops`
- **Scope:** Add a CI check ensuring `test_snapshots/` generated by `soroban-sdk` stay synchronized with contract logic (detecting stale or uncommitted snapshot diffs on PRs).
- **Acceptance Criteria:**
  - Runs `cargo test --workspace` followed by `git diff --exit-code -- '**/test_snapshots'`.
  - Clearly documents how contributors regenerate snapshots in `CONTRIBUTING.md`.

### 56. `[tooling]: Add automated GitHub Release workflow attaching WASM artifacts & SHA-256 checksums`
- **Complexity:** Medium (150 pts)
- **Labels:** `tooling`, `devops`
- **Scope:** Add `.github/workflows/release.yml` triggered on `v*.*.*` tags that builds optimized `stream_vault.wasm` and `revenue_splitter.wasm`, generates `SHA256SUMS.txt`, and publishes a GitHub Release.
- **Acceptance Criteria:**
  - Produces deterministic WASM hashes matching `stellar contract build`.
  - Validates tag format and runs full `cargo test` before publishing release assets.

---

## Track 9: Documentation, Guides & Developer Experience

### 57. `[docs]: Add end-to-end Stellar CLI invocation walkthrough for stream-vault`
- **Complexity:** Trivial (100 pts)
- **Labels:** `documentation`, `good first issue`
- **Scope:** Create `docs/CLI_STREAM_VAULT.md` documenting exact `stellar contract invoke` commands for every `stream-vault` entrypoint against Stellar Testnet (using the live deployed contract ID).
- **Acceptance Criteria:**
  - Every CLI flag matches exact Rust parameter names (`--schedule '{"start_time":...}'`, etc.).
  - Linked from root `README.md`.

### 58. `[docs]: Add end-to-end Stellar CLI invocation walkthrough for revenue-splitter`
- **Complexity:** Trivial (100 pts)
- **Labels:** `documentation`, `good first issue`
- **Scope:** Create `docs/CLI_REVENUE_SPLITTER.md` documenting exact `stellar contract invoke` commands for `create_pool`, `deposit`, `claimable_amount`, `claim`, and `update_recipient` against Stellar Testnet.
- **Acceptance Criteria:**
  - Includes copy-paste JSON array syntax for `--recipients` `RecipientShare` structs.
  - Linked from root `README.md`.

### 59. `[docs]: Document all StreamVaultError and SplitterError codes with troubleshooting guide`
- **Complexity:** Trivial (100 pts)
- **Labels:** `documentation`, `good first issue`
- **Scope:** Create `docs/ERROR_CODES.md` listing every numeric error code (`1..=13` for `stream-vault`, `1..=9` for `revenue-splitter`), root cause, and remediation guidance for integrators.
- **Acceptance Criteria:**
  - Matches `errors.rs` in both contracts verbatim.
  - Linked from `README.md` and `docs/ARCHITECTURE.md`.

### 60. `[docs]: Add Mermaid sequence diagrams for SEP-41 token custody and settlement flows`
- **Complexity:** Trivial (100 pts)
- **Labels:** `documentation`, `good first issue`
- **Scope:** Expand `docs/ARCHITECTURE.md` with clear Mermaid `sequenceDiagram` flows illustrating: (1) `create_stream` + `withdraw` + `cancel_stream` token movements, and (2) `revenue-splitter` `deposit` + multi-recipient `claim`.
- **Acceptance Criteria:**
  - Diagrams render cleanly on GitHub Markdown without syntax errors.

### 61. `[docs]: Add Mainnet deployment readiness and security audit checklist`
- **Complexity:** Trivial (100 pts)
- **Labels:** `documentation`, `security`, `good first issue`
- **Scope:** Create `docs/MAINNET_CHECKLIST.md` detailing pre-mainnet requirements: multisig admin setup, WASM hash verification, SAC asset verification (USDC issuer), TTL keeper monitoring, and audit scope.
- **Acceptance Criteria:**
  - Actionable checklist tailored specifically to Stellar Soroban Mainnet operations.

### 62. `[docs]: Add Soroban State Archival & TTL renewal guide for operators`
- **Complexity:** Trivial (100 pts)
- **Labels:** `documentation`, `good first issue`
- **Scope:** Create `docs/TTL_AND_ARCHIVAL.md` explaining how `stream-vault` and `revenue-splitter` manage instance vs. persistent TTLs, how to estimate ledger lifetimes, and how to restore archived entries via `stellar contract restore`.
- **Acceptance Criteria:**
  - Accurately reflects TTL constants in `storage.rs` for both contracts.

### 63. `[docs]: Add complete Rustdoc comments across all public contract items and enforce cargo doc`
- **Complexity:** Trivial (100 pts)
- **Labels:** `documentation`, `good first issue`
- **Scope:** Add thorough Rustdoc comments (`///` and `//!`) to all public structs, enums, fields, errors, events, and functions in both crates, and add `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` to CI.
- **Acceptance Criteria:**
  - Zero Rustdoc warnings across the entire workspace.
  - CI runs `cargo doc --workspace --no-deps` cleanly.
