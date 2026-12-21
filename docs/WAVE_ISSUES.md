# Curated Starter Issues for Drips Wave (Stellar Wave Program)

Use this list to open **12 well-scoped, high-impact GitHub Issues** in `stellar-dove-labs/soroban-stream-vault` before applying to the **Stellar Wave Program** on [drips.network/wave](https://www.drips.network/wave).

> **Reminder:** Keep all issues **unassigned** until a Wave contributor applies and is assigned via Drips Wave. After your repo is approved, add these issues via **Maintainers → Issues** and assign their complexity tier.

---

## Trivial Complexity (`100 pts`)

### 1. `[docs]: Add end-to-end Stellar CLI invocation walkthrough for stream lifecycle`
- **Labels:** `documentation`, `good first issue`
- **Scope:** Add `docs/CLI_GUIDE.md` showing exact `stellar contract invoke` commands for `initialize`, `create_stream`, `withdrawable_amount`, `withdraw`, `pause_stream`, `resume_stream`, and `cancel_stream` against Stellar Testnet.
- **Acceptance Criteria:**
  - Every command matches actual contract parameter names and types in `contracts/stream-vault/src/lib.rs`.
  - Includes USDC/XLM SAC token address lookup via `stellar contract id asset`.
  - Linked from the root `README.md`.

### 2. `[feat]: Add view helper get_stream_progress_bps to stream-vault`
- **Labels:** `enhancement`, `good first issue`
- **Scope:** Add a read-only entrypoint `stream_progress_bps(env, stream_id) -> Result<u32, StreamVaultError>` returning current vesting progress in basis points (`0..=10_000`) using checked math.
- **Acceptance Criteria:**
  - Returns `0` before cliff, `5_000` at 50% active elapsed time, `10_000` at/after completion.
  - Properly reflects paused intervals.
  - Unit tests cover pre-cliff, midpoint, paused, and completed states.

### 3. `[test]: Add event payload assertions for all stream-vault and revenue-splitter events`
- **Labels:** `testing`, `good first issue`
- **Scope:** Expand `src/test.rs` in both contracts to assert emitted `#[contractevent]` topics and payload fields via `env.events().all()`.
- **Acceptance Criteria:**
  - Covers `StreamCreated`, `StreamWithdrawn`, `StreamPaused`, `StreamResumed`, `StreamCanceled`, `StreamToppedUp`, `PoolCreated`, `PoolFunded`, `ShareClaimed`, `RecipientUpdated`.
  - All workspace tests and `cargo clippy -- -D warnings` pass.

---

## Medium Complexity (`150 pts`)

### 4. `[feat]: Implement batch_withdraw for recipients across multiple streams`
- **Labels:** `enhancement`
- **Scope:** Add `batch_withdraw(env, recipient, stream_ids: Vec<u64>) -> Result<Vec<i128>, StreamVaultError>` in `stream-vault` so a recipient can withdraw all available funds from up to 10 streams in one transaction.
- **Acceptance Criteria:**
  - Enforces a max batch size constant (e.g., `MAX_BATCH_SIZE = 10`) to bound Soroban ledger footprint.
  - Verifies `recipient.require_auth()` once and checks every stream belongs to `recipient`.
  - Preserves CEI ordering and emits `StreamWithdrawn` per withdrawn stream.
  - Unit tests cover multi-stream claims, unauthorized stream in batch, and batch-size limit error.

### 5. `[feat]: Add recipient transferability (transfer_stream_recipient) with opt-in flag`
- **Labels:** `enhancement`
- **Scope:** Allow a stream's `recipient` to transfer their stream rights to a new address (updating `RecipientStreams` indexes and `stream.recipient`) when `transferable: bool` is enabled on creation.
- **Acceptance Criteria:**
  - Rejects transfer if `transferable == false`, stream is `Canceled`/`Completed`, or `new_recipient == sender`.
  - Emits `StreamRecipientTransferred` event.
  - Updates `RecipientStreams` index cleanly for both old and new recipients.
  - Full unit test coverage for allowed and rejected transfers.

### 6. `[feat]: Add paginated stream query helpers for senders and recipients`
- **Labels:** `enhancement`
- **Scope:** Add `get_sender_streams_paginated(env, sender, offset: u32, limit: u32)` and `get_recipient_streams_paginated(...)` to prevent oversized return payloads for heavy treasury accounts.
- **Acceptance Criteria:**
  - Handles `offset >= len`, `limit == 0`, and `offset + limit > len` safely without panics.
  - Caps maximum page size (e.g., `MAX_PAGE_SIZE = 50`).
  - Unit tests verify pagination boundaries across 0, 1, and 25 streams.

### 7. `[feat]: Implement batch_create_streams for payroll disbursements`
- **Labels:** `enhancement`
- **Scope:** Add `batch_create_streams` accepting a `Vec<StreamParams>` so DAOs and employers can fund a full monthly payroll run in a single Soroban transaction with one aggregated token transfer per token or per entry.
- **Acceptance Criteria:**
  - Enforces `MAX_BATCH_SIZE` and validates every entry atomically.
  - Single `sender.require_auth()` check.
  - Unit tests verify atomic rollback if any single entry has an invalid schedule or zero amount.

### 8. `[feat]: Add explicit dust-sweep entrypoint for revenue-splitter pools`
- **Labels:** `enhancement`
- **Scope:** When integer floor division leaves 1–31 stroops of rounding dust in `revenue-splitter`, allow the pool `creator` to sweep unallocatable dust after all recipients have claimed their entitled shares.
- **Acceptance Criteria:**
  - Strictly computes exact unallocatable dust (`total_deposited - sum(entitled_i)`) so no recipient's claimable share can ever be touched.
  - Emits `DustSwept` event.
  - Unit tests prove recipients still receive 100% of their entitled shares before and after dust sweep.

### 9. `[feat]: Add admin two-step ownership transfer (propose_admin / accept_admin)`
- **Labels:** `security`, `enhancement`
- **Scope:** Replace single-step admin rotation with a safe two-step `propose_admin` + `accept_admin` handshake in `stream-vault` to prevent accidental bricking via mistyped addresses.
- **Acceptance Criteria:**
  - Stores `pending_admin: Option<Address>` in instance storage.
  - Only current admin can propose; only `pending_admin` can accept.
  - Emits `AdminProposed` and `AdminTransferred` events with full unit tests.

---

## High Complexity (`200 pts`)

### 10. `[feat]: Add milestone-based tranche vesting curves alongside linear streams`
- **Labels:** `enhancement`, `architecture`
- **Scope:** Support discrete milestone schedules (`Vec<Milestone { timestamp: u64, amount: i128 }>`) in `stream-vault` for grant tranches and contractor deliverables (where `sum(milestone.amount) == total_amount` and timestamps are strictly ascending).
- **Acceptance Criteria:**
  - Validates ascending timestamps, positive tranche amounts, and exact sum equality.
  - Integrates seamlessly with `withdraw`, `cancel_stream`, and `pause_stream`.
  - Preserves exact conservation invariant across partial withdrawals and early cancellation.
  - Comprehensive unit tests covering multi-tranche schedules and edge cases.

### 11. `[feat]: Composable cross-contract integration — stream directly into a revenue-splitter pool`
- **Labels:** `enhancement`, `cross-contract`
- **Scope:** Add a composable bridge (`withdraw_to_splitter` or receiver hook) allowing a `stream-vault` stream's vested tokens to be pulled directly into a `revenue-splitter` pool via cross-contract invocation (`deposit`) in one atomic call.
- **Acceptance Criteria:**
  - Cross-contract integration test registers both `StreamVaultContract` and `RevenueSplitterContract` in the same `Env`.
  - Verifies end-to-end flow: employer streams USDC → splitter pool receives funds → 3 team members claim proportional shares with zero lost stroops.
  - Documents cross-contract auth and footprint behavior in `docs/ARCHITECTURE.md`.

### 12. `[security]: Add property-based / randomized invariant test suite for vesting & cancel math`
- **Labels:** `security`, `testing`
- **Scope:** Add deterministic fuzz/property tests (using `proptest` or seeded pseudo-random scenarios in `dev-dependencies`) exercising thousands of random combinations of `(total_amount, start, cliff, end, pauses, partial_withdrawals, top_ups, cancel_time)` in `stream-vault` and multi-deposit claims in `revenue-splitter`.
- **Acceptance Criteria:**
  - Proves across >= 1,000 randomized scenarios:
    1. `withdrawn + recipient_payout + sender_refund == total_amount`
    2. `vested(t1) <= vested(t2)` for all `t1 <= t2`
    3. Contract token balance always equals exact remaining unwithdrawn liability
    4. Zero panics or arithmetic overflows across extreme `i128` amounts (e.g., `10^18` stroops).
