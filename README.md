# Fluffer

A lightweight HTTP server for system information aggregation written in Rust.

## Features

- Returns JSON-formatted system information via HTTP GET requests
- Configurable node name, uptime display, and process monitoring
- Aggregation mode to collect data from multiple nodes
- Systemd service integration
- Cross-platform compilation support (x86_64, ARM, x86)

## Building

### Prerequisites

Install Rust:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Compile for your platform

```bash
# For development (macOS/Linux)
cargo build --release

# For Linux x86_64
make build-linux

# For ARM 32-bit
rustup target add armv7-unknown-linux-gnueabihf
make build-arm

# For ARM 64-bit
rustup target add aarch64-unknown-linux-gnu
make build-arm64

# For x86 (32-bit)
rustup target add i686-unknown-linux-gnu
make build-x86
```

### Cross-compilation setup

For cross-compilation, you may need to install additional tools:

```bash
# Add targets
rustup target add x86_64-unknown-linux-gnu
rustup target add armv7-unknown-linux-gnueabihf
rustup target add aarch64-unknown-linux-gnu
rustup target add i686-unknown-linux-gnu

# Install cross-compilation toolchain (if needed)
cargo install cross
```

## Configuration

Configuration file: `/etc/fluffer/config.toml`

```toml
# Node name (default: short hostname)
node_name = "my-server"

# Show system uptime (default: true)
show_uptime = true

# List of process names to monitor (exact match)
process_list = ["nginx", "postgres", "redis-server"]

# List of nodes to aggregate (IP addresses or hostnames)
aggregate_list = ["192.168.1.10", "192.168.1.11"]

# Aggregation polling interval in seconds (10-3600, default: 300)
aggregate_run = 300
```

## Installation

### From tar.gz package

```bash
# Build the package
make tar_gz

# Extract and install
tar xzf fluffer-0.1.0-x86_64.tar.gz
cd fluffer
sudo ./install.sh
```

### Manual installation

```bash
sudo make install
sudo systemctl enable fluffer
sudo systemctl start fluffer
```

### RPM package

```bash
make rpm
sudo rpm -ivh ~/rpmbuild/RPMS/x86_64/fluffer-0.1.0-1.*.rpm
```

## Usage

### Standard mode

Access node information:
```bash
curl http://localhost:7111/
```

Response:
```json
{
  "node_name": "server1",
  "uptime": "5d 3h 42m",
  "processes": {
    "nginx": "1234,5678",
    "postgres": "9012"
  }
}
```

### Aggregator mode

When `aggregate_list` is configured:

```bash
# Full aggregated data
curl http://localhost:7111/aggregate

# Summary view
curl http://localhost:7111/summary
```

## Environment Variables

- `FLUFFER_CONFIG`: Path to configuration file (default: `/etc/fluffer/config.toml`)
- `FLUFFER_PORT`: TCP port to listen on (default: `7111`)

## Service Management

```bash
# Start service
sudo systemctl start fluffer

# Stop service
sudo systemctl stop fluffer

# Check status
sudo systemctl status fluffer

# View logs
sudo journalctl -u fluffer -f
```
