CREATE TABLE IF NOT EXISTS signatures (
  signature TEXT PRIMARY KEY,
  dirty BOOLEAN NOT NULL,
  error_message TEXT,
  created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS raw_events (
  signature TEXT NOT NULL,
  idx INTEGER NOT NULL,
  seed TEXT NOT NULL,
  event_type INTEGER NOT NULL,
  raw_data JSONB NOT NULL,
  PRIMARY KEY (signature, idx)
);

CREATE TABLE IF NOT EXISTS escrows (
  seed TEXT PRIMARY KEY,
  depositor TEXT NOT NULL,
  recipient TEXT NOT NULL,
  amount_lamports BIGINT NOT NULL,
  created_at TIMESTAMP NOT NULL,
  cancelled_at TIMESTAMP,
  withdrawn_at TIMESTAMP
);

CREATE TABLE IF NOT EXISTS backfill_state (
  id INTEGER PRIMARY KEY,
  start_signature TEXT,
  start_slot BIGINT,
  end_signature TEXT,
  end_slot BIGINT
);

ALTER TABLE signatures
  ADD COLUMN IF NOT EXISTS created_at TIMESTAMP NOT NULL DEFAULT NOW();
