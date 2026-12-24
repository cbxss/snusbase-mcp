use anyhow::{Context, Result, bail};
use reqwest::{Client, RequestBuilder, StatusCode};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

const BASE_URL: &str = "https://api.snusbase.com";

#[derive(Clone)]
pub struct SnusbaseClient {
    client: Client,
    api_key: String,
    base_url: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum SearchType {
    Email,
    Username,
    Password,
    Hash,
    Name,
    LastIp,
    #[serde(rename = "_domain")]
    Domain,
}

/// A column name, or `false` to turn grouping off.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(inline)]
pub enum GroupBy {
    Column(String),
    Enabled(bool),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum HashLookupType {
    Hash,
    Password,
}

// Request types. These double as the MCP tool parameters, so the doc comments
// end up in each tool's input schema.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct SearchRequest {
    /// Terms to search for (e.g., email addresses, usernames)
    pub terms: Vec<String>,
    /// Types of data to search
    pub types: Vec<SearchType>,
    /// Enable wildcard matching (% for any characters, _ for single character). A term cannot start with a wildcard
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wildcard: Option<bool>,
    /// Column to group results by (defaults to 'db' for database), or false for no grouping
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<GroupBy>,
    /// Restrict search to specific database tables
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tables: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct IpWhoisRequest {
    /// IP addresses to look up
    pub terms: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct HashLookupRequest {
    /// Password hashes to look up
    pub terms: Vec<String>,
    /// What the terms are: 'hash' to find plaintexts (default), 'password' to find hashes
    #[serde(default = "default_hash_lookup_types")]
    pub types: Vec<HashLookupType>,
}

fn default_hash_lookup_types() -> Vec<HashLookupType> {
    vec![HashLookupType::Hash]
}

/// Responses are passed through as raw JSON: field types vary between datasets,
/// and `errors` is an array on some endpoints and an object on others.
impl SnusbaseClient {
    pub fn new(api_key: String) -> Result<Self> {
        Self::with_base_url(api_key, BASE_URL)
    }

    pub fn with_base_url(api_key: String, base_url: impl Into<String>) -> Result<Self> {
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(120))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            client,
            api_key,
            base_url: base_url.into(),
        })
    }

    /// Search across data breach databases
    pub async fn search(&self, request: &SearchRequest) -> Result<Value> {
        self.post("/data/search", request).await
    }

    /// Get database statistics
    pub async fn stats(&self) -> Result<Value> {
        let url = format!("{}/data/stats", self.base_url);
        self.send(self.client.get(url)).await
    }

    /// Perform IP WHOIS lookup
    pub async fn ip_whois(&self, request: &IpWhoisRequest) -> Result<Value> {
        self.post("/tools/ip-whois", request).await
    }

    /// Perform hash lookup
    pub async fn hash_lookup(&self, request: &HashLookupRequest) -> Result<Value> {
        self.post("/tools/hash-lookup", request).await
    }

    async fn post(&self, path: &str, body: &impl Serialize) -> Result<Value> {
        let url = format!("{}{path}", self.base_url);
        self.send(self.client.post(url).json(body)).await
    }

    async fn send(&self, request: RequestBuilder) -> Result<Value> {
        let response = request
            .header("Auth", &self.api_key)
            .send()
            .await
            .context("Failed to reach the Snusbase API")?;

        let status = response.status();

        if status == StatusCode::TOO_MANY_REQUESTS {
            match response
                .headers()
                .get("X-Rate-Limit-Reset")
                .and_then(|v| v.to_str().ok())
            {
                Some(reset) => bail!("Rate limit exceeded. It resets in {reset} seconds."),
                None => bail!("Rate limit exceeded. Please try again later."),
            }
        }

        let body = response
            .bytes()
            .await
            .context("Failed to read the Snusbase API response")?;

        if !status.is_success() {
            // Snusbase explains failures in an `errors` field that is safe to show to users.
            let errors = serde_json::from_slice::<Value>(&body)
                .ok()
                .and_then(|mut body| body.get_mut("errors").map(Value::take));
            match errors {
                Some(errors) => bail!("Snusbase API returned {status}: {errors}"),
                None => bail!("Snusbase API returned {status}"),
            }
        }

        serde_json::from_slice(&body).context("Failed to parse the Snusbase API response")
    }
}
