mod snusbase;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    tool, tool_handler, tool_router,
    transport::stdio,
};
use serde_json::Value;
use snusbase::{HashLookupRequest, IpWhoisRequest, SearchRequest, SnusbaseClient};
use std::env;
use tracing::info;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::{EnvFilter, fmt::writer::BoxMakeWriter};

#[derive(Clone)]
struct SnusbaseServer {
    client: SnusbaseClient,
}

#[tool_router]
impl SnusbaseServer {
    fn new(client: SnusbaseClient) -> Self {
        Self { client }
    }

    #[tool(
        description = "Search across data breach databases for email addresses, usernames, passwords, and more. Supports wildcard matching (% for any characters, _ for single character) and filtering by specific databases.",
        annotations(title = "Search breach databases", read_only_hint = true)
    )]
    async fn snusbase_search(
        &self,
        Parameters(request): Parameters<SearchRequest>,
    ) -> CallToolResult {
        tool_result(self.client.search(&request).await)
    }

    #[tool(
        description = "Get statistics about available databases, including the total row count and the list of tables.",
        annotations(title = "Database statistics", read_only_hint = true)
    )]
    async fn snusbase_stats(&self) -> CallToolResult {
        tool_result(self.client.stats().await)
    }

    #[tool(
        description = "Perform WHOIS lookups on IP addresses to get registration and geolocation information.",
        annotations(title = "IP WHOIS lookup", read_only_hint = true)
    )]
    async fn snusbase_ip_whois(
        &self,
        Parameters(request): Parameters<IpWhoisRequest>,
    ) -> CallToolResult {
        tool_result(self.client.ip_whois(&request).await)
    }

    #[tool(
        description = "Look up password hashes to find their plaintext values if available in the database.",
        annotations(title = "Hash lookup", read_only_hint = true)
    )]
    async fn snusbase_hash_lookup(
        &self,
        Parameters(request): Parameters<HashLookupRequest>,
    ) -> CallToolResult {
        tool_result(self.client.hash_lookup(&request).await)
    }
}

#[tool_handler(
    name = "snusbase",
    instructions = "Snusbase API server for searching data breaches, IP WHOIS lookups, and hash lookups. Use snusbase_search to search across breach databases with support for email, username, password, hash, name, lastip, and _domain types. Use snusbase_stats to get database statistics. Use snusbase_ip_whois for IP address lookups. Use snusbase_hash_lookup to reverse password hashes."
)]
impl ServerHandler for SnusbaseServer {}

/// API failures are reported as tool errors, not protocol errors, so the model can see them.
fn tool_result(result: Result<Value>) -> CallToolResult {
    match result {
        Ok(value) => CallToolResult::structured(value),
        Err(e) => CallToolResult::error(vec![ContentBlock::text(format!("{e:#}"))]),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Log to a file, or to stderr when the working directory is not writable
    // (some desktop clients start servers in `/`)
    let writer = match RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("snusbase-mcp.log")
        .build("logs")
    {
        Ok(file) => BoxMakeWriter::new(file),
        Err(_) => BoxMakeWriter::new(std::io::stderr),
    };

    // Initialize the tracing subscriber
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .with_writer(writer)
        .with_target(false)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .init();

    info!("Starting Snusbase MCP server");

    // Get API key from environment
    let api_key =
        env::var("SNUSBASE_API_KEY").context("SNUSBASE_API_KEY environment variable not set")?;

    let server = SnusbaseServer::new(SnusbaseClient::new(api_key)?);

    info!("Snusbase MCP server initialized and ready to handle requests");
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}
