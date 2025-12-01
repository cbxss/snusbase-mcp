mod snusbase;

use anyhow::{Context, Result};
use mcp_server::router::{CapabilitiesBuilder, RouterService};
use mcp_server::{ByteTransport, Router, Server};
use mcp_spec::content::Content;
use mcp_spec::handler::{PromptError, ResourceError, ToolError};
use mcp_spec::prompt::Prompt;
use mcp_spec::protocol::ServerCapabilities;
use mcp_spec::resource::Resource;
use mcp_spec::tool::Tool;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use snusbase::{HashLookupRequest, IpWhoisRequest, SearchRequest, SnusbaseClient};
use std::env;
use std::{future::Future, pin::Pin};
use tokio::io::{stdin, stdout};
use tracing::info;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Deserialize, Serialize)]
struct SearchParams {
    terms: Vec<String>,
    types: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wildcard: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    group_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tables: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
struct IpWhoisParams {
    terms: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct HashLookupParams {
    terms: Vec<String>,
}

#[derive(Clone)]
struct SnusbaseRouter {
    client: SnusbaseClient,
}

impl SnusbaseRouter {
    fn new(api_key: String) -> Result<Self> {
        let client = SnusbaseClient::new(api_key)?;
        Ok(Self { client })
    }
}

impl Router for SnusbaseRouter {
    fn name(&self) -> String {
        "snusbase".to_string()
    }

    fn instructions(&self) -> String {
        "Snusbase API server for searching data breaches, IP WHOIS lookups, and hash lookups. \
        Use snusbase_search to search across breach databases with support for email, username, \
        password, hash, name, lastip, and _domain types. Use snusbase_stats to get database \
        statistics. Use snusbase_ip_whois for IP address lookups. Use snusbase_hash_lookup to \
        reverse password hashes."
            .to_string()
    }

    fn capabilities(&self) -> ServerCapabilities {
        CapabilitiesBuilder::new().with_tools(false).build()
    }

    fn list_tools(&self) -> Vec<Tool> {
        vec![
            Tool::new(
                "snusbase_search".to_string(),
                "Search across data breach databases for email addresses, usernames, passwords, \
                and more. Supports wildcard matching (% for any characters, _ for single character) \
                and filtering by specific databases."
                    .to_string(),
                serde_json::json!({
                    "type": "object",
                    "properties": {
                        "terms": {
                            "type": "array",
                            "items": {"type": "string"},
                            "description": "Terms to search for (e.g., email addresses, usernames)"
                        },
                        "types": {
                            "type": "array",
                            "items": {
                                "type": "string",
                                "enum": ["email", "username", "password", "hash", "name", "lastip", "_domain"]
                            },
                            "description": "Types of data to search"
                        },
                        "wildcard": {
                            "type": "boolean",
                            "description": "Enable wildcard matching (% for any characters, _ for single character)"
                        },
                        "group_by": {
                            "type": "string",
                            "description": "How to group results (defaults to 'db' for database)"
                        },
                        "tables": {
                            "type": "array",
                            "items": {"type": "string"},
                            "description": "Restrict search to specific database tables"
                        }
                    },
                    "required": ["terms", "types"]
                }),
            ),
            Tool::new(
                "snusbase_stats".to_string(),
                "Get statistics about available databases, including record counts and descriptions."
                    .to_string(),
                serde_json::json!({
                    "type": "object",
                    "properties": {},
                    "required": []
                }),
            ),
            Tool::new(
                "snusbase_ip_whois".to_string(),
                "Perform WHOIS lookups on IP addresses to get registration and geolocation information."
                    .to_string(),
                serde_json::json!({
                    "type": "object",
                    "properties": {
                        "terms": {
                            "type": "array",
                            "items": {"type": "string"},
                            "description": "IP addresses to look up"
                        }
                    },
                    "required": ["terms"]
                }),
            ),
            Tool::new(
                "snusbase_hash_lookup".to_string(),
                "Look up password hashes to find their plaintext values if available in the database."
                    .to_string(),
                serde_json::json!({
                    "type": "object",
                    "properties": {
                        "terms": {
                            "type": "array",
                            "items": {"type": "string"},
                            "description": "Password hashes to look up"
                        }
                    },
                    "required": ["terms"]
                }),
            ),
        ]
    }

    fn call_tool(
        &self,
        tool_name: &str,
        arguments: Value,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Content>, ToolError>> + Send + 'static>> {
        let client = self.client.clone();
        let tool_name = tool_name.to_string();

        Box::pin(async move {
            match tool_name.as_str() {
                "snusbase_search" => {
                    let params: SearchParams = serde_json::from_value(arguments)
                        .map_err(|e| ToolError::InvalidParameters(e.to_string()))?;

                    let request = SearchRequest {
                        terms: params.terms,
                        types: params.types,
                        wildcard: params.wildcard,
                        group_by: params.group_by,
                        tables: params.tables,
                    };

                    match client.search(request).await {
                        Ok(response) => {
                            let json = serde_json::to_string_pretty(&response)
                                .unwrap_or_else(|e| format!("Failed to serialize: {}", e));
                            Ok(vec![Content::text(json)])
                        }
                        Err(e) => Err(ToolError::ExecutionError(e.to_string())),
                    }
                }
                "snusbase_stats" => match client.stats().await {
                    Ok(response) => {
                        let json = serde_json::to_string_pretty(&response)
                            .unwrap_or_else(|e| format!("Failed to serialize: {}", e));
                        Ok(vec![Content::text(json)])
                    }
                    Err(e) => Err(ToolError::ExecutionError(e.to_string())),
                },
                "snusbase_ip_whois" => {
                    let params: IpWhoisParams = serde_json::from_value(arguments)
                        .map_err(|e| ToolError::InvalidParameters(e.to_string()))?;

                    let request = IpWhoisRequest {
                        terms: params.terms,
                    };

                    match client.ip_whois(request).await {
                        Ok(response) => {
                            let json = serde_json::to_string_pretty(&response)
                                .unwrap_or_else(|e| format!("Failed to serialize: {}", e));
                            Ok(vec![Content::text(json)])
                        }
                        Err(e) => Err(ToolError::ExecutionError(e.to_string())),
                    }
                }
                "snusbase_hash_lookup" => {
                    let params: HashLookupParams = serde_json::from_value(arguments)
                        .map_err(|e| ToolError::InvalidParameters(e.to_string()))?;

                    let request = HashLookupRequest {
                        terms: params.terms,
                    };

                    match client.hash_lookup(request).await {
                        Ok(response) => {
                            let json = serde_json::to_string_pretty(&response)
                                .unwrap_or_else(|e| format!("Failed to serialize: {}", e));
                            Ok(vec![Content::text(json)])
                        }
                        Err(e) => Err(ToolError::ExecutionError(e.to_string())),
                    }
                }
                _ => Err(ToolError::NotFound(format!("Tool {} not found", tool_name))),
            }
        })
    }

    fn list_resources(&self) -> Vec<Resource> {
        vec![]
    }

    fn read_resource(
        &self,
        uri: &str,
    ) -> Pin<Box<dyn Future<Output = Result<String, ResourceError>> + Send + 'static>> {
        let uri = uri.to_string();
        Box::pin(async move {
            Err(ResourceError::NotFound(format!(
                "Resource {} not found",
                uri
            )))
        })
    }

    fn list_prompts(&self) -> Vec<Prompt> {
        vec![]
    }

    fn get_prompt(
        &self,
        prompt_name: &str,
    ) -> Pin<Box<dyn Future<Output = Result<String, PromptError>> + Send + 'static>> {
        let prompt_name = prompt_name.to_string();
        Box::pin(async move {
            Err(PromptError::NotFound(format!(
                "Prompt {} not found",
                prompt_name
            )))
        })
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Create logs directory if it doesn't exist
    std::fs::create_dir_all("logs").ok();

    // Set up file appender for logging
    let file_appender = RollingFileAppender::new(Rotation::DAILY, "logs", "snusbase-mcp.log");

    // Initialize the tracing subscriber
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()),
        )
        .with_writer(file_appender)
        .with_target(false)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .init();

    info!("Starting Snusbase MCP server");

    // Get API key from environment
    let api_key =
        env::var("SNUSBASE_API_KEY").context("SNUSBASE_API_KEY environment variable not set")?;

    // Create Snusbase router
    let router = SnusbaseRouter::new(api_key)?;

    // Create service and server
    let service = RouterService(router);
    let server = Server::new(service);
    let transport = ByteTransport::new(stdin(), stdout());

    info!("Snusbase MCP server initialized and ready to handle requests");
    Ok(server.run(transport).await?)
}
