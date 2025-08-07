#[cfg(test)]
mod tests {
    use crate::*;
    use crate::analyzer::DependencyAnalyzer;
    use std::cmp::Ordering;

    #[tokio::test]
    async fn test_dependency_analysis_basic() {
        let config = AnalysisConfig::default();
        let analyzer = DependencyAnalyzer::new(config);
        
        // This is a basic smoke test to ensure the analyzer can be instantiated
        assert_eq!(analyzer.config.top_n_dependencies, 5);
    }

    #[test]
    fn test_dependency_risk_scoring() {
        let mut deps = vec![
            DependencyRisk {
                name: "high-risk-crate".to_string(),
                version: "1.0.0".to_string(),
                risk_score: 8.5,
                description: Some("High risk dependency".to_string()),
                repository_url: Some("https://github.com/example/high-risk".to_string()),
                risk_factors: vec![
                    "Multiple critical vulnerabilities".to_string(),
                    "Unmaintained project".to_string(),
                ],
                alternatives: vec![
                    Alternative {
                        name: "safe-alternative".to_string(),
                        repository_url: "https://github.com/example/safe".to_string(),
                        reason: "Well-maintained with no known vulnerabilities".to_string(),
                        migration_effort: MigrationEffort::Medium,
                    }
                ],
            },
            DependencyRisk {
                name: "low-risk-crate".to_string(),
                version: "2.1.0".to_string(),
                risk_score: 3.2,
                description: Some("Stable, well-maintained dependency".to_string()),
                repository_url: Some("https://github.com/example/low-risk".to_string()),
                risk_factors: vec![],
                alternatives: vec![],
            },
            DependencyRisk {
                name: "medium-risk-crate".to_string(),
                version: "0.5.1".to_string(),
                risk_score: 6.1,
                description: None,
                repository_url: None,
                risk_factors: vec!["Pre-1.0 version".to_string()],
                alternatives: vec![],
            },
        ];

        // Test sorting by risk score (highest first)
        deps.sort_by(|a, b| b.risk_score.partial_cmp(&a.risk_score).unwrap_or(Ordering::Equal));
        
        assert_eq!(deps[0].name, "high-risk-crate");
        assert_eq!(deps[1].name, "medium-risk-crate");
        assert_eq!(deps[2].name, "low-risk-crate");
        
        // Verify risk scores are properly ordered
        assert!(deps[0].risk_score > deps[1].risk_score);
        assert!(deps[1].risk_score > deps[2].risk_score);
    }

    #[test]
    fn test_migration_effort_levels() {
        let efforts = vec![
            MigrationEffort::Low,
            MigrationEffort::Medium,
            MigrationEffort::High,
        ];

        // Ensure all migration effort levels are properly defined
        assert_eq!(efforts.len(), 3);
        
        // Test Debug trait implementation
        assert!(format!("{:?}", MigrationEffort::Low).contains("Low"));
        assert!(format!("{:?}", MigrationEffort::Medium).contains("Medium"));
        assert!(format!("{:?}", MigrationEffort::High).contains("High"));
    }

    #[test]
    fn test_analysis_result_structure() {
        let repo_analysis = RepositoryAnalysis {
            repository: "test/repo".to_string(),
            total_dependencies: 25,
            high_risk_dependencies: vec![
                DependencyRisk {
                    name: "test-dep".to_string(),
                    version: "1.0.0".to_string(),
                    risk_score: 7.5,
                    description: None,
                    repository_url: None,
                    risk_factors: vec!["Test risk factor".to_string()],
                    alternatives: vec![],
                }
            ],
        };

        let analysis_result = AnalysisResult {
            repositories: vec![repo_analysis],
            analysis_duration_secs: 2.34,
            timestamp: chrono::Utc::now(),
        };

        assert_eq!(analysis_result.repositories.len(), 1);
        assert_eq!(analysis_result.repositories[0].repository, "test/repo");
        assert_eq!(analysis_result.repositories[0].total_dependencies, 25);
        assert_eq!(analysis_result.repositories[0].high_risk_dependencies.len(), 1);
        assert!(analysis_result.analysis_duration_secs > 0.0);
    }

    #[test]
    fn test_dependency_structure() {
        let dep = Dependency {
            name: "serde".to_string(),
            version: "1.0.195".to_string(),
            repository_url: Some("https://github.com/serde-rs/serde".to_string()),
            description: Some("Serialization framework".to_string()),
        };

        assert_eq!(dep.name, "serde");
        assert_eq!(dep.version, "1.0.195");
        assert!(dep.repository_url.is_some());
        assert!(dep.description.is_some());
    }

    #[test]
    fn test_alternative_suggestion_structure() {
        let alternative = Alternative {
            name: "simd-json".to_string(),
            repository_url: "https://github.com/simd-lite/simd-json".to_string(),
            reason: "SIMD-accelerated JSON parsing for better performance".to_string(),
            migration_effort: MigrationEffort::High,
        };

        assert_eq!(alternative.name, "simd-json");
        assert!(!alternative.repository_url.is_empty());
        assert!(!alternative.reason.is_empty());
        assert!(matches!(alternative.migration_effort, MigrationEffort::High));
    }

    #[test]
    fn test_analysis_config_creation() {
        let config = AnalysisConfig {
            max_concurrent_requests: 10,
            request_timeout_secs: 30,
            top_n_dependencies: 5,
        };

        assert_eq!(config.max_concurrent_requests, 10);
        assert_eq!(config.request_timeout_secs, 30);
        assert_eq!(config.top_n_dependencies, 5);
    }

    #[test]
    fn test_dependency_analyzer_initialization() {
        let config = AnalysisConfig {
            max_concurrent_requests: 5,
            request_timeout_secs: 15,
            top_n_dependencies: 3,
        };

        let analyzer = DependencyAnalyzer::new(config.clone());
        assert_eq!(analyzer.config.max_concurrent_requests, 5);
        assert_eq!(analyzer.config.request_timeout_secs, 15);
        assert_eq!(analyzer.config.top_n_dependencies, 3);
    }

    #[test]
    fn test_crate_info_structure() {
        let crate_info = CrateInfo {
            name: "serde".to_string(),
            downloads: 150_000_000,
            recent_downloads: 5_000_000,
            max_version: "1.0.195".to_string(),
            created_at: "2017-05-13T10:30:00Z".to_string(),
            updated_at: "2024-01-15T14:20:00Z".to_string(),
            description: Some("Serialization framework".to_string()),
            documentation: Some("https://docs.rs/serde".to_string()),
            repository: Some("https://github.com/serde-rs/serde".to_string()),
            homepage: Some("https://serde.rs".to_string()),
        };

        assert_eq!(crate_info.name, "serde");
        assert_eq!(crate_info.downloads, 150_000_000);
        assert!(crate_info.description.is_some());
        assert!(crate_info.documentation.is_some());
    }

    #[test]
    fn test_crate_search_result_structure() {
        let search_result = CrateSearchResult {
            name: "tokio".to_string(),
            description: Some("An event-driven runtime for async applications".to_string()),
            downloads: 200_000_000,
            max_version: "1.35.1".to_string(),
        };

        assert_eq!(search_result.name, "tokio");
        assert!(search_result.description.is_some());
        assert!(search_result.downloads > 0);
    }

    #[test]
    fn test_risk_score_boundaries() {
        // Test that risk scores are within expected boundaries
        let low_risk = DependencyRisk {
            name: "test".to_string(),
            version: "1.0.0".to_string(),
            risk_score: 0.0,
            description: None,
            repository_url: None,
            risk_factors: vec![],
            alternatives: vec![],
        };

        let high_risk = DependencyRisk {
            name: "test".to_string(),
            version: "1.0.0".to_string(),
            risk_score: 10.0,
            description: None,
            repository_url: None,
            risk_factors: vec![],
            alternatives: vec![],
        };

        assert!(low_risk.risk_score >= 0.0);
        assert!(high_risk.risk_score <= 10.0);
    }

    #[test]
    fn test_config_defaults() {
        let config = AnalysisConfig::default();
        
        assert_eq!(config.max_concurrent_requests, 10);
        assert_eq!(config.request_timeout_secs, 30);
        assert_eq!(config.top_n_dependencies, 5);
    }

    #[test]
    fn test_analysis_result_timestamp() {
        let now = chrono::Utc::now();
        
        let result = AnalysisResult {
            repositories: vec![],
            analysis_duration_secs: 1.5,
            timestamp: now,
        };

        // Timestamp should be approximately equal to now
        let diff = (result.timestamp - now).num_milliseconds().abs();
        assert!(diff < 1000); // Within 1 second
    }
}
