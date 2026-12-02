# tiny-serve

A small HTTP server that serves static files.

## Usage

```sh
docker build -f dockerfile -t tiny-serve .
docker run --rm -p 3000:3000 tiny-serve
```

It serves the `html` directory at `http://localhost:3000`.

## Options

| Short | Long | Description | Default |
|---|---|---|---|
| `-h` | `--host` | Host | `0.0.0.0` |
| `-p` | `--port` | Port | `3000` |
| `-d` | `--publish` | Directory to serve | `html` |
| `-C` | `--no-compression` | Disable gzip compression | Enabled |

To serve another directory, mount it.

```sh
docker run --rm -p 3000:3000 -v "$(pwd)/dist:/dist" tiny-serve --publish /dist
```

## Tested Environment

Tested on macOS with Apple Silicon and Colima.

Other environments have not been tested.