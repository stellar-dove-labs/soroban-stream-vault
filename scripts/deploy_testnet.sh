#!/usr/bin/env bash
set -euo pipefail

# Deploy both Soroban Stream Vault contracts to Stellar Testnet.
# Usage:
#   IDENTITY=deployer ./scripts/deploy_testnet.sh

IDENTITY="${IDENTITY:-stream-vault-deployer}"
NETWORK="${NETWORK:-testnet}"

echo "==> Checking Stellar CLI..."
stellar --version

echo "==> Building optimized Soroban WASM artifacts..."
stellar contract build

if ! stellar keys address "$IDENTITY" >/dev/null 2>&1; then
  echo "==> Generating and funding Testnet identity: $IDENTITY"
  stellar keys generate "$IDENTITY" --network "$NETWORK" --fund
fi

DEPLOYER_ADDR="$(stellar keys address "$IDENTITY")"
echo "==> Deployer address: $DEPLOYER_ADDR"

echo "==> Deploying stream-vault contract..."
STREAM_VAULT_ID="$(
  stellar contract deploy \
    --wasm target/wasm32v1-none/release/stream_vault.wasm \
    --source "$IDENTITY" \
    --network "$NETWORK"
)"
echo "    STREAM_VAULT_ID=$STREAM_VAULT_ID"

echo "==> Initializing stream-vault with admin=$DEPLOYER_ADDR..."
stellar contract invoke \
  --id "$STREAM_VAULT_ID" \
  --source "$IDENTITY" \
  --network "$NETWORK" \
  -- \
  initialize \
  --admin "$DEPLOYER_ADDR"

echo "==> Deploying revenue-splitter contract..."
REVENUE_SPLITTER_ID="$(
  stellar contract deploy \
    --wasm target/wasm32v1-none/release/revenue_splitter.wasm \
    --source "$IDENTITY" \
    --network "$NETWORK"
)"
echo "    REVENUE_SPLITTER_ID=$REVENUE_SPLITTER_ID"

echo ""
echo "Deployment complete!"
echo "  Network:          $NETWORK"
echo "  Admin / Deployer: $DEPLOYER_ADDR"
echo "  stream-vault:     $STREAM_VAULT_ID"
echo "  revenue-splitter: $REVENUE_SPLITTER_ID"
