# Web

## Overview

Axum REST API that serves escrow and event data.

## Responsibilities

- Read from `escrows`, `raw_events`, and `signatures` to serve JSON APIs.
- Provide health checks that include indexer staleness.

## Design Decisions

- Handler-per-endpoint for readability.
- Model-per-table layout for clarity and ownership boundaries.
- Raw event parsing supports double-encoded JSON stored in `raw_events`.
- Tests cover each endpoint using isolated SQLx test databases.
