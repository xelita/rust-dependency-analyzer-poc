use crate::config::AnalysisConfig;
use crate::client::{GitHubClient, CratesIoClient};
use crate::risk::RiskAssessment;
use crate::types::*;
use anyhow::{Result, anyhow};
use std::time::{Duration, Instant};
use tokio::time::timeout;
use tracing::{info, warn, error};
use std::collections::HashMap;

/// Main dependency analysis engine
/// 
/// Orchestrates the complete dependency analysis process:
/// 1. Fetches Cargo.toml files from GitHub repositories
/// 2. Parses dependency information 
/// 3. Performs risk assessment using crates.io data
/// 4. Identifies high-risk dependencies
/// 5. Suggests alternatives for fixing dependencies
pub struct DependencyAnalyzer {
    pub config: AnalysisConfig,
    github_client: GitHubClient,
    risk_assessment: RiskAssessment,
}

impl DependencyAnalyzer {
    /// Creates a new dependency analyzer with the specified configuration
    pub fn new(config: AnalysisConfig) -> Self {
        let timeout_duration = Duration::from_secs(config.request_timeout_secs);
        let github_client = GitHubClient::new(timeout_duration);
        let crates_io_client = CratesIoClient::new(timeout_duration);
        let risk_assessment = RiskAssessment::new(crates_io_client.clone());

        Self {
            config,
            github_client,
            risk_assessment,
        }
    }

    /// Analyzes multiple repositories for dependency risks
    pub async fn analyze_repositories(&self, repositories: &[String]) -> Result<AnalysisResult> {
        let start_time = Instant::now();
        info!("Starting analysis of {} repositories", repositories.len());

        let mut repository_analyses = Vec::new();

        // Process each repository sequentially to avoid overwhelming APIs
        for repo in repositories {
            info!("Analyzing repository: {}", repo);
            match self.analyze_single_repository(repo).await {
                Ok(analysis) => repository_analyses.push(analysis),
                Err(e) => {
                    error!("Failed to analyze repository {}: {}", repo, e);
                    // Add empty analysis for failed repositories to maintain consistency
                    repository_analyses.push(RepositoryAnalysis {
                        repository: repo.clone(),
                        total_dependencies: 0,
                        high_risk_dependencies: vec![],
                    });
                }
            }
        }

        let analysis_duration = start_time.elapsed();
        
        Ok(AnalysisResult {
            repositories: repository_analyses,
            analysis_duration_secs: analysis_duration.as_secs_f64(),
            timestamp: chrono::Utc::now(),
        })
    }

    /// Analyzes a single repository for dependency risks
    async fn analyze_single_repository(&self, repo: &str) -> Result<RepositoryAnalysis> {
        let (owner, repo_name) = parse_repository_string(repo)?;
        
        // Extract dependencies from Cargo.toml files
        let dependencies = self.extract_dependencies(&owner, &repo_name).await?;
        info!("Found {} dependencies in {}", dependencies.len(), repo);

        let mut dependency_risks = Vec::new();

        // Analyze each dependency concurrently (with rate limiting)
        let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(self.config.max_concurrent_requests));
        let mut tasks = Vec::new();

        for dependency in dependencies.iter() {
            let permit = semaphore.clone().acquire_owned().await?;
            let risk_assessment = self.risk_assessment.clone();
            let dependency = dependency.clone();
            
            let task = tokio::spawn(async move {
                let _permit = permit; // Keep permit alive
                timeout(
                    Duration::from_secs(30),
                    risk_assessment.assess_dependency(&dependency)
                ).await
            });
            
            tasks.push(task);
        }

        // Collect results
        for task in tasks.into_iter() {
            if let Ok(Ok(Ok(risk))) = task.await {
                dependency_risks.push(risk);
            }
        }

        // Sort by risk score (highest first) and take top N
        dependency_risks.sort_by(|a, b| b.risk_score.partial_cmp(&a.risk_score).unwrap_or(std::cmp::Ordering::Equal));
        dependency_risks.truncate(self.config.top_n_dependencies);

        Ok(RepositoryAnalysis {
            repository: repo.to_string(),
            total_dependencies: dependencies.len(),
            high_risk_dependencies: dependency_risks,
        })
    }

    async fn extract_dependencies(&self, owner: &str, repo: &str) -> Result<Vec<Dependency>> {
        let mut dependencies = Vec::new();

        // Get root Cargo.toml
        match self.get_cargo_toml_dependencies(owner, repo, "Cargo.toml").await {
            Ok(mut deps) => dependencies.append(&mut deps),
            Err(e) => warn!("Failed to get root Cargo.toml for {}/{}: {}", owner, repo, e),
        }

        // Try to find workspace members
        if let Ok(workspace_members) = self.find_workspace_members(owner, repo).await {
            for member in workspace_members {
                let cargo_path = format!("{}/Cargo.toml", member);
                match self.get_cargo_toml_dependencies(owner, repo, &cargo_path).await {
                    Ok(mut deps) => dependencies.append(&mut deps),
                    Err(e) => warn!("Failed to get Cargo.toml for {}: {}", cargo_path, e),
                }
            }
        }

        // Deduplicate dependencies by name > Hashmap
        let mut unique_deps = HashMap::new();
        for dep in dependencies {
            unique_deps.insert(dep.name.clone(), dep);
        }

        Ok(unique_deps.into_values().collect())
    }

    async fn get_cargo_toml_dependencies(&self, owner: &str, repo: &str, path: &str) -> Result<Vec<Dependency>> {
        let content = self.github_client.get_file_content(owner, repo, path).await?;
        let cargo_toml: toml::Value = content.parse()?;
        
        let mut dependencies = Vec::new();

        // Parse regular dependencies
        if let Some(deps) = cargo_toml.get("dependencies").and_then(|d| d.as_table()) {
            for (name, spec) in deps {
                if let Some(dep) = self.parse_dependency_spec(name, spec) {
                    dependencies.push(dep);
                }
            }
        }

        // Parse dev dependencies
        if let Some(deps) = cargo_toml.get("dev-dependencies").and_then(|d| d.as_table()) {
            for (name, spec) in deps {
                if let Some(dep) = self.parse_dependency_spec(name, spec) {
                    dependencies.push(dep);
                }
            }
        }

        // Parse build dependencies
        if let Some(deps) = cargo_toml.get("build-dependencies").and_then(|d| d.as_table()) {
            for (name, spec) in deps {
                if let Some(dep) = self.parse_dependency_spec(name, spec) {
                    dependencies.push(dep);
                }
            }
        }

        Ok(dependencies)
    }

    fn parse_dependency_spec(&self, name: &str, spec: &toml::Value) -> Option<Dependency> {
        let version = match spec {
            toml::Value::String(v) => v.clone(),
            toml::Value::Table(table) => {
                table.get("version")?.as_str()?.to_string()
            }
            _ => return None,
        };

        Some(Dependency {
            name: name.to_string(),
            version,
            repository_url: None, 
            description: None,
        })
    }

    async fn find_workspace_members(&self, owner: &str, repo: &str) -> Result<Vec<String>> {
        let content = self.github_client.get_file_content(owner, repo, "Cargo.toml").await?;
        let cargo_toml: toml::Value = content.parse()?;
        
        if let Some(workspace) = cargo_toml.get("workspace") {
            if let Some(members) = workspace.get("members").and_then(|m| m.as_array()) {
                let mut member_paths = Vec::new();
                for member in members {
                    if let Some(path) = member.as_str() {
                        member_paths.push(path.to_string());
                    }
                }
                return Ok(member_paths);
            }
        }

        Ok(vec![])
    }
}

// Clone implementations for shared usage
impl Clone for GitHubClient {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            base_url: self.base_url.clone(),
        }
    }
}

fn parse_repository_string(repo: &str) -> Result<(String, String)> {
    let parts: Vec<&str> = repo.split('/').collect();
    if parts.len() != 2 {
        return Err(anyhow!("Invalid repository format. Expected 'owner/repo', got '{}'", repo));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}
