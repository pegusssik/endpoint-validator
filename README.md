# endpoint-validator

CLI utility and TCP daemon for validating IPv4 and IPv6 socket endpoints (`IP:PORT`).

## Capabilities

- Validates IPv4 (`127.0.0.1:8080`) and IPv6 (`[::1]:443`) endpoint syntax.
- Rejects empty inputs, out-of-range ports (`> 65535`), and port `0`.
- Runs either as an interactive CLI tool or as a newline-delimited TCP server.

## Build & Test

```bash
git clone https://github.com/pegusssik/endpoint-validator.git
cd endpoint-validator
cargo build --release
cargo test
```

## Usage

### Interactive Mode

```bash
cargo run --release
```

```text
Input IP:PORT (or exit):
127.0.0.1:8080
127.0.0.1:8080 (port: 8080)
```

### TCP Server Mode

```bash
cargo run --release -- --server 127.0.0.1:<PORT>
```

Connect with any TCP client (`nc` / `ncat`) and send `IP:PORT` lines:

```text
\$ ncat 127.0.0.1 <PORT>
[::1]:443
Ok: [::1]:443 443
127.0.0.1:0
Err: zero port
```

## Docker

```bash
docker build -t endpoint-validator .
docker run -d -p <PORT>:<PORT> endpoint-validator
```
