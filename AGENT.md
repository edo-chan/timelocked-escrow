Instructions:
- After building the CLI, always copy the binary to the repo root as `program-cli` and run it unless the user says not to.
- Backfill SQL must use `sqlx::query!`; after changing backfill queries, run `cargo sqlx prepare` from `backfill/` and commit the `.sqlx/` output.
