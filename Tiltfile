POSTGRES_CONTAINER = "timelocked-escrow-postgres"
POSTGRES_IMAGE = "postgres:15"
POSTGRES_USER = "postgres"
POSTGRES_PASSWORD = "postgres"
POSTGRES_DB = "timelocked_escrow"
POSTGRES_DATA_DIR = "data"
POSTGRES_URL = "postgres://{}:{}@localhost:5432/{}".format(
    POSTGRES_USER,
    POSTGRES_PASSWORD,
    POSTGRES_DB,
)

local_resource(
    "reset_db",
    cmd=(
        "sh -c '"
        + "docker rm -f {} || true; ".format(POSTGRES_CONTAINER)
        + "rm -rf {}; mkdir -p {}; '".format(
            POSTGRES_DATA_DIR, POSTGRES_DATA_DIR
        )
    ),
    serve_cmd=(
        "sh -c '"
        + "docker run --rm --name {} ".format(POSTGRES_CONTAINER)
        + "-e POSTGRES_USER={} ".format(POSTGRES_USER)
        + "-e POSTGRES_PASSWORD={} ".format(POSTGRES_PASSWORD)
        + "-e POSTGRES_DB={} ".format(POSTGRES_DB)
        + "-e PGDATA=/data "
        + "-v \"$(pwd)/{}:/data\" ".format(POSTGRES_DATA_DIR)
        + "-p 5432:5432 "
        + POSTGRES_IMAGE
        + " & pid=$!; "
        + "until docker exec {} pg_isready -U {} -d {}; do sleep 1; done; ".format(
            POSTGRES_CONTAINER, POSTGRES_USER, POSTGRES_DB
        )
        + "DATABASE_URL={} cargo sqlx migrate run --source migrations; ".format(
            POSTGRES_URL
        )
        + "wait $pid'"
    ),
    deps=["migrations"],
)

local_resource(
    "listener",
    cmd="true",
    serve_cmd="cargo run --manifest-path listener/Cargo.toml",
    resource_deps=["reset_db"],
)

local_resource(
    "backfill",
    cmd="cargo run --manifest-path backfill/Cargo.toml",
    resource_deps=["reset_db"],
    trigger_mode=TRIGGER_MODE_MANUAL,
)

local_resource(
    "indexer",
    cmd="true",
    serve_cmd="cargo run --manifest-path indexer/Cargo.toml",
    resource_deps=["reset_db"],
)

local_resource(
    "web",
    cmd="true",
    serve_cmd="cargo run --manifest-path web/Cargo.toml",
    resource_deps=["reset_db"],
)
