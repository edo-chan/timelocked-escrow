# Indexer

## Overview

Transaction processor that turns signatures into raw events and materialized escrow state.

## Responsibilities

- Fetch transactions by signature.
- Parse program instructions into typed events.
- Persist raw events to `raw_events`.
- Update escrow snapshots in `escrows` on every relevant event.

## Design Decisions

- Event sourcing + snapshot: raw events are immutable, while `escrows` stores the latest state for fast queries.
- Transaction-based parsing: all data comes from transactions, so account closing does not impact indexing.
- Instruction filtering by discriminator: only create/withdraw/cancel are parsed; unknown discriminators are reported without failing the batch.
- Fetch and process are separable: the design allows splitting into independent fetch and parse stages later.

## Notes

- Unknown discriminators are tracked per signature for diagnosis.
- The indexer refreshes withdraw/cancel amounts by reading from existing escrow snapshots to keep event data complete.
