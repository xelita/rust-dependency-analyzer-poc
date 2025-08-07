/// Complete analysis result for multiple repositories
#[derive(Debug, Clone)]
pub struct AnalysisResult {
    pub repositories: Vec<RepositoryAnalysis>,
    pub analysis_duration_secs: f64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Analysis result for a single repository
#[derive(Debug, Clone)]
pub struct RepositoryAnalysis {
    pub repository: String,
    pub total_dependencies: usize,
    pub high_risk_dependencies: Vec<DependencyRisk>,
}

/// Risk assessment result for a single dependency
#[derive(Debug, Clone)]
pub struct DependencyRisk {
    pub name: String,
    pub version: String,
    pub risk_score: f32,
    pub description: Option<String>,
    pub repository_url: Option<String>,
    pub risk_factors: Vec<String>,
    pub alternatives: Vec<Alternative>,
}

/// Suggested alternative to a risky dependency
#[derive(Debug, Clone)]
pub struct Alternative {
    pub name: String,
    pub repository_url: String,
    pub reason: String,
    pub migration_effort: MigrationEffort,
}

/// (Fake) Migration effort estimation for switching to an alternative dependency
#[derive(Debug, Clone)]
pub enum MigrationEffort {
    Low,
    Medium,
    High,
}

/// Basic dependency information extracted from Cargo.toml
#[derive(Debug, Clone)]
pub struct Dependency {
    pub name: String,
    pub version: String,
    pub repository_url: Option<String>,
    pub description: Option<String>,
}

/// crate information from crates.io API
#[derive(Debug, Clone)]
pub struct CrateInfo {
    pub name: String,
    pub downloads: u64,
    pub recent_downloads: u64,
    pub max_version: String,
    pub created_at: String,
    pub updated_at: String,
    pub description: Option<String>,
    pub documentation: Option<String>,
    pub repository: Option<String>,
    pub homepage: Option<String>,
}

/// Search result from crates.io search API
#[derive(Debug, Clone)]
pub struct CrateSearchResult {
    pub name: String,
    pub description: Option<String>,
    pub downloads: u64,
    pub max_version: String,
}
