#!/bin/bash
set -e

# Check if running as root
if [ "$EUID" -ne 0 ]; then 
    echo "Please run as root (use sudo)"
    exit 1
fi

echo "Installing Fluffer..."

# Create fluffer user and group if they don't exist
if ! getent group fluffer >/dev/null; then
    echo "Creating fluffer group..."
    groupadd -r fluffer
fi

if ! getent passwd fluffer >/dev/null; then
    echo "Creating fluffer user..."
    useradd -r -g fluffer -d /var/lib/fluffer -s /sbin/nologin -c "Fluffer service user" fluffer
fi

# Install binary
echo "Installing binary to /usr/sbin/fluffer..."
install -m 0755 fluffer /usr/sbin/fluffer

# Create config directory and install config
echo "Installing configuration..."
mkdir -p /etc/fluffer
if [ ! -f /etc/fluffer/config.toml ]; then
    install -m 0644 config.toml.example /etc/fluffer/config.toml
    echo "Installed default config to /etc/fluffer/config.toml"
else
    echo "Config file already exists at /etc/fluffer/config.toml (not overwriting)"
fi

# Install systemd service
echo "Installing systemd service..."
install -m 0644 fluffer.service /usr/lib/systemd/system/fluffer.service

# Reload systemd
echo "Reloading systemd..."
systemctl daemon-reload

echo ""
echo "Installation complete!"
echo ""
echo "To start Fluffer:"
echo "  sudo systemctl start fluffer"
echo ""
echo "To enable Fluffer at boot:"
echo "  sudo systemctl enable fluffer"
echo ""
echo "To check status:"
echo "  sudo systemctl status fluffer"
echo ""
echo "Configuration file: /etc/fluffer/config.toml"
