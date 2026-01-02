# CLI

## Overview

Command-line interface for interacting with the program and the web API.

## Responsibilities

- Build and submit program transactions (create/withdraw/cancel).
- Call web endpoints for list/get/stats/events/health.

## Design Decisions

- Interactive menus for ease of use.
- Configurable RPC and web URLs via `RPC_URL` and `WEB_URL`.
- Blocking HTTP requests to keep the CLI simple and dependency-light.
