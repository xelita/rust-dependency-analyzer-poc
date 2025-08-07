# Dependency Risk Analyzer

[![Rust](https://img.shields.io/badge/rust-1.70+-blue.svg)](https://www.rust-lang.org)
[![Docker](https://img.shields.io/badge/docker-ready-green.svg)](https://www.docker.com)

 Rust service that analyzes GitHub repositories for high-risk dependencies and provides security-focused alternatives.

## Purpose

Identify the top 5 highest-risk dependencies in Rust projects and suggest 1-2 safer alternatives per dependency, with a focus on:
- **Security risk assessment** (crate age, version maturity, maintenance)
- **Maintenance status** (project activity and update frequency)
- **Community adoption** (download statistics and usage patterns)
- **Long-term stability** (version maturity and project age)
- **Documentation quality** (comprehensive documentation availability)

## Quick Start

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

# Run analysis (defaults to ProvableHQ repositories)
docker run --rm dependency-analyser /app/main

# Run with custom parameters
docker run --rm dependency-analyser /app/main --repositories "rust-lang/cargo" --top-n 3 --verbose

# Show help
docker run --rm dependency-analyser /app/main --help
```

## Architecture

### Risk Scoring Custom Algorithm

**Weighted Multi-Factor Assessment:**
- **Security (30%)**: Crate age, version maturity, maintenance patterns
- **Maintenance (25%)**: Update frequency, repository presence, documentation  
- **Maturity (20%)**: Version stability, project age, description quality
- **Adoption (15%)**: Download counts, usage trends
- **Documentation (10%)**: Documentation URLs, descriptions, repository links

### External Services

1. **GitHub REST API**
   - Repository metadata and file contents
   - Cargo.toml dependency extraction
   - Project structure discovery

2. **Crates.io API**
   - Real-time crate metadata (downloads, versions, dates)
   - Crate search and alternative discovery
   - Maintenance and documentation indicators

## Configuration

### Command Line Options
```bash
Options:
  -r, --repositories <REPOSITORIES>  GitHub repositories to analyze [default: ProvableHQ/snarkVM ProvableHQ/snarkOS]
  -t, --top-n <TOP_N>                Number of highest-risk dependencies to report [default: 5]
  -v, --verbose                      Enable verbose logging for debugging and detailed progress tracking
  -h, --help                         Print help
```