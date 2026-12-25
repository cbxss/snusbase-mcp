# Snusbase MCP Server

A Rust-based Model Context Protocol (MCP) server that provides integration with the Snusbase API for data breach searches, IP WHOIS lookups, and hash lookups.

Built on [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk), the official Rust MCP SDK. It implements MCP revision [2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28) and still accepts clients that use the older `initialize` handshake.

## Features

- **Database Search**: Search across data breach databases by email, username, password, hash, name, IP, or domain
- **Database Statistics**: Get metadata about available breach databases
- **IP WHOIS**: Lookup registration and geolocation information for IP addresses
- **Hash Lookup**: Reverse lookup password hashes to find plaintext values

## Prerequisites

- Snusbase API key (get from [snusbase.com](https://snusbase.com/))

## Installation

### Option 1: Quick Install (macOS/Linux)

```bash
curl -sSL https://raw.githubusercontent.com/cbxss/snusbase-mcp/main/install.sh | bash
```

This will automatically download and install the latest release for your platform.

### Option 2: Download Pre-built Binary

1. Download the latest release for your platform from [Releases](https://github.com/cbxss/snusbase-mcp/releases):
   - **macOS (Apple Silicon)**: `snusbase-mcp-macos-aarch64.tar.gz`
   - **macOS (Intel)**: `snusbase-mcp-macos-x86_64.tar.gz`
   - **Linux (x86_64)**: `snusbase-mcp-linux-x86_64.tar.gz`
   - **Windows**: `snusbase-mcp-windows-x86_64.exe.zip`

2. Extract the archive:
```bash
# macOS/Linux
tar xzf snusbase-mcp-*.tar.gz

# Windows: Extract the .zip file
```

3. Move to a permanent location (optional):
```bash
# macOS/Linux
sudo mv snusbase-mcp /usr/local/bin/

# Or keep it in your project directory
```

4. Set up your API key (see Configuration section below)

### Option 3: Build from Source

Required: Rust 1.88 or later

1. Clone the repository:
```bash
git clone <repository-url>
cd snusbase-mcp
```

2. Build the project:
```bash
cargo build --release
```

3. The binary will be at `target/release/snusbase-mcp`

## Configuration

Set your Snusbase API key in one of two ways:

1. **Environment variable**:
```bash
export SNUSBASE_API_KEY=sb_your_api_key_here
```

2. **`.env` file** (recommended):
```bash
SNUSBASE_API_KEY=sb_your_api_key_here
```

## Usage

The server communicates via stdin/stdout using the MCP protocol and can be integrated with Claude Desktop or other MCP clients.

### MCP Client Configuration

Add to your Claude Desktop configuration:
- **macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Windows**: `%APPDATA%\Claude\claude_desktop_config.json`
- **Linux**: `~/.config/Claude/claude_desktop_config.json`

**If using pre-built binary:**
```json
{
  "mcpServers": {
    "snusbase": {
      "command": "/usr/local/bin/snusbase-mcp",
      "env": {
        "SNUSBASE_API_KEY": "sb_your_api_key_here"
      }
    }
  }
}
```

**If built from source:**
```json
{
  "mcpServers": {
    "snusbase": {
      "command": "/path/to/snusbase-mcp/target/release/snusbase-mcp",
      "env": {
        "SNUSBASE_API_KEY": "sb_your_api_key_here"
      }
    }
  }
}
```

**Note:** You can also use a `.env` file in the same directory as the binary instead of setting the env in the config.

## Available Tools

Results are returned as `structuredContent`, with the same JSON in a text block. Snusbase API failures are returned as tool errors (`isError: true`) that include the API's message.

### snusbase_search
Search across data breach databases.

**Parameters:**
- `terms` (required): Array of search terms (e.g., emails, usernames)
- `types` (required): Array of search types: `email`, `username`, `password`, `hash`, `name`, `lastip`, `_domain`
- `wildcard` (optional): Enable wildcard matching (`%` for any chars, `_` for single char). A term cannot start with a wildcard
- `group_by` (optional): Column to group results by (default: "db"), or `false` for no grouping
- `tables` (optional): Restrict to specific database tables

### snusbase_stats
Get statistics about available databases.

**Parameters:** None

### snusbase_ip_whois
Perform WHOIS lookups on IP addresses.

**Parameters:**
- `terms` (required): Array of IP addresses

### snusbase_hash_lookup
Reverse lookup password hashes.

**Parameters:**
- `terms` (required): Array of password hashes
- `types` (optional): What the terms are, `hash` (default) or `password`

## Rate Limits

- **Database Search**: 2,048 requests per 12 hours
- **Other endpoints**: 256 requests per 2 minutes

The server automatically handles rate limit errors and returns appropriate error messages.

## Security

- **Never commit your API key** to version control
- API keys should be stored in environment variables or `.env` files (which are gitignored)
- Be aware that breach data may contain unmodified HTML or exploits - handle output carefully
- This tool should only be used for legitimate security research, authorized penetration testing, or defensive security purposes

## Development

```bash
# Run in development mode
cargo run

# Run tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy

# Build optimized release binary
cargo build --release
```

Logs are written to `logs/snusbase-mcp.log` with daily rotation, or to stderr if the working directory is not writable.

### Releases

Merging a code change to `main` tests, builds and publishes a new patch release. If GitHub has no free build machine, the release is retried every 3 hours. For a minor or major release, set the new version in `Cargo.toml` and run `cargo check` to update `Cargo.lock` in the same pull request.

## License

[Add your license here]

## Disclaimer

This tool is intended for authorized security research and defensive security purposes only. Users are responsible for ensuring their use complies with applicable laws and Snusbase's terms of service.
