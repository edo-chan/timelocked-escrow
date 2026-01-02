# Program

## Overview

Anchor-based escrow program that owns the on-chain state and emits events for off-chain indexing.

## Responsibilities

- Create, withdraw, and cancel escrow accounts.
- Enforce time locks and signer constraints.
- Emit deterministic events for every state change.

## Design Decisions

- Seed-based escrow addresses: the depositor/recipient/seed tuple makes escrow PDAs non-predictable, which reduces account-sniping risk.
- Minimal account footprint: the escrow account stores only what is needed (participants, amount, unlock time, seed, bump) to keep rent and compute low.
- Single-step instructions: each instruction is self-contained so transactions are simple to compose and inspect.
- Event emission over account polling: off-chain systems read transactions rather than relying on live accounts, which makes account closing safe for indexing.

## Notes

- Instruction discriminators are shared via `common` to keep program and indexer aligned.
- All timestamps are on-chain Clock values, not client time.
