# win-trader / contracts

Soroban smart contracts (Rust) for the wintrader perpetual DEX, plus the
generated TypeScript bindings and protocol TS libraries that the rest of the
system consumes from npm.

> **Not audited.** An audit is in progress. The mainnet soft launch runs these
> contracts with small limits; anyone who trades or deposits does so at their
> own risk. See [`docs/plan/mainnet-softlaunch.md`](docs/plan/mainnet-softlaunch.md).

This is one of four repos:

- **contracts** (this repo) — contracts + publishes `@win-trader/{bindings,config,protocol-math,protocol-clients}`
- **offchain** — indexer · keeper · simulation · publishes `@win-trader/data`
- **oracles** — CEX / third-party price publishers
- **app** — API (Bun + Hono) + frontend

## Layout

- `contracts/` — Rust workspace: protocol contracts plus one `shared` crate for constants, types, events, and contract interfaces
- `mocks/` — `mock-token`, `mock-oracle` (test-only contracts)
- `packages/bindings/` — `@win-trader/bindings`: generated TS clients (one per contract), produced by `make bind`
- `packages/protocol-math/` — `@win-trader/protocol-math`: pure TS mirror of on-chain math (quotes, fees, PnL, liquidation price), no network calls
- `packages/protocol-clients/` — `@win-trader/protocol-clients`: helpers to instantiate a binding against a network + signer
- `packages/config/` — `@win-trader/config`: network/address registry (`addresses.json`) + protocol constants
- `scripts/` — deploy and admin scripts (deploy, upgrade, add-market, provision-keys); `scripts/lib/protocol.sh` holds the network parameters and config JSON they share

## Prerequisites

- Rust 1.98.1 with the `wasm32v1-none` target (pinned in `rust-toolchain.toml`), and the `stellar` CLI 27.0.0 (pinned in the Makefile; it bundles the WASM optimizer)
- Node ≥ 18 and `pnpm`

## Common commands

Contracts (Rust):

- `make build` — compile contracts to WASM
- `make optimize` — optimize the WASM with `stellar contract optimize`, then fail if any contract exceeds the 131,072-byte network limit
- `make repro` — the canonical build: the same steps inside a pinned `rust:1.98.1` Linux image (needs Docker), output in `target/repro/`. Byte-identical to CI. Host builds differ by platform (Apple-silicon and x86-64 Linux order functions differently), so audited and deployed hashes come from this target, and testnet/mainnet deploys and upgrades use it automatically.
- `make check` — type-check the Rust workspace
- `make bind` — `optimize` + generate and build the TS bindings into `packages/bindings/`

TS packages:

- `pnpm install`
- `pnpm -r build` — builds `config`, `protocol-math`, `protocol-clients`, and the bindings
- `pnpm -r typecheck`

Local network + deploy:

- `make up` / `make down` / `make reset` — local Stellar network
- `make deploy` / `make deploy-testnet` / `make deploy-mainnet` — deploy and record addresses. Local deploys the mock oracle and mock token. Testnet and mainnet deploy the in-house `cex-feed` unless `PRICE_FEED_ADDR` names an existing SEP-40 feed. Mainnet also needs `ASSET_ADDR` (the USDC SAC) and `UPGRADER_ADDR`, `PAUSER_ADDR`, `UNPAUSER_ADDR`, `ORACLE_ADDR`, `PROTOCOL_ADDR`, none of which may be the admin
- `make deploy-testnet-full` — provision testnet keys, then deploy the core contracts
- `make upgrade-propose` / `make upgrade-execute` — timelocked upgrade in two steps (set `NETWORK_KEY`, and `UPGRADE_SOURCE` to the UPGRADER identity)
- `make add-market SYMBOL=…` — register a market the price feed already serves

The fee and vault rewrite requires a fresh deployment. Its economic state is
not compatible with contracts deployed before the request router was added.

## Publishing

`@win-trader/bindings`, `@win-trader/protocol-math`, `@win-trader/protocol-clients`,
and `@win-trader/config` publish to **public npm**. Bump the version in the relevant
`package.json`, then push a `v*` tag (or run the **publish** workflow manually).
CI builds and publishes via the `NPM_TOKEN` repo secret. Already-published versions
are skipped, so re-running is safe.

## Addresses

`make deploy*` records contract addresses in two places:

- `deployments/<network>.json` — the **canonical** per-network artifact that
  off-chain services inject at runtime via the `ADDRESSES_JSON` env var (a path
  to the file). A testnet deploy refreshes only `deployments/testnet.json`.
- `packages/config/addresses.json` — the combined all-networks file shipped in
  `@win-trader/config` as the local-dev fallback.

`scripts/split-deployments.sh <network>` regenerates a network's file from
`addresses.json`; the deploy scripts call it automatically. A service sets
`NETWORK` + `ADDRESSES_JSON=…/deployments/<network>.json`; with neither set, the
config loader falls back to the in-package combined file.

## Testnet deployment handoff

Run the on-chain testnet deploy from this repo:

```bash
make deploy-testnet-full
```

This deploys the in-house `cex-feed` with the `binance-oracle` and
`kucoin-oracle` identities as publishers. Set `PRICE_FEED_ADDR` to use an
existing SEP-40 feed instead. The in-repo mock oracle is local-only.

That produces:

- `deployments/testnet.json` — copy this to the VPS beside each Docker stack
  as `deployments/testnet.json`.
- `.env.testnet` — contains generated service secrets. Copy only the values the
  service needs into the sibling repo `.env.testnet` files:
  `KEEPER_SECRET` for `offchain`, and `BINANCE_ORACLE_SECRET` /
  `KUCOIN_ORACLE_SECRET` for `oracles`.

Do not commit `.env.testnet`.
