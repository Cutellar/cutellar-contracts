# Cutellar Contracts

[![CI](https://github.com/majormaxx/cutellar-contracts/actions/workflows/ci.yml/badge.svg)](https://github.com/majormaxx/cutellar-contracts/actions/workflows/ci.yml)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.81+-orange.svg)](https://www.rust-lang.org/)
[![Soroban](https://img.shields.io/badge/Soroban-SDK%2027.0-9B59B6.svg)](https://soroban.stellar.org/)

On-chain marketplace for digital asset licensing with automatic royalty distribution and derivative chain tracking on Stellar.

## Table of Contents

- [Overview](#overview)
- [Features](#features)
- [Architecture](#architecture)
- [Tech Stack](#tech-stack)
- [Project Structure](#project-structure)
- [Getting Started](#getting-started)
- [Contract Entry Points](#contract-entry-points)
- [Deployment](#deployment)
- [Contributing](#contributing)
- [License](#license)

## Overview

Cutellar is a protocol for listing, licensing, and trading digital assets on Stellar. Authors list assets with configurable license tiers (personal, commercial, enterprise). Buyers purchase licenses, and when derivative works are sold, royalties flow back to original creators automatically through the on-chain derivative chain.

The protocol handles: asset listing with metadata, tiered licensing, buy and sell flows, a negotiation system via offers, derivative royalty enforcement, admin controls with two-step transfer, and a circuit breaker pause mechanism.

## Features

- **Asset Listing** - List digital assets with base price, currency, category, and up to 10 license tiers per asset
- **Tiered Licensing** - Configure license tiers with per-tier pricing (basis points), optional use limits, and duration windows
- **Derivative Royalties** - When a derivative is sold, a percentage of the sale price is routed to the parent asset author on-chain
- **Derivative Chain Tracking** - Full ancestry chain stored and queryable for any derivative asset
- **Buy and Sell** - Direct purchase at listed price with automatic fee and royalty calculation
- **Offer Negotiation** - Create, accept, reject, and withdraw offers on any active asset
- **License Verification** - On-chain lookup to check if an address holds a valid license for an asset
- **Admin Controls** - Two-step admin transfer, configurable protocol fee (capped at 50%), pause/unpause circuit breaker
- **Event Emissions** - Every state change emits a Soroban event for indexing and off-chain indexing

## Architecture

```
                            Cutellar Protocol
    +-------------------------------------------------------+
    |                                                       |
    |   Clients (SDK / CLI / Frontend)                      |
    |        |                                              |
    |        v                                              |
    |   +------------------------------------------+        |
    |   |        cutellar-core contract            |        |
    |   |                                          |        |
    |   |  +-----------+  +-------------------+    |        |
    |   |  | contract  |  | storage (persist) |    |        |
    |   |  +-----------+  +-------------------+    |        |
    |   |        |              |                  |        |
    |   |        v              v                  |        |
    |   |  +-----------+  +-------------------+    |        |
    |   |  |  events   |  |     types         |    |        |
    |   |  +-----------+  +-------------------+    |        |
    |   |                                          |        |
    |   +------------------------------------------+        |
    |                                                       |
    |   Stellar Network (persistent storage, Soroban VM)    |
    +-------------------------------------------------------+
```

The contract is split into four internal modules:

| Module | Purpose |
|--------|---------|
| `contract` | Public entry point logic, validation, orchestration |
| `storage` | All persistent storage reads and writes |
| `types` | Data structures, enums, error definitions |
| `events` | Soroban event emission helpers |

## Tech Stack

| Component | Technology |
|-----------|------------|
| Language | Rust (2021 edition) |
| Smart Contract Framework | Soroban SDK v27.0 |
| Target Blockchain | Stellar |
| Build Target | `wasm32v1-none` |
| License | GPL-3.0 |
| CI | GitHub Actions (fmt, clippy, tests, WASM build) |

## Project Structure

```
cutellar-contracts/
├── Cargo.toml                    # Workspace root
├── README.md
├── LICENSE                       # GPL-3.0
├── CONTRIBUTING.md
├── rustfmt.toml
├── .gitignore
├── .github/
│   ├── workflows/
│   │   └── ci.yml
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug.yml
│   │   └── feature.yml
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── dependabot.yml
└── contracts/
    └── cutellar-core/
        ├── Cargo.toml
        └── src/
            ├── lib.rs            # Module root + tests
            ├── contract.rs       # Entry points
            ├── storage.rs        # Persistent storage layer
            ├── types.rs          # Types, errors, data keys
            └── events.rs         # Event publishers
```

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (stable, 1.81+)
- [Stellar CLI](https://soroban.stellar.org/docs/getting-started/setup) (`stellar`)
- `wasm32v1-none` target

### Install Dependencies

```bash
rustup target add wasm32v1-none
```

### Build

```bash
cargo build --target wasm32v1-none --release --all
```

### Run Tests

```bash
cargo test --all
```

### Format and Lint

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

## Contract Entry Points

### Initialization

| Function | Auth | Description |
|----------|------|-------------|
| `initialize(admin, protocol_fee_bps)` | None | Set admin and protocol fee. One-time call. Max fee: 5000 bps (50%). |

### Admin

| Function | Auth | Description |
|----------|------|-------------|
| `transfer_admin(new_admin)` | Admin | Initiate two-step admin transfer. |
| `accept_admin()` | Pending admin | Complete admin transfer. |
| `set_fee(new_bps)` | Admin | Update protocol fee. Max 5000 bps. |
| `pause()` | Admin | Pause all mutating operations. |
| `unpause()` | Admin | Resume operations. |

### Assets

| Function | Auth | Description |
|----------|------|-------------|
| `list_asset(...)` | Author | List a new asset with price, currency, category, license tiers, royalty rate, metadata URI. |
| `list_derivative(...)` | Author | List a derivative of an existing asset. Royalty rate must not exceed parent's rate. |
| `delist_asset(owner, asset_id)` | Author | Mark an asset as delisted. |
| `get_asset(asset_id)` | None | Retrieve an asset record by ID. |
| `get_asset_count()` | None | Total number of listed assets. |

### Sales

| Function | Auth | Description |
|----------|------|-------------|
| `buy_asset(buyer, asset_id, license_tier_name)` | Buyer | Purchase a license at the listed tier price. Splits payment into platform fee, royalty, and author revenue. |
| `get_sale(sale_id)` | None | Retrieve a sale record by ID. |
| `get_sale_count()` | None | Total number of completed sales. |

### Offers

| Function | Auth | Description |
|----------|------|-------------|
| `create_offer(offerer, asset_id, amount, token)` | Offerer | Submit a purchase offer on an active asset. |
| `accept_offer(asset_owner, offer_id)` | Author | Accept an offer. Triggers sale and royalty distribution. |
| `reject_offer(asset_owner, offer_id)` | Author | Reject a pending offer. |
| `withdraw_offer(offerer, offer_id)` | Offerer | Withdraw a pending offer. |
| `get_offer(offer_id)` | None | Retrieve an offer by ID. |

### Queries

| Function | Auth | Description |
|----------|------|-------------|
| `verify_license(asset_id, buyer)` | None | Check if an address holds a valid license. |
| `get_derivative_chain(asset_id)` | None | Return the full ancestor chain for a derivative asset. |
| `get_protocol_fee_bps()` | None | Current protocol fee in basis points. |

## Deployment

### Testnet

```bash
# Build the WASM binary
cargo build --target wasm32v1-none --release

# Deploy to testnet
stellar contract deploy \
  --wasm target/wasm32v1-none/release/cutellar_core.wasm \
  --source <your-keypair> \
  --network testnet

# Initialize the contract
stellar contract invoke \
  --contract <contract-id> \
  --source <your-keypair> \
  --network testnet \
  -- initialize \
  --admin <admin-address> \
  --protocol-fee-bps 1500
```

### Mainnet

Follow the same steps with `--network mainnet` and ensure your admin key is backed up securely. The `initialize` function can only be called once, so verify parameters before deploying.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the contribution workflow, code standards, and PR process.

## License

This project is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE) for the full text.
