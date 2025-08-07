# Dependency Risk Analyzer

[![Rust](https://img.shields.io/badge/rust-1.70+-blue.svg)](https://www.rust-lang.org)
[![Docker](https://img.shields.io/badge/docker-ready-green.svg)](https://www.docker.com)

 Rust service that analyzes GitHub repositories for high-risk dependencies and provides security-focused alternatives.

## 🎯 Purpose

Identify the top 5 highest-risk dependencies in Rust projects and suggest 1-2 safer alternatives per dependency, with a focus on:
- **Security risk assessment** (crate age, version maturity, maintenance)
- **Maintenance status** (project activity and update frequency)
- **Community adoption** (download statistics and usage patterns)
- **Long-term stability** (version maturity and project age)
- **Documentation quality** (comprehensive documentation availability)

## 🚀 Quick Start

### Prerequisites
- Rust 1.70+ 
- Docker (optional)

### Local Development
```bash
# Clone repository
git clone <repository-url>
cd dependency-analyser-tbzwrt

# Build and run
cargo build --release
cargo run -- --help

# Run tests (note: some tests may need updates)
cargo test

# Analyze default repositories (ProvableHQ/snarkVM, ProvableHQ/snarkOS)
cargo run -- --verbose

# Analyze custom repositories
cargo run -- --repositories "rust-lang/cargo" "tokio-rs/tokio" --top-n 3
```

### Docker Deployment
```bash
# Build container
docker build -t dependency-analyser .

# Run analysis
docker run --rm dependency-analyser

# Run with custom parameters
docker run --rm dependency-analyser --repositories "custom/repo" --verbose
```

## 📊 Sample Output

```
🔍 Repository: ProvableHQ/snarkVM
📊 Total dependencies analyzed: 87
⚠️  Top 5 riskiest dependencies:

1. parking_lot (Risk Score: 7.2)
   📦 Version: 0.12.1
   📝 Description: More efficient synchronization primitives
   ⚠️  Risk factors:
      • Pre-1.0 version (API may be unstable)
      • Not updated in over 6 months
      • Low community adoption
   ✅ Suggested alternatives:
      • std::sync - Standard library alternative with better security audit coverage
      • tokio::sync - Async-aware synchronization primitives for async contexts

2. some-crate (Risk Score: 6.8)
   📦 Version: 0.3.1
   📝 Description: Example d``ependency with various risk factors
   ⚠️  Risk factors:
      • Very new crate (less than 3 months old)
      • No documentation URL provided
   ✅ Suggested alternatives:
      • well-established-alternative - Mature alternative with extensive community support

📈 Analysis completed in 4.32s
```

## 🏗️ Architecture

### Core Components

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│ CLI Interface   │───▶│ DependencyAnalyzer│───▶│ Risk Assessment │
└─────────────────┘    └──────────────────┘    └─────────────────┘
                                │                        │
                                ▼                        ▼
                       ┌──────────────────┐    ┌─────────────────┐
                       │ GitHub Client    │    │ Crates.io API   │
                       └──────────────────┘    └─────────────────┘
```

### Risk Scoring Algorithm

**Weighted Multi-Factor Assessment:**
- **Security (30%)**: Crate age, version maturity, maintenance patterns
- **Maintenance (25%)**: Update frequency, repository presence, documentation  
- **Maturity (20%)**: Version stability, project age, description quality
- **Adoption (15%)**: Download counts, usage trends
- **Documentation (10%)**: Documentation URLs, descriptions, repository links

**Risk Factor Examples:**
- Pre-1.0 versions (API instability)
- Crates not updated in 6+ months
- Very new crates (< 3 months old)
- Low download counts (< 10,000)
- Missing documentation or repository links

### Data Sources

1. **GitHub REST API**
   - Repository metadata and file contents
   - Cargo.toml dependency extraction
   - Project structure discovery

2. **Crates.io API**
   - Real-time crate metadata (downloads, versions, dates)
   - Crate search and alternative discovery
   - Maintenance and documentation indicators

## 🔧 Configuration

### Environment Variables
```bash
# Optional: GitHub token for higher rate limits
export GITHUB_TOKEN=your_token_here

# Optional: Custom API timeout (seconds)
export REQUEST_TIMEOUT=30
```

### Command Line Options
```bash
Options:
  -r, --repositories <REPOSITORIES>  GitHub repositories to analyze [default: ProvableHQ/snarkVM ProvableHQ/snarkOS]
  -t, --top-n <TOP_N>                Number of highest-risk dependencies to report [default: 5]
  -v, --verbose                      Enable verbose logging for debugging and detailed progress tracking
  -h, --help                         Print help
```

## 🧪 Testing

### Test Suite
```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Test coverage (requires cargo-tarpaulin)
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

### Test Categories
- **Unit Tests**: Individual component testing
- **Integration Tests**: End-to-end workflow validation  
- **Note**: Some tests may need updates after recent refactoring

## 🚀 Production Considerations

### Performance
- **Concurrent Processing**: Rate-limited parallel dependency analysis
- **Request Batching**: Efficient GitHub API usage
- **Memory Management**: Streaming large repository analyses
- **Caching Strategy**: HTTP client connection reuse

### Reliability
- **Graceful Degradation**: Partial results on API failures
- **Timeout Handling**: 30-second per-dependency timeout
- **Error Recovery**: Continue analysis despite individual failures
- **Rate Limit Compliance**: GitHub API rate limiting built-in

### Security
- **No Credential Storage**: Uses environment variables only
- **API Key Rotation**: Supports multiple GitHub tokens  
- **Risk Assessment**: Data-driven analysis using crates.io metadata
- **Input Validation**: Repository name sanitization

### Monitoring
- **Structured Logging**: JSON-formatted logs for production
- **Metrics Collection**: Analysis duration and success rates
- **Health Checks**: API connectivity validation
- **Error Tracking**: Categorized failure analysis

### Scalability
- **Horizontal Scaling**: Stateless design enables load balancing
- **Resource Management**: Configurable concurrency limits
- **API Efficiency**: Minimal requests per repository
- **Container Ready**: Multi-stage Docker builds

## 📋 API Rate Limits

### GitHub API Limits
- **Unauthenticated**: 60 requests/hour
- **Authenticated**: 5,000 requests/hour
- **Recommendation**: Use GitHub token for production

### Built-in Protections
- Semaphore-based request limiting
- Exponential backoff on rate limit errors
- Request queuing for burst protection

## 🛠️ Development

### Project Structure
```
src/
├── main.rs              # CLI interface and application entry
├── analyzer.rs          # Core dependency analysis logic
├── client.rs            # GitHub and Crates.io API clients
├── risk.rs             # Risk assessment and scoring algorithms
├── types.rs            # Data structures and models
├── config.rs           # Configuration management
└── tests.rs            # Test suite
```

### Adding New Risk Factors
1. Extend `calculate_*_score` methods in `risk.rs`
2. Update risk factor weights in `assess_dependency`
3. Add corresponding test cases
4. Update documentation

### Adding New Alternative Suggestions
1. Extend the match statement in `suggest_alternatives`
2. Include migration effort assessment
3. Provide clear reasoning for alternatives
4. Test with actual dependencies

## ✅ Current Status

**✅ Core Functionality Verified:**
- Application builds and runs successfully
- CLI interface working with default ProvableHQ repositories
- Crates.io API integration functioning
- Risk assessment algorithm operational
- Alternative suggestion system active

**📊 Recent Updates:**
- Refactored to use Crates.io API instead of GitHub Security Advisories
- Simplified data-driven risk assessment approach
- Enhanced CLI with better default values
- Comprehensive code documentation added
- File structure reorganized (github.rs → client.rs)

**⚠️ Known Issues:**
- Some unit tests need updates after recent refactoring
- Test file references outdated struct fields

## 📜 License

MIT License - see [LICENSE](LICENSE) file for details.

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/new-feature`
3. Make changes with tests: `cargo test`
4. Commit changes: `git commit -am 'Add new feature'`
5. Push to branch: `git push origin feature/new-feature`
6. Submit a Pull Request

## 📞 Support

For production support or feature requests, please open an issue with:
- **Environment details** (Rust version, OS, Docker version)
- **Configuration used** (command line arguments, environment variables)
- **Expected vs actual behavior**
- **Log output** (with `--verbose` flag enabled)
