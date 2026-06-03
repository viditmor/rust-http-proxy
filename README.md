# rust-http-proxy

A lightweight, async HTTP/1.1 reverse proxy built from scratch in Rust using [Tokio](https://tokio.rs/) and [Hyper](https://hyper.rs/).

Forwards incoming HTTP requests to a configured upstream server, streaming responses back to the client — mirroring the core mechanics of production-grade proxy infrastructure.

## Features

- **Async I/O** — fully non-blocking via Tokio's async runtime
- **HTTP/1.1** — proper keep-alive, header parsing, body forwarding
- **Hop-by-hop header stripping** — RFC 7230 §6.1 compliant (strips `Connection`, `Transfer-Encoding`, etc.)
- **Path + query forwarding** — full URI pass-through to upstream
- **Structured logging** — per-request tracing via `tracing` crate
- **CLI configuration** — listen address and upstream target configurable at runtime

## Architecture

```
Client ──► TcpListener (Tokio)
               │
               ▼
         HTTP/1.1 Parser (Hyper)
               │
               ▼
         handle_request()
          ├── resolve_upstream()   ← router.rs: builds upstream URI
          ├── strip hop-by-hop headers
          ├── forward body bytes
               │
               ▼
         Hyper HTTP Client ──► Upstream Server
               │
               ▼
         Stream response back to client
```

## Usage

### Prerequisites

- [Rust](https://rustup.rs/) 1.70+

### Build & Run

```bash
# Clone
git clone https://github.com/viditmor/rust-http-proxy
cd rust-http-proxy

# Build (release)
cargo build --release

# Run — listens on :8080, forwards to :3000
./target/release/rust-http-proxy --listen 127.0.0.1:8080 --target http://127.0.0.1:3000
```

### Options

```
Options:
  -l, --listen <LISTEN>      Address to listen on [default: 127.0.0.1:8080]
  -t, --target <TARGET>      Upstream target URL [default: http://127.0.0.1:3000]
      --log-level <LEVEL>    Log level: trace, debug, info, warn, error [default: info]
  -h, --help                 Print help
  -V, --version              Print version
```

### Example

Start a simple upstream (e.g. Python's built-in server on port 3000):

```bash
python3 -m http.server 3000
```

Then start the proxy:

```bash
cargo run -- --listen 127.0.0.1:8080 --target http://127.0.0.1:3000
```

Now requests to `:8080` are forwarded to `:3000`:

```bash
curl http://127.0.0.1:8080/
```

### Run Tests

```bash
cargo test
```

## What I Learned

- **Rust ownership & borrowing** — managing lifetimes across async task boundaries
- **Tokio async runtime** — spawning tasks per connection, non-blocking I/O
- **Hyper internals** — HTTP/1.1 framing, body streaming, connection lifecycle
- **Hop-by-hop headers** — why connection-specific headers must be stripped at proxy boundaries (RFC 7230)
- **Performance tradeoffs** — zero-copy body forwarding, connection reuse, keep-alive semantics

## Project Structure

```
src/
├── main.rs      — CLI parsing, server startup
├── config.rs    — Runtime configuration struct
├── proxy.rs     — Core proxy logic: accept → forward → respond
└── router.rs    — URI resolution: maps incoming path to upstream URL
```

## License

MIT
