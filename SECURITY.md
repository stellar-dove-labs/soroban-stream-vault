# Security Policy

## Scope
`soroban-stream-vault` handles on-chain SEP-41 token custody (such as USDC and wrapped XLM) on Stellar Soroban. Security is our highest priority.

## Reporting a Vulnerability
Please **do not** open a public GitHub issue for security vulnerabilities.

Instead, report potential vulnerabilities privately via:
1. **GitHub Private Vulnerability Reporting** under the **Security → Advisories → Report a vulnerability** tab of `stellar-dove-labs/soroban-stream-vault`.
2. Include:
   - Affected contract and function(s)
   - Detailed reproduction steps or a failing `cargo test` proof-of-concept
   - Impact assessment (fund loss, DoS, auth bypass, TTL expiration griefing, rounding exploit)
   - Suggested remediation (if known)

## Response Timeline
- **Acknowledgement:** Within 48 hours.
- **Initial Triage:** Within 5 business days.
- **Fix & Coordinated Disclosure:** As soon as a tested patch is verified.

## Security Design Invariants
All changes must preserve these core invariants:
- `withdrawn_amount <= total_amount` at all times.
- Total outflows across `withdraw` and `cancel_stream` never exceed `total_amount`.
- Every state-mutating entrypoint verifies caller authorization via `Address::require_auth()`.
- Token transfers occur strictly after internal state updates (Checks-Effects-Interactions).
- No unchecked integer arithmetic on balances, elapsed durations, or basis-point shares.
