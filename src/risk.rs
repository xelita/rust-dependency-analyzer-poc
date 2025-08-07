use crate::types::*;
use crate::client::CratesIoClient;
use anyhow::Result;
use tracing::debug;

/// Risk assessment engine for evaluating dependency safety and reliability
/// 
/// Uses data from crates.io to calculate multi-factor risk scores across
/// five key dimensions: security, maintenance, maturity, adoption, and documentation.
/// Each factor is weighted according to its importance for overall project risk.
#[derive(Clone)]
pub struct RiskAssessment {
    crates_io_client: CratesIoClient,
}

impl RiskAssessment {
    /// Creates a new risk assessment engine
    pub fn new(crates_io_client: CratesIoClient) -> Self {
        Self {
            crates_io_client,
        }
    }

    /// Performs comprehensive risk assessment of a dependency
    /// 
    /// Calculates a weighted risk score combining five key factors:
    /// - Security (30%): Age, version maturity, maintenance patterns
    /// - Maintenance (25%): Update frequency, repository presence, documentation
    /// - Maturity (20%): Version stability, project age, description quality
    /// - Adoption (15%): Download counts, usage trends
    /// - Documentation (10%): Documentation URLs, descriptions, repository links
    /// 
    /// Higher scores indicate higher risk (0.0 = lowest risk, 10.0 = highest risk)
    /// 
    /// # Arguments
    /// * `dependency` - The dependency to assess
    /// 
    /// # Returns
    /// * `Ok(DependencyRisk)` - Complete risk assessment with score, factors, and alternatives
    /// * `Err` - If the assessment fails due to network or parsing errors
    pub async fn assess_dependency(&self, dependency: &Dependency) -> Result<DependencyRisk> {
        debug!("Assessing risk for dependency: {}", dependency.name);

        // Calculate individual risk scores for each dimension
        let security_score = self.calculate_security_score(&dependency).await;
        let maintenance_score = self.calculate_maintenance_score(&dependency).await;
        let maturity_score = self.calculate_maturity_score(&dependency).await;
        let adoption_score = self.calculate_adoption_score(&dependency).await;
        let documentation_score = self.calculate_documentation_score(&dependency).await;

        // Calculate weighted risk score (higher is riskier)
        // Weights reflect the relative importance of each factor for project risk
        let risk_score = (security_score * 0.3) +      // Security: Most critical factor
                        (maintenance_score * 0.25) +   // Maintenance: Very important for long-term stability
                        (maturity_score * 0.2) +       // Maturity: Important for API stability
                        (adoption_score * 0.15) +      // Adoption: Community support indicator
                        (documentation_score * 0.1);   // Documentation: Helpful but not critical

        // Identify specific risk factors based on the scores and crate data
        let risk_factors = self.identify_risk_factors(&dependency, 
                                                    security_score, maintenance_score, 
                                                    maturity_score, adoption_score, 
                                                    documentation_score).await;

        // Generate suggested alternatives for high-risk dependencies
        let alternatives = self.suggest_alternatives(&dependency).await?;

        Ok(DependencyRisk {
            name: dependency.name.clone(),
            version: dependency.version.clone(),
            risk_score,
            description: dependency.description.clone(),
            repository_url: dependency.repository_url.clone(),
            risk_factors,
            alternatives,
        })
    }

    /// Calculates security risk score based on crate age, version maturity, and maintenance
    /// 
    /// Security assessment factors:
    /// - Crate age: New crates (<1 year) have higher risk due to less testing
    /// - Version maturity: Pre-1.0 versions indicate unstable APIs
    /// - Maintenance activity: Unmaintained crates pose security risks
    /// - Crate availability: Crates not found on crates.io are high risk
    /// 
    /// # Arguments
    /// * `dependency` - The dependency to assess
    /// 
    /// # Returns
    /// Security risk score (0.0 = lowest risk, 10.0 = highest risk)
    async fn calculate_security_score(&self, dependency: &Dependency) -> f32 {
        let mut score = 5.0; // Start with neutral score

        // Get crate info to assess security based on maintenance and age
        if let Ok(crate_info) = self.crates_io_client.get_crate_info(&dependency.name).await {
            debug!("Found crate info for {}", dependency.name);
            
            // Assess based on age and maintenance indicators
            // Newer crates (less than 1 year) get slightly higher risk
            if let Ok(created_date) = chrono::DateTime::parse_from_rfc3339(&crate_info.created_at) {
                let created_utc = created_date.with_timezone(&chrono::Utc);
                let age_months = (chrono::Utc::now() - created_utc).num_days() / 30;
                if age_months < 12 {
                    score += 1.0; // New crates have slightly higher risk
                }
            }
            
            // Assess based on version maturity
            if crate_info.max_version.starts_with("0.") {
                score += 1.5; // Pre-1.0 versions have higher risk
            }
            
            // Assess based on activity (recent updates indicate maintenance)
            if let Ok(updated_date) = chrono::DateTime::parse_from_rfc3339(&crate_info.updated_at) {
                let updated_utc = updated_date.with_timezone(&chrono::Utc);
                let days_since_update = (chrono::Utc::now() - updated_utc).num_days();
                if days_since_update > 365 {
                    score += 2.0; // Not updated in over a year
                } else if days_since_update > 180 {
                    score += 1.0; // Not updated in 6 months
                }
            }
        } else {
            // If we can't find the crate on crates.io, that's a significant risk factor
            score += 3.0;
        }

        f32::min(score, 10.0)
    }

    /// Calculates maintenance risk score based on update frequency and project health indicators
    /// 
    /// Maintenance assessment factors:
    /// - Update recency: Recently updated crates are better maintained
    /// - Repository presence: Having a public repository indicates transparency
    /// - Documentation availability: Well-documented crates are better maintained
    /// - Response to time: Longer gaps between updates indicate maintenance issues
    /// 
    /// # Arguments
    /// * `dependency` - The dependency to assess
    /// 
    /// # Returns
    /// Maintenance risk score (0.0 = well maintained, 10.0 = poorly maintained)
    async fn calculate_maintenance_score(&self, dependency: &Dependency) -> f32 {
        let mut score = 5.0; // Start with neutral score

        if let Ok(crate_info) = self.crates_io_client.get_crate_info(&dependency.name).await {
            // Check how recently the crate was updated (primary maintenance indicator)
            if let Ok(updated_date) = chrono::DateTime::parse_from_rfc3339(&crate_info.updated_at) {
                let updated_utc = updated_date.with_timezone(&chrono::Utc);
                let days_since_update = (chrono::Utc::now() - updated_utc).num_days();
                
                // Score based on recency of updates
                match days_since_update {
                    0..=30 => score -= 2.0,   // Very recently updated (low risk)
                    31..=90 => score -= 1.0,  // Recently updated (lower risk)
                    91..=180 => score += 0.0, // Neutral - acceptable update frequency
                    181..=365 => score += 1.5, // Getting stale (moderate risk)
                    366..=730 => score += 3.0, // Very stale (high risk)
                    _ => score += 4.0,         // Ancient updates (very high risk)
                }
            }
            
            // Check if crate has repository information (indicates active maintenance)
            if crate_info.repository.is_none() {
                score += 1.0; // No repository link suggests poor maintenance practices
            }
            
            // Check if crate has documentation (indicates good maintenance practices)
            if crate_info.documentation.is_none() {
                score += 0.5; // No documentation link suggests lower maintenance quality
            }
        } else {
            // Can't find crate info - assume high maintenance risk
            score += 3.0;
        }

        f32::min(score, 10.0)
    }

    async fn calculate_maturity_score(&self, dependency: &Dependency) -> f32 {
        let mut score = 5.0; // Start with neutral score

        if let Ok(crate_info) = self.crates_io_client.get_crate_info(&dependency.name).await {
            // Check version maturity
            if crate_info.max_version.starts_with("0.0.") {
                score += 3.0; // Very early development
            } else if crate_info.max_version.starts_with("0.") {
                score += 1.5; // Pre-1.0, but more mature
            } else {
                score -= 1.0; // 1.0+ versions indicate maturity
            }
            
            // Check crate age (older crates are generally more mature)
            if let Ok(created_date) = chrono::DateTime::parse_from_rfc3339(&crate_info.created_at) {
                let created_utc = created_date.with_timezone(&chrono::Utc);
                let age_days = (chrono::Utc::now() - created_utc).num_days();
                
                match age_days {
                    0..=30 => score += 2.0,     // Very new (higher risk)
                    31..=90 => score += 1.5,    // New (some risk)
                    91..=365 => score += 0.5,   // Young but getting established
                    366..=730 => score -= 0.5,  // Established (lower risk)
                    _ => score -= 1.0,          // Mature (lowest risk)
                }
            }
            
            // Check if it has proper description (indicates maturity)
            if crate_info.description.is_none() || 
               crate_info.description.as_ref().map_or(true, |d| d.len() < 20) {
                score += 0.5;
            }
        } else {
            // Can't find crate - assume high risk
            score += 4.0;
        }

        f32::min(score, 10.0)
    }

    async fn calculate_adoption_score(&self, dependency: &Dependency) -> f32 {
        let mut score = 5.0; // Start with neutral score

        if let Ok(crate_info) = self.crates_io_client.get_crate_info(&dependency.name).await {
            // Score based on total downloads (more downloads = lower risk)
            match crate_info.downloads {
                0..=1_000 => score += 3.0,         // Very low adoption
                1_001..=10_000 => score += 2.0,    // Low adoption  
                10_001..=100_000 => score += 1.0,  // Moderate adoption
                100_001..=1_000_000 => score -= 0.5, // Good adoption
                _ => score -= 1.5,                  // High adoption (very low risk)
            }
            
            // Score based on recent downloads (indicates current usage)
            let recent_ratio = if crate_info.downloads > 0 {
                (crate_info.recent_downloads as f64) / (crate_info.downloads as f64)
            } else {
                0.0
            };
            
            match recent_ratio {
                r if r > 0.1 => score -= 1.0,      // High recent activity
                r if r > 0.05 => score -= 0.5,     // Moderate recent activity
                r if r > 0.01 => score += 0.0,     // Some recent activity
                _ => score += 1.0,                  // Low recent activity
            }
        } else {
            // Can't find crate - assume very low adoption
            score += 4.0;
        }

        f32::min(score, 10.0)
    }

    async fn calculate_documentation_score(&self, dependency: &Dependency) -> f32 {
        let mut score = 5.0; // Start with neutral score

        if let Ok(crate_info) = self.crates_io_client.get_crate_info(&dependency.name).await {
            // Check if it has documentation URL
            if crate_info.documentation.is_some() {
                score -= 1.5; // Has docs (lower risk)
            } else {
                score += 1.0; // No docs link
            }
            
            // Check if it has a homepage
            if crate_info.homepage.is_some() {
                score -= 0.5; // Has homepage (indicates better maintenance)
            }
            
            // Check description quality
            match &crate_info.description {
                Some(desc) if desc.len() > 50 => score -= 1.0, // Good description
                Some(desc) if desc.len() > 20 => score -= 0.5, // Decent description
                Some(_) => score += 0.5,                       // Poor description
                None => score += 1.5,                          // No description
            }
            
            // Check if it has repository information
            if crate_info.repository.is_some() {
                score -= 0.5; // Has repository link (good for finding docs/issues)
            } else {
                score += 1.0; // No repository link
            }
        } else {
            // Can't find crate - assume poor documentation
            score += 3.0;
        }

        f32::min(score, 10.0)
    }

    async fn identify_risk_factors(&self, dependency: &Dependency, 
                                 security_score: f32,
                                 maintenance_score: f32,
                                 maturity_score: f32,
                                 adoption_score: f32,
                                 documentation_score: f32) -> Vec<String> {
        let mut factors = Vec::new();

        // Add specific risk factors based on Crates.io data
        if let Ok(crate_info) = self.crates_io_client.get_crate_info(&dependency.name).await {
            // Version-based risk factors
            if crate_info.max_version.starts_with("0.0.") {
                factors.push("Very early development version (0.0.x)".to_string());
            } else if crate_info.max_version.starts_with("0.") {
                factors.push("Pre-1.0 version (API may be unstable)".to_string());
            }
            
            // Age-based risk factors
            if let Ok(created_date) = chrono::DateTime::parse_from_rfc3339(&crate_info.created_at) {
                let created_utc = created_date.with_timezone(&chrono::Utc);
                let age_days = (chrono::Utc::now() - created_utc).num_days();
                if age_days < 90 {
                    factors.push("Very new crate (less than 3 months old)".to_string());
                }
            }
            
            // Maintenance-based risk factors
            if let Ok(updated_date) = chrono::DateTime::parse_from_rfc3339(&crate_info.updated_at) {
                let updated_utc = updated_date.with_timezone(&chrono::Utc);
                let days_since_update = (chrono::Utc::now() - updated_utc).num_days();
                if days_since_update > 365 {
                    factors.push("Not updated in over a year".to_string());
                } else if days_since_update > 180 {
                    factors.push("Not updated in over 6 months".to_string());
                }
            }
            
            // Adoption-based risk factors
            if crate_info.downloads < 1_000 {
                factors.push("Very low download count (< 1,000)".to_string());
            } else if crate_info.downloads < 10_000 {
                factors.push("Low download count (< 10,000)".to_string());
            }
            
            // Documentation-based risk factors
            if crate_info.documentation.is_none() {
                factors.push("No documentation URL provided".to_string());
            }
            if crate_info.description.is_none() {
                factors.push("No description provided".to_string());
            }
            if crate_info.repository.is_none() {
                factors.push("No repository URL provided".to_string());
            }
        } else {
            factors.push("Crate not found on crates.io".to_string());
        }

        // General score-based risk factors
        if security_score > 7.0 {
            factors.push("High security risk".to_string());
        }

        if maintenance_score > 7.0 {
            factors.push("Poor maintenance record".to_string());
        }

        if maturity_score > 7.0 {
            factors.push("Low maturity/stability".to_string());
        }

        if adoption_score > 7.0 {
            factors.push("Low community adoption".to_string());
        }

        if documentation_score > 7.0 {
            factors.push("Poor documentation".to_string());
        }

        factors
    }

    async fn suggest_alternatives(&self, dependency: &Dependency) -> Result<Vec<Alternative>> {
        let mut alternatives = Vec::new();

        // First, try to get curated alternatives for well-known crates
        let curated_alternatives = match dependency.name.as_str() {
            "parking_lot" => vec![
                Alternative {
                    name: "std::sync".to_string(),
                    repository_url: "https://doc.rust-lang.org/std/sync/".to_string(),
                    reason: "Standard library alternative with better security audit coverage".to_string(),
                    migration_effort: MigrationEffort::Low,
                },
                Alternative {
                    name: "tokio::sync".to_string(),
                    repository_url: "https://github.com/tokio-rs/tokio".to_string(),
                    reason: "Async-aware synchronization primitives for async contexts".to_string(),
                    migration_effort: MigrationEffort::Medium,
                },
            ],
            "reqwest" => vec![
                Alternative {
                    name: "ureq".to_string(),
                    repository_url: "https://github.com/algesten/ureq".to_string(),
                    reason: "Lightweight HTTP client with minimal dependencies".to_string(),
                    migration_effort: MigrationEffort::Medium,
                },
                Alternative {
                    name: "hyper".to_string(),
                    repository_url: "https://github.com/hyperium/hyper".to_string(),
                    reason: "Lower-level HTTP implementation with more control".to_string(),
                    migration_effort: MigrationEffort::High,
                },
            ],
            "serde_json" => vec![
                Alternative {
                    name: "simd-json".to_string(),
                    repository_url: "https://github.com/simd-lite/simd-json".to_string(),
                    reason: "SIMD-accelerated JSON parsing for better performance".to_string(),
                    migration_effort: MigrationEffort::Low,
                },
            ],
            "tokio" => vec![
                Alternative {
                    name: "async-std".to_string(),
                    repository_url: "https://github.com/async-rs/async-std".to_string(),
                    reason: "Alternative async runtime with std-like API".to_string(),
                    migration_effort: MigrationEffort::High,
                },
            ],
            "rocksdb" => vec![
                Alternative {
                    name: "sled".to_string(),
                    repository_url: "https://github.com/spacejam/sled".to_string(),
                    reason: "Pure Rust embedded database with better safety guarantees".to_string(),
                    migration_effort: MigrationEffort::High,
                },
                Alternative {
                    name: "redb".to_string(),
                    repository_url: "https://github.com/cberner/redb".to_string(),
                    reason: "Simple, portable, high-performance embedded database".to_string(),
                    migration_effort: MigrationEffort::High,
                },
            ],
            "anyhow" => vec![
                Alternative {
                    name: "eyre".to_string(),
                    repository_url: "https://github.com/eyre-rs/eyre".to_string(),
                    reason: "Error handling with better debugging and customization".to_string(),
                    migration_effort: MigrationEffort::Low,
                },
            ],
            "clap" => vec![
                Alternative {
                    name: "structopt".to_string(),
                    repository_url: "https://github.com/TeXitoi/structopt".to_string(),
                    reason: "Derive-based CLI parsing (now integrated into clap)".to_string(),
                    migration_effort: MigrationEffort::Low,
                },
            ],
            _ => vec![], // Will search for alternatives below
        };

        // Add curated alternatives
        alternatives.extend(curated_alternatives);

        // If we don't have curated alternatives, search for similar crates
        if alternatives.is_empty() {
            // Try to search for alternatives using keywords from the crate description
            if let Ok(crate_info) = self.crates_io_client.get_crate_info(&dependency.name).await {
                if let Some(description) = &crate_info.description {
                    // Extract keywords for search (simple approach)
                    let search_terms = description
                        .split_whitespace()
                        .filter(|word| word.len() > 4) // Filter out short words
                        .take(3) // Take first 3 meaningful words
                        .collect::<Vec<&str>>()
                        .join(" ");

                    if !search_terms.is_empty() {
                        if let Ok(search_results) = self.crates_io_client.search_crates(&search_terms, 3).await {
                            for result in search_results {
                                // Don't suggest the same crate as an alternative
                                if result.name != dependency.name {
                                    // Determine migration effort based on download popularity
                                    let migration_effort = if result.downloads > 100_000 {
                                        MigrationEffort::Low  // Popular crates are usually easier to migrate to
                                    } else if result.downloads > 10_000 {
                                        MigrationEffort::Medium
                                    } else {
                                        MigrationEffort::High // Less popular might have fewer docs/examples
                                    };

                                    let reason = if let Some(desc) = &result.description {
                                        format!("Alternative with similar functionality: {}", desc)
                                    } else {
                                        "Alternative crate with similar functionality".to_string()
                                    };

                                    alternatives.push(Alternative {
                                        name: result.name.clone(),
                                        repository_url: format!("https://crates.io/crates/{}", result.name),
                                        reason,
                                        migration_effort,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        // If we still don't have alternatives, provide some generic suggestions
        if alternatives.is_empty() {
            // For common categories, suggest checking std library first
            let std_suggestion = match dependency.name.as_str() {
                name if name.contains("sync") || name.contains("mutex") || name.contains("lock") => {
                    Some(Alternative {
                        name: "std::sync".to_string(),
                        repository_url: "https://doc.rust-lang.org/std/sync/".to_string(),
                        reason: "Consider using standard library synchronization primitives".to_string(),
                        migration_effort: MigrationEffort::Low,
                    })
                }
                name if name.contains("hash") => {
                    Some(Alternative {
                        name: "std::collections::HashMap".to_string(),
                        repository_url: "https://doc.rust-lang.org/std/collections/".to_string(),
                        reason: "Consider using standard library collections".to_string(),
                        migration_effort: MigrationEffort::Low,
                    })
                }
                _ => None,
            };

            if let Some(alt) = std_suggestion {
                alternatives.push(alt);
            }
        }

        // Limit to 2 alternatives maximum
        alternatives.truncate(2);

        Ok(alternatives)
    }
}
