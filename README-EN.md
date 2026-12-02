# tiny-serve

A small HTTP server that serves static files.

## Usage

```sh
cargo run
```

By default, it listens at `http://0.0.0.0:3000` and serves the `html` directory.

```sh
cargo run -- --host 127.0.0.1 --port 8080 --publish dist
```

## Options

| Short | Long | Description | Default |
|---|---|---|---|
| `-h` | `--host` | Host | `0.0.0.0` |
| `-p` | `--port` | Port | `3000` |
| `-d` | `--publish` | Directory to serve | `html` |
| `-C` | `--no-compression` | Disable gzip compression | Enabled |