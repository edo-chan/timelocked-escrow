# Backfill

## Overview

Optional historical ingestion for older transactions not caught by the listener.

## Responsibilities

- Iterate oldest signatures using `before` cursors.
- Insert historical signatures into the `signatures` table.
- Update backfill checkpoints for restarts.

## Design Decisions

- Checkpointed backfill stores start/end signature + slot to allow resume.
- Compatible with concurrent listener runs (idempotent inserts).
