/// Configuration settings for dependency analysis
/// 
/// Controls various aspects of the analysis process including API rate limiting,
/// timeouts, and result filtering to ensure reliable operation.
#[derive(Debug, Clone)]
pub struct AnalysisConfig {
    /// Maximum number of concurrent HTTP requests to external APIs
    pub max_concurrent_requests: usize,
    
    /// Timeout for individual HTTP requests in seconds
   pub request_timeout_secs: u64,
    
    /// Number of highest-risk dependencies to include in results
    pub top_n_dependencies: usize,
}

impl Default for AnalysisConfig {
    /// Provides sensible default configuration values
    fn default() -> Self {
        Self {
            max_concurrent_requests: 10,
            request_timeout_secs: 30,
            top_n_dependencies: 5,
        }
    }
}
