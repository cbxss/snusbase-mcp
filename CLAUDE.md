# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is an MCP (Model Context Protocol) server that provides integration with the Snusbase API, a data breach search service. The server exposes Snusbase's search capabilities through MCP tools that can be used by Claude and other LLM clients.

## Snusbase API Reference

### Available Endpoints

1. **Database Search** - `POST https://api.snusbase.com/data/search`
   - Core functionality: search across data breach databases
   - Required params: `terms` (array of search strings), `types` (data categories)
   - Optional params: `wildcard` (enables `%` and `_` matching), `group_by` (organize results), `tables` (restrict to specific datasets)
   - Rate limit: 2,048 requests per 12 hours

2. **Database Statistics** - `GET https://api.snusbase.com/data/stats`
   - Returns metadata about available databases
   - Rate limit: 512 requests per minute

3. **IP WHOIS Lookup** - `POST https://api.snusbase.com/tools/ip-whois`
   - WHOIS information for IP addresses
   - Rate limit: 512 requests per minute

4. **Hash Lookup** - `POST https://api.snusbase.com/tools/hash-lookup`
   - Reverse hash lookups
   - Rate limit: 512 requests per minute

### Authentication

- All requests require an activation code in the `Auth` header
- Activation codes generated after Sept 2021 format: `sb` + 28 random characters
- **CRITICAL**: API keys must NEVER be hardcoded or exposed in client-side code

### Search Types

Available `types` for database search:
- `email` - email addresses
- `username` - usernames
- `password` - passwords (plaintext)
- `hash` - password hashes
- `name` - real names
- `lastip` - last known IP addresses
- `_domain` - domain-based search

### Response Format

All endpoints return JSON with:
- `took`: query execution time
- `size`: number of results
- `results`: structured data (format varies by endpoint)
- `errors`: optional array of error messages

### Rate Limiting

When rate limits are exceeded, API returns HTTP 429 with reset information in headers.

## MCP Server Architecture

### Tool Design

Each Snusbase endpoint should be exposed as a separate MCP tool:
- `snusbase_search` - database search with terms and types
- `snusbase_stats` - get database statistics
- `snusbase_ip_whois` - IP WHOIS lookup
- `snusbase_hash_lookup` - hash reverse lookup

### Configuration

API key should be loaded from environment variable or MCP server configuration, never hardcoded. Use `SNUSBASE_API_KEY` or similar.

### Security Considerations

1. **API Key Protection**: Store in environment variables, never commit to repository
2. **Output Sanitization**: Snusbase data may contain unmodified HTML/exploits - sanitize before rendering
3. **Data Typing**: Expect inconsistent data types across older datasets - handle gracefully
4. **Rate Limit Handling**: Implement exponential backoff and respect 429 responses

### Error Handling

- Handle HTTP 429 (rate limit) with appropriate backoff
- Parse and surface `errors` array from API responses
- Validate required parameters before making API calls
- Handle network failures gracefully

## Development Commands

This is a Rust-based MCP server. Common commands:

**Build**: `cargo build` (debug) or `cargo build --release` (optimized)
**Run**: `cargo run` (requires SNUSBASE_API_KEY environment variable)
**Check**: `cargo check` (fast compile check without building)
**Test**: `cargo test`
**Format**: `cargo fmt`
**Lint**: `cargo clippy`

## Code Structure

```
src/
├── main.rs          # MCP server implementation with Router trait
├── snusbase.rs      # Snusbase API client implementation
```

**main.rs** - Implements the `Router` trait from `mcp-server` crate:
- `SnusbaseRouter` struct holds the `SnusbaseClient`
- Implements `list_tools()` to expose the 4 Snusbase tools
- Implements `call_tool()` to dispatch tool calls to the appropriate API methods
- Sets up stdio transport and logging to `logs/snusbase-mcp.log`

**snusbase.rs** - HTTP client for Snusbase API:
- `SnusbaseClient` struct wraps `reqwest::Client` and API key
- Implements async methods for each endpoint: `search()`, `stats()`, `ip_whois()`, `hash_lookup()`
- Defines request/response types with serde serialization
- Handles rate limiting (HTTP 429) and error responses

## Implementation Notes

- Uses `mcp-server` and `mcp-spec` crates (v0.1) for MCP protocol implementation
- HTTP client: `reqwest` with JSON features
- Async runtime: `tokio` with full features
- Error handling: `anyhow` for error propagation
- Environment variables: `dotenvy` for .env file support
- Logging: `tracing` with file appender to `logs/` directory
- Tool input validation happens via serde deserialization
- Rate limit handling returns appropriate error messages
- Wildcard search can be expensive - documented in tool descriptions
