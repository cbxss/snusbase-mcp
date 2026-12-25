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
   - Rate limit: 256 requests per 2 minutes

3. **IP WHOIS Lookup** - `POST https://api.snusbase.com/tools/ip-whois`
   - WHOIS information for IP addresses
   - Rate limit: 256 requests per 2 minutes

4. **Hash Lookup** - `POST https://api.snusbase.com/tools/hash-lookup`
   - Reverse hash lookups
   - Required params: `terms`, `types` (`hash` and/or `password`)
   - Rate limit: 256 requests per 2 minutes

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
- `errors`: optional error messages (an array, except `ip-whois`, which returns an object keyed by IP)

`data/stats` differs: it returns `rows`, `tables` and `features`.

### Rate Limiting

When rate limits are exceeded, API returns HTTP 429. The `X-Rate-Limit-Reset` header holds the seconds until the window resets.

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
├── main.rs          # MCP server: tool definitions, logging, stdio transport
├── snusbase.rs      # Snusbase API client and request types
├── tests.rs         # MCP client against the server, with a mocked Snusbase API
```

**main.rs** - MCP server built on `rmcp`:
- `SnusbaseServer` struct holds the `SnusbaseClient`
- `#[tool_router]` / `#[tool]` define the 4 Snusbase tools; `#[tool_handler]` implements `ServerHandler`
- `tool_result()` turns API responses into `structuredContent` and API failures into tool errors
- Sets up stdio transport and logging to `logs/snusbase-mcp.log`

**snusbase.rs** - HTTP client for Snusbase API:
- `SnusbaseClient` struct wraps `reqwest::Client`, the API key and the base URL
- Implements async methods for each endpoint: `search()`, `stats()`, `ip_whois()`, `hash_lookup()`
- Request types derive `JsonSchema` and are used directly as tool parameters, so their doc comments are the parameter descriptions clients see
- Responses are passed through as raw JSON, because field types vary between datasets
- Handles rate limiting (HTTP 429) and surfaces the API's `errors` field

## Implementation Notes

- MCP SDK: `rmcp` v3, the official Rust SDK. It implements spec revision 2026-07-28 (stateless requests, `server/discover`) and still serves clients that use the older `initialize` handshake
- `rmcp` default features are off to keep `chrono` out of the dependency tree
- HTTP client: `reqwest` with JSON and rustls features
- Async runtime: `tokio`
- Error handling: `anyhow` for error propagation
- Environment variables: `dotenvy` for .env file support
- Logging: `tracing` with file appender to `logs/` directory, falling back to stderr if it cannot be created
- `Cargo.lock` is committed, and release builds use `--locked`
- Releases are automatic: a code change merged to `main` publishes the next patch version. Edit the version by hand only for a minor or major release
- Tool input validation happens via serde deserialization
- Wildcard search can be expensive
