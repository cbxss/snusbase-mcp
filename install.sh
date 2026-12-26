#!/bin/bash
set -e

echo "Installing Snusbase MCP Server..."

OS=$(uname -s)
ARCH=$(uname -m)

case "$OS" in
    Darwin)
        if [ "$ARCH" = "arm64" ]; then
            PLATFORM="macos-aarch64"
        else
            PLATFORM="macos-x86_64"
        fi
        ;;
    Linux)
        PLATFORM="linux-x86_64"
        ;;
    *)
        echo "Unsupported OS: $OS"
        echo "Please download manually from: https://github.com/cbxss/snusbase-mcp/releases"
        exit 1
        ;;
esac

echo "Detected platform: $PLATFORM"

LATEST_RELEASE=$(curl -s https://api.github.com/repos/cbxss/snusbase-mcp/releases/latest | grep -o '"tag_name": "[^"]*' | cut -d'"' -f4)

if [ -z "$LATEST_RELEASE" ]; then
    echo "Error: Could not fetch latest release"
    exit 1
fi

echo "Latest version: $LATEST_RELEASE"

DOWNLOAD_URL="https://github.com/cbxss/snusbase-mcp/releases/download/${LATEST_RELEASE}/snusbase-mcp-${PLATFORM}.tar.gz"
echo "Downloading from: $DOWNLOAD_URL"

curl -L "$DOWNLOAD_URL" -o /tmp/snusbase-mcp.tar.gz

echo "Extracting..."
tar xzf /tmp/snusbase-mcp.tar.gz -C /tmp/

INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"
echo "Installing to $INSTALL_DIR (use sudo if needed)..."

if [ -w "$INSTALL_DIR" ]; then
    mv /tmp/snusbase-mcp "$INSTALL_DIR/"
else
    sudo mv /tmp/snusbase-mcp "$INSTALL_DIR/"
fi

rm /tmp/snusbase-mcp.tar.gz

echo ""
echo "✅ Installation complete!"
echo ""
echo "Next steps:"
echo "1. Get your Snusbase API key from https://snusbase.com/"
echo "2. Add to your Claude Desktop config (~/.config/Claude/claude_desktop_config.json):"
echo ""
echo '{
  "mcpServers": {
    "snusbase": {
      "command": "'$INSTALL_DIR'/snusbase-mcp",
      "env": {
        "SNUSBASE_API_KEY": "sb_your_api_key_here"
      }
    }
  }
}'
echo ""
echo "Restart Claude Desktop to use the server."
