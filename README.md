# Timelocked Escrow Services

This repo hosts a Solana program plus a small set of Rust services that listen, index, and serve data about escrow activity.

## Setup

Requirements:
- Rust toolchain (stable)
- Docker
- Tilt
- PostgreSQL client (`psql`) for inspection
- `sqlx-cli` for migrations (`cargo install sqlx-cli`)

Start the full stack (resets DB, runs migrations, and starts services) with `tilt up`:

```bash
tilt up
```

Run the CLI (interacts with the program + web API):

```bash
RPC_URL=... WEB_URL=http://localhost:3000 cargo run --manifest-path cli/Cargo.toml
```

Program ID:

```
7H32igLYq4yqqj7eAjEoou2hH1TSV8WuYMp93sETa9P4
```

## Logs

- Services use structured logging (`tracing`) with simple human-readable output by default.
- Listener logs ingestion volume and signature fetch progress.
- Indexer logs parsed event counts and records unknown instruction discriminators for debugging.
- Web logs request handling and uses the health endpoint to surface indexer staleness.

## Directory Walkthrough

- [`program/README.md`](program/README.md): Anchor program that owns escrow logic.
- [`common/README.md`](common/README.md): Shared types/constants used across crates.
- [`listener/README.md`](listener/README.md): Signature ingress that discovers transactions.
- [`indexer/README.md`](indexer/README.md): Transaction parser that materializes events + snapshots.
- [`backfill/README.md`](backfill/README.md): Optional historical ingestion.
- [`web/README.md`](web/README.md): Axum REST API over indexed data.
- [`cli/README.md`](cli/README.md): CLI for program + web interactions.

## Data Schema

```sql
CREATE TABLE signatures (
  signature TEXT PRIMARY KEY,
  dirty BOOLEAN NOT NULL,
  error_message TEXT,
  created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE raw_events (
  signature TEXT NOT NULL,
  idx INTEGER NOT NULL,
  seed TEXT NOT NULL,
  event_type INTEGER NOT NULL,
  raw_data JSONB NOT NULL,
  PRIMARY KEY (signature, idx)
);

CREATE TABLE escrows (
  seed TEXT PRIMARY KEY,
  depositor TEXT NOT NULL,
  recipient TEXT NOT NULL,
  amount_lamports BIGINT NOT NULL,
  created_at TIMESTAMP NOT NULL,
  cancelled_at TIMESTAMP,
  withdrawn_at TIMESTAMP
);

CREATE TABLE backfill_state (
  id INTEGER PRIMARY KEY,
  start_signature TEXT,
  start_slot BIGINT,
  end_signature TEXT,
  end_slot BIGINT
);
```

Notes:
- `raw_events.raw_data` stores serialized event JSON (stringified payload wrapped in JSONB).
- `escrows` is the latest snapshot, derived from events.

## Tradeoffs + Design Decisions

- Balanced development speed with quality by keeping services small, testable, and independently runnable.
- Crate-based development for a microservice feel, separate lifecycles, and flexible local iteration.
- Postgres for strong typing, JSONB storage, and queryable snapshots plus append-only events.
- SQLx for compile-time query checks, migrations, and offline query caching.
- Listener -> indexer pipeline separation to enable parallel ingestion, retries, or future sources.
- Event sourcing + snapshot balance: immutable raw events for auditability, plus `escrows` for fast reads.
- Clean/dirty queue: a signature is dirty until indexed, enabling robust retry behavior.
- Checkpointed backfill: start/end signatures and slots allow safe resumable historical ingestion.
- Transaction-derived data only: indexing remains correct even when accounts are closed.
- Idempotent inserts on signatures/events to support multi-worker and crash recovery.
- Deterministic parsing via instruction discriminators to avoid ambiguous data sources.
- Minimal on-chain state to reduce rent and compute costs.

## Listener

- Uses `getSignaturesForAddress` for simplicity and broad RPC compatibility.
- Multiple listener/backfill processes can run concurrently without conflicts.
- Focused on ingress: capture every relevant signature so downstream fetches are complete.

## Indexer

- Fetches transaction data (can be split into dedicated fetch + process stages later).
- Persists immutable events into `raw_events`.
- Updates escrow snapshots on change.
- Balances event sourcing with a clean, queryable final-state snapshot.

## Program

- Seed-based escrows reduce predictability and prevent easy account sniping.
- Instructions are minimal and self-contained.
- Account size is kept small to limit rent and compute overhead.

## CLI

- Simple UX to interact with the program and the web API.

## Web

- Straightforward Axum REST service.
- Models live under `web/src/model`.
- Each endpoint handler is in its own file for readability.
- Tests cover each endpoint using mock data.
