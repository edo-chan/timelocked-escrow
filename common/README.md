# Common

## Overview

Shared types and constants used across crates to keep program, indexer, and web aligned.

## Design Decisions

- Single source for event types and discriminators to avoid drift between on-chain and off-chain logic.
- `RawEvent` models are stable JSON contracts used by the indexer and the web API.
