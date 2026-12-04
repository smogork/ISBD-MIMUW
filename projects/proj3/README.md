# proj3

## Build

```sh
make
```

Builds the native binary `target/release/proj3`.

```sh
make docker
```

Builds the image. Run it from `projects/proj3`, needs `../proj2`.

## Run

```sh
make run
```

Starts the container on port 8080. The server runs as the unprivileged user `db`.

- `proj3/data` is mounted read-only at `/data`. COPY takes paths inside the container, `/data/users.csv` (header `id,name,city`). Use another directory with `make run DATA=/path/to/csvs`; for the PIT suite use `make run DATA=$PWD/../../pit`.
- The named volume `isbd-db` is mounted at `/db`, which holds the persistent metastore and the table data files. Reset it with `docker volume rm isbd-db`.

## Without Docker

```sh
cargo run --release -- [db_dir] [port]
```
