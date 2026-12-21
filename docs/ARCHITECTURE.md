# Architecture — `soroban-stream-vault`

`soroban-stream-vault` is a two-contract Soroban workspace designed for composable, non-custodial SEP-41 token flows on Stellar:

1. **`stream-vault`** — Linear payment streaming and cliff vesting with pause/resume, top-up, and fair early cancellation.
2. **`revenue-splitter`** — O(1) pull-based multi-recipient revenue splitting using basis-point allocations (`10,000 bps = 100%`).

---

## 1. Stream Lifecycle State Machine (`stream-vault`)

```mermaid
stateDiagram-v2
    [*] --> Active : create_stream()
    Active --> Paused : pause_stream() [cancelable]
    Paused --> Active : resume_stream()
    Active --> Completed : withdraw() [remaining == 0]
    Paused --> Completed : withdraw() [remaining == 0]
    Active --> Canceled : cancel_stream() [cancelable]
    Paused --> Canceled : cancel_stream() [cancelable]
    Canceled --> [*]
    Completed --> [*]
```

### Vesting & Pause Continuity Math
Given a stream with `(start_time, cliff_time, end_time, total_amount)` and cumulative `total_paused_duration`:

1. **Reference Time:** When `status == Paused`, `ref_time = paused_at`; otherwise `ref_time = ledger.timestamp()`.
2. **Active Elapsed Time:**
   - If `ref_time <= start_time`, `vested = 0`.
   - Otherwise `active_elapsed = (ref_time - start_time).saturating_sub(total_paused_duration)`.
3. **Cliff Gate:** If `active_elapsed < (cliff_time - start_time)`, `vested = 0`.
4. **Linear Curve:**
   - If `active_elapsed >= (end_time - start_time)`, `vested = total_amount`.
   - Otherwise `vested = (total_amount * active_elapsed) / (end_time - start_time)`.

When `resume_stream()` is invoked at `now`, only the portion of the pause after `start_time` is added to `total_paused_duration`:
```text
pause_delta = if now <= start_time { 0 } else { now - max(paused_at, start_time) }
```
This ensures zero phantom accrual while paused and seamless continuity upon resume.

---

## 2. Pull-Based Splitting Math (`revenue-splitter`)

Instead of pushing tokens in a loop on deposit (which risks exceeding Soroban CPU/footprint budgets or failing if a single recipient has a frozen trustline), `revenue-splitter` uses cumulative pull accounting:

- **`deposit()`** increments `pool.total_deposited` and transfers tokens into the contract in **O(1)** storage writes.
- **`claim()`** computes each recipient's cumulative entitlement:
  ```text
  entitled  = (pool.total_deposited * share_bps) / 10_000
  claimable = entitled - claimed[pool_id, recipient]
  ```
- Integer floor division guarantees $\sum \text{entitled}_i \le \text{total\_deposited}$, so the pool is always solvent regardless of deposit divisibility.

---

## 3. Storage Layout & State Archival TTLs

| Contract | Storage Tier | Key | Purpose | TTL Policy |
|---|---|---|---|---|
| `stream-vault` | Instance | `DataKey::Config` | `admin`, `paused`, `stream_count` | Extended to ~30d when < ~7d |
| `stream-vault` | Persistent | `DataKey::Stream(id)` | Full `Stream` record | Extended to ~60d when < ~14d |
| `stream-vault` | Persistent | `DataKey::SenderStreams(addr)` | Sender stream ID index | Extended to ~60d when < ~14d |
| `stream-vault` | Persistent | `DataKey::RecipientStreams(addr)` | Recipient stream ID index | Extended to ~60d when < ~14d |
| `revenue-splitter` | Instance | `DataKey::PoolCount` | Monotonic pool counter | Extended to ~30d when < ~7d |
| `revenue-splitter` | Persistent | `DataKey::Pool(id)` | `SplitPool` & recipient table | Extended to ~60d when < ~14d |
| `revenue-splitter` | Persistent | `DataKey::Claimed(id, addr)` | Cumulative claimed amount | Extended to ~60d when < ~14d |

---

## 4. Core Security Invariants
- **Strict CEI Ordering:** Persistent state is updated before every external `TokenClient::transfer` call.
- **Explicit Auth:** Every mutating entrypoint invokes `require_auth()` on the exact authorized principal (`admin`, `sender`, `recipient`, `creator`, or `depositor`).
- **Checked Arithmetic:** All balance, timestamp, and basis-point math uses `checked_*` / `saturating_*` operations with explicit `#[contracterror]` codes.
- **No Locked Funds on Vault Pause:** Admin `set_vault_paused(true)` halts new stream creation only; recipients can always withdraw accrued balances from existing streams.
