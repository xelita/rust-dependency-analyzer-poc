use anyhow::Result;
use clap::Parser;
use dependency_analyser::{AnalysisConfig, DependencyAnalyzer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Command-line interface for the dependency analyzer
#[derive(Parser)]
#[command(name = "dependency-analyser")]
#[command(about = "Analyzes GitHub repositories for high-risk dependencies")]
struct Cli {
    /// GitHub repositories to analyze / default to provable
    #[arg(short, long, default_values = ["ProvableHQ/snarkVM", "ProvableHQ/snarkOS"])]
    repositories: Vec<String>,

    /// Number of highest-risk dependencies to report per repo (defaults to 5)
    #[arg(short, long, default_value = "5")]
    top_n: usize,

    /// Enable verbose logging for debugging and detailed progress tracking
    #[arg(short, long)]
    verbose: bool,
}

/// Main application entry point
///
/// Orchestrates the complete dependency analysis workflow:
/// 1. Parses command-line arguments
/// 2. Sets up logging based on verbosity level
/// 3. Configures the analysis engine
/// 4. Runs the analysis on specified repositories
/// 5. Outputs results
#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize logging
    let log_level = if cli.verbose { "debug" } else { "info" };
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(log_level))
        .with(tracing_subscriber::fmt::layer().with_target(false))
        .init();

    let repositories = cli.repositories;

    // Configure analysis config
    let config = AnalysisConfig {
        max_concurrent_requests: 10,
        request_timeout_secs: 30,
        top_n_dependencies: cli.top_n,
    };

    // Create analyzer and run analysis
    let analyzer = DependencyAnalyzer::new(config);
    let results = analyzer.analyze_repositories(&repositories).await?;

    // Output results with actionable insights
    for repo_result in &results.repositories {
        println!("\n🔍 Repository: {}", repo_result.repository);
        println!(
            "📊 Total dependencies analyzed: {}",
            repo_result.total_dependencies
        );
        println!("⚠️  Top {} riskiest dependencies:", cli.top_n);

        // Display each high-risk dependency with detailed information
        for (i, dep) in repo_result.high_risk_dependencies.iter().enumerate() {
            println!(
                "\n{}. {} (Risk Score: {:.1})",
                i + 1,
                dep.name,
                dep.risk_score
            );
            println!("   📦 Version: {}", dep.version);
            println!(
                "   📝 Description: {}",
                dep.description.as_deref().unwrap_or("No description")
            );

            if !dep.risk_factors.is_empty() {
                println!("   ⚠️  Risk factors:");
                for factor in &dep.risk_factors {
                    println!("      • {}", factor);
                }
            }

            // remediation / alternatives
            if !dep.alternatives.is_empty() {
                println!("   ✅ Suggested alternatives:");
                for alt in &dep.alternatives {
                    println!("      • {} - {}", alt.name, alt.reason);
                }
            }
        }
    }

    println!(
        "\n📈 Analysis completed in {:.2}s",
        results.analysis_duration_secs
    );

    Ok(())
}
