use crate::types::*;
use anyhow::{Result, anyhow};
use base64::{Engine, engine::general_purpose};
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;
use tracing::debug;

/// GitHub API client for fetching repository content
/// 
/// Handles communication with GitHub's REST API to retrieve file contents
/// from repositories. Primarily used to fetch Cargo.toml files for dependency analysis.
pub struct GitHubClient {
    pub client: Client,
    pub base_url: String,
}

impl GitHubClient {
    /// Creates a new GitHub API client with the specified timeout
    pub fn new(timeout: Duration) -> Self {
        let client = Client::builder()
            .timeout(timeout)
            .user_agent("dependency-analyser/1.0")
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: "https://api.github.com".to_string(),
        }
    }

    /// Fetches the content of a file from a GitHub repository
    pub async fn get_file_content(&self, owner: &str, repo: &str, path: &str) -> Result<String> {
        let url = format!("{}/repos/{}/{}/contents/{}", self.base_url, owner, repo, path);
        debug!("Fetching file content: {}", url);
        
        let response = self.client.get(&url).send().await?;
        
        // Check for HTTP errors and provide meaningful error messages
        if !response.status().is_success() {
            if response.status() == 404 {
                return Err(anyhow!("File not found: {}", path));
            }
            return Err(anyhow!("GitHub API error: {}", response.status()));
        }
        
        let json: Value = response.json().await?;
        
        // Extract and decode the base64-encoded content
        if let Some(content) = json.get("content").and_then(|c| c.as_str()) {
            // GitHub returns base64 encoded content with newlines that need to be removed
            let decoded = general_purpose::STANDARD.decode(content.replace('\n', ""))?;
            Ok(String::from_utf8(decoded)?)
        } else {
            Err(anyhow!("Invalid file content response"))
        }
    }
}

/// Crates.io API client for fetching crate metadata and searching
/// 
/// Provides access to crates.io's public API for retrieving detailed information
/// about Rust crates including download statistics, version history, and metadata.
/// This data is used for comprehensive dependency risk assessment.
pub struct CratesIoClient {
    client: Client,
    base_url: String,
}

impl CratesIoClient {
    /// Creates a new Crates.io API client with the specified timeout
    pub fn new(timeout: Duration) -> Self {
        let client = Client::builder()
            .timeout(timeout)
            .user_agent("dependency-analyser/1.0")
            .build()
            .expect("Failed to create HTTP client");

        Self { 
            client,
            base_url: "https://crates.io/api/v1".to_string(),
        }
    }

    /// Retrieves detailed information about a specific crate from crates.io
    pub async fn get_crate_info(&self, crate_name: &str) -> Result<CrateInfo> {
        debug!("Fetching crate info for: {}", crate_name);
        
        let url = format!("{}/crates/{}", self.base_url, crate_name);
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                let data: Value = response.json().await?;
                
                // Extract crate information from the API response
                if let Some(crate_data) = data.get("crate") {
                    // Parse download statistics (used for adoption scoring)
                    let downloads = crate_data.get("downloads")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    
                    let recent_downloads = crate_data.get("recent_downloads")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    
                    // Parse version information (used for maturity scoring)
                    let max_version = crate_data.get("max_version")
                        .and_then(|v| v.as_str())
                        .unwrap_or("0.0.0")
                        .to_string();
                    
                    // Parse timestamps (used for maintenance and security scoring)
                    let created_at = crate_data.get("created_at")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    
                    let updated_at = crate_data.get("updated_at")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    
                    // Parse metadata (used for documentation scoring)
                    let description = crate_data.get("description")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    
                    let documentation = crate_data.get("documentation")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    
                    let repository = crate_data.get("repository")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    
                    let homepage = crate_data.get("homepage")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());

                    Ok(CrateInfo {
                        name: crate_name.to_string(),
                        downloads,
                        recent_downloads,
                        max_version,
                        created_at,
                        updated_at,
                        description,
                        documentation,
                        repository,
                        homepage,
                    })
                } else {
                    Err(anyhow!("Invalid crate data response"))
                }
            }
            Ok(response) => {
                // Handle specific HTTP error cases
                if response.status() == 404 {
                    Err(anyhow!("Crate not found: {}", crate_name))
                } else {
                    Err(anyhow!("Crates.io API error: {}", response.status()))
                }
            }
            Err(e) => Err(anyhow!("Failed to fetch crate info: {}", e))
        }
    }

    /// Searches for crates matching the given query
    pub async fn search_crates(&self, query: &str, limit: usize) -> Result<Vec<CrateSearchResult>> {
        debug!("Searching crates with query: {}", query);
        
        let url = format!("{}/crates?q={}&per_page={}", self.base_url, query, limit);
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                let data: Value = response.json().await?;
                let mut results = Vec::new();
                
                // Parse the search results array
                if let Some(crates_array) = data.get("crates").and_then(|v| v.as_array()) {
                    for crate_data in crates_array {
                        // Extract basic information for each matching crate
                        let name = crate_data.get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        
                        let description = crate_data.get("description")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        
                        let downloads = crate_data.get("downloads")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0);
                        
                        let max_version = crate_data.get("max_version")
                            .and_then(|v| v.as_str())
                            .unwrap_or("0.0.0")
                            .to_string();

                        results.push(CrateSearchResult {
                            name,
                            description,
                            downloads,
                            max_version,
                        });
                    }
                }
                
                Ok(results)
            }
            Ok(response) => Err(anyhow!("Crates.io search API error: {}", response.status())),
            Err(e) => Err(anyhow!("Failed to search crates: {}", e))
        }
    }
}

impl Clone for CratesIoClient {
    /// Creates a clone of the CratesIoClient
    /// 
    /// This is needed because the HTTP client is used across multiple async tasks
    /// and the reqwest::Client is designed to be cloned efficiently.
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            base_url: self.base_url.clone(),
        }
    }
}
