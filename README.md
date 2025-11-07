# apxy

A simple, lightweight reverse proxy with URL parameter or header authentication.

## Features

- 🚀 Simple reverse proxy for any web service
- 🔒 Optional authentication via URL parameter or header
- 📦 Zero configuration files needed
- ⚡ Static binary, minimal dependencies
- 🎯 Cross-platform: ARM64, AMD64

## Installation

### Via Cargo

```bash
cargo install apxy
```

### Via curl (Quick Install)

```bash
# Linux/macOS ARM64
curl -L https://github.com/YOUR_USERNAME/apxy/releases/latest/download/apxy-aarch64-unknown-linux-musl -o apxy
chmod +x apxy
sudo mv apxy /usr/local/bin/

# Linux AMD64
curl -L https://github.com/YOUR_USERNAME/apxy/releases/latest/download/apxy-x86_64-unknown-linux-musl -o apxy
chmod +x apxy
sudo mv apxy /usr/local/bin/

# macOS ARM64
curl -L https://github.com/YOUR_USERNAME/apxy/releases/latest/download/apxy-aarch64-apple-darwin -o apxy
chmod +x apxy
sudo mv apxy /usr/local/bin/

# macOS AMD64
curl -L https://github.com/YOUR_USERNAME/apxy/releases/latest/download/apxy-x86_64-apple-darwin -o apxy
chmod +x apxy
sudo mv apxy /usr/local/bin/
```

## Usage

### Basic Proxy (No Authentication)

```bash
apxy --target http://localhost:3000
```

This will start a proxy on port 8080 that forwards all requests to `http://localhost:3000`.

### With Authentication

```bash
apxy --target http://localhost:3000 --auth-token mysecrettoken
```

Now clients must provide the token either as:

**URL Parameter:**

```bash
curl http://localhost:8080/api/data?token=mysecrettoken
```

**Header:**

```bash
curl -H "X-Auth-Token: mysecrettoken" http://localhost:8080/api/data
```

### Custom Port

```bash
apxy --port 9000 --target http://localhost:3000
```

### Full Example

```bash
apxy \
  --port 8080 \
  --target http://localhost:3000 \
  --auth-token supersecret123
```

## Command Line Options

```
Options:
  -p, --port <PORT>              Port to listen on [default: 8080]
  -t, --target <TARGET>          Target URL to proxy to
  -a, --auth-token <AUTH_TOKEN>  Authentication token
  -h, --help                     Print help
  -V, --version                  Print version
```

## Use Cases

- Add authentication layer to existing services
- Quick reverse proxy for development
- Expose local services securely
- Simple API gateway

## Building from Source

```bash
git clone https://github.com/YOUR_USERNAME/apxy
cd apxy
cargo build --release
```

The binary will be at `target/release/apxy`.

## License

MIT
