use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const BASE_URL: &str = "https://api.snusbase.com";

#[derive(Debug, Clone)]
pub struct SnusbaseClient {
    client: Client,
    api_key: String,
}

// Request types
#[derive(Debug, Serialize)]
pub struct SearchRequest {
    pub terms: Vec<String>,
    pub types: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wildcard: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tables: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct IpWhoisRequest {
    pub terms: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct HashLookupRequest {
    pub terms: Vec<String>,
}

// Response types
#[derive(Debug, Deserialize, Serialize)]
pub struct SearchResponse {
    pub took: i64,
    pub size: i64,
    pub results: HashMap<String, Vec<HashMap<String, serde_json::Value>>>,
    #[serde(default)]
    pub errors: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StatsResponse {
    pub took: i64,
    pub databases: HashMap<String, DatabaseInfo>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DatabaseInfo {
    pub records: i64,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IpWhoisResponse {
    pub took: i64,
    pub size: i64,
    pub results: HashMap<String, Vec<WhoisInfo>>,
    #[serde(default)]
    pub errors: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct WhoisInfo {
    #[serde(flatten)]
    pub data: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HashLookupResponse {
    pub took: i64,
    pub size: i64,
    pub results: HashMap<String, Vec<HashResult>>,
    #[serde(default)]
    pub errors: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HashResult {
    #[serde(flatten)]
    pub data: HashMap<String, serde_json::Value>,
}

impl SnusbaseClient {
    pub fn new(api_key: String) -> Result<Self> {
        let client = Client::builder()
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self { client, api_key })
    }

    /// Search across data breach databases
    pub async fn search(&self, request: SearchRequest) -> Result<SearchResponse> {
        let url = format!("{}/data/search", BASE_URL);

        let response = self
            .client
            .post(&url)
            .header("Auth", &self.api_key)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send search request")?;

        if response.status() == 429 {
            anyhow::bail!("Rate limit exceeded. Please try again later.");
        }

        let response = response
            .error_for_status()
            .context("Search request failed")?;

        response
            .json::<SearchResponse>()
            .await
            .context("Failed to parse search response")
    }

    /// Get database statistics
    pub async fn stats(&self) -> Result<StatsResponse> {
        let url = format!("{}/data/stats", BASE_URL);

        let response = self
            .client
            .get(&url)
            .header("Auth", &self.api_key)
            .send()
            .await
            .context("Failed to send stats request")?;

        if response.status() == 429 {
            anyhow::bail!("Rate limit exceeded. Please try again later.");
        }

        let response = response
            .error_for_status()
            .context("Stats request failed")?;

        response
            .json::<StatsResponse>()
            .await
            .context("Failed to parse stats response")
    }

    /// Perform IP WHOIS lookup
    pub async fn ip_whois(&self, request: IpWhoisRequest) -> Result<IpWhoisResponse> {
        let url = format!("{}/tools/ip-whois", BASE_URL);

        let response = self
            .client
            .post(&url)
            .header("Auth", &self.api_key)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send IP WHOIS request")?;

        if response.status() == 429 {
            anyhow::bail!("Rate limit exceeded. Please try again later.");
        }

        let response = response
            .error_for_status()
            .context("IP WHOIS request failed")?;

        response
            .json::<IpWhoisResponse>()
            .await
            .context("Failed to parse IP WHOIS response")
    }

    /// Perform hash lookup
    pub async fn hash_lookup(&self, request: HashLookupRequest) -> Result<HashLookupResponse> {
        let url = format!("{}/tools/hash-lookup", BASE_URL);

        let response = self
            .client
            .post(&url)
            .header("Auth", &self.api_key)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send hash lookup request")?;

        if response.status() == 429 {
            anyhow::bail!("Rate limit exceeded. Please try again later.");
        }

        let response = response
            .error_for_status()
            .context("Hash lookup request failed")?;

        response
            .json::<HashLookupResponse>()
            .await
            .context("Failed to parse hash lookup response")
    }
}
