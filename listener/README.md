# Listener

## Overview

Ingress service that discovers all program-related signatures and marks them dirty for processing.

## Responsibilities

- Use `getSignaturesForAddress` to fetch transaction signatures for the program ID.
- Insert signatures into the `signatures` table with `dirty = TRUE`.
- Stay lightweight and idempotent; it does not parse transactions.

## Design Decisions

- `getSignaturesForAddress` for simplicity and broad RPC compatibility.
- Multiple listeners/backfills can run in parallel because inserts are idempotent.
- Focused on ingestion only: the listener guarantees coverage so the indexer can fetch complete data later.

## Notes

- Listener does not enforce ordering; ordering is handled downstream.
- Stale dirty signatures are surfaced via the web health endpoint.
