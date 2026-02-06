# Degenerate - GOD Document

> **Guaranteed Organizational Document** - Developer-facing reference for Degenerate
>
> **Last Updated**: 2026-02-02
> **Domain**: Development Tools
> **Status**: Active

---

## Product Overview

**Degenerate** is a Rust CLI tool that tracks documentation state across the 33GOD ecosystem, detecting when code changes have drifted from documentation. The name embodies its mission: to fight the natural entropy ("degeneration") of documentation as codebases evolve.

In a multi-service, multi-agent architecture like 33GOD, documentation drift is inevitable. Code changes accumulate faster than documentation updates, creating a gap between what the docs say and what the code does. Degenerate provides early warning when this drift occurs, enabling proactive documentation maintenance.

**Key Capabilities:**
- Detect documentation drift by comparing git commit history against sync markers
- Generate drift reports with detailed commit-level information
- Sync documentation state to mark docs as current with the codebase
- Domain-level organization for tracking drift across logical service groupings
- Service-level granularity for identifying specific components needing attention
- Emit events to Bloodbank for alerting and observability

---

## Architecture Position

```mermaid
graph TB
    subgraph "33GOD Pipeline"
        GIT[Git Commits]
        DEG[Degenerate]
        DOCS[Domain Docs]
        BB[Bloodbank]
    end

    GIT -->|monitors commit history| DEG
    DOCS -->|reads sync markers| DEG
    DEG -->|updates sync markers| DOCS
    DEG -->|emits drift events| BB
```

**Role in Pipeline**: Degenerate serves as the documentation health monitor for the 33GOD ecosystem. It sits at the intersection of git history and documentation, providing continuous visibility into documentation currency. When code changes outpace documentation updates, Degenerate detects this drift and can alert the system via Bloodbank events.

---

## Event Contracts

### Bloodbank Events Emitted

| Event Name | Routing Key | Payload Schema | Trigger Condition |
|------------|-------------|----------------|-------------------|
| `degenerate.drift.detected` | `degenerate.drift.detected` | `DriftDetectedPayload` | When drift exceeds threshold during `drift` command |
| `degenerate.sync.completed` | `degenerate.sync.completed` | `SyncCompletedPayload` | When `sync` command successfully updates markers |

**`DriftDetectedPayload`**:
```json
{
  "domain": "string",
  "service": "string",
  "drift_commits": 5,
  "oldest_drift_commit": "abc1234",
  "newest_drift_commit": "def5678",
  "last_sync_date": "2026-02-01T10:00:00Z",
  "correlation_id": "uuid"
}
```

**`SyncCompletedPayload`**:
```json
{
  "domain": "string",
  "synced_at": "2026-02-02T14:30:00Z",
  "commit_hash": "abc123def456",
  "services_synced": ["service1", "service2"],
  "correlation_id": "uuid"
}
```

### Bloodbank Events Consumed

| Event Name | Routing Key | Handler | Purpose |
|------------|-------------|---------|---------|
| `git.commit.created` | `git.commit.#` | `handle_commit_event()` | Monitor for doc-related commits (future implementation) |

> **Note**: Event consumption is planned but not yet implemented. Currently, Degenerate operates as a CLI tool that must be invoked explicitly. Future versions may include a daemon mode that subscribes to git events.

---

## Non-Event Interfaces

### CLI Interface

```bash
# Check for documentation drift
degenerate drift [--domain <name>] [--show-commits]

# Sync documentation with current code state
degenerate sync [--dry-run] [--domain <name>] [--verbose]

# List all domains and their services
degenerate domains [--verbose]

# Show status of a specific service
degenerate service <name> [--commits]

# Initialize sync state
degenerate init [--force]

# Generate drift report
degenerate report [--output <file>] [--all]
```

**Global Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `-r, --root <path>` | Path to 33GOD root directory | `.` (current directory) |
| `-f, --format <type>` | Output format (text, json) | `text` |
| `-h, --help` | Print help information | - |
| `-V, --version` | Print version information | - |

**Commands:**

| Command | Description | Key Options |
|---------|-------------|-------------|
| `drift` | Check for documentation drift without syncing | `--domain`, `--show-commits` |
| `sync` | Sync documentation with current code state | `--dry-run`, `--domain`, `--verbose` |
| `domains` | List all domains and their services | `--verbose` |
| `service` | Show status of a specific service | `--commits` |
| `init` | Initialize sync state (first run) | `--force` |
| `report` | Generate drift report to file | `--output`, `--all` |

### Sync Markers

Documentation files include HTML comments that Degenerate uses to track synchronization state:

```markdown
## Last Sync

<!-- degenerate:sync-marker -->
Commit: abc123def456
Date: 2026-02-02 14:30 UTC
```

When `degenerate sync` runs, it:
1. Reads the current HEAD commit
2. Updates the sync marker with the new commit hash and date
3. Saves the sync state to `docs/sync/last-sync.json`

**Marker Location**: Sync markers should be placed at the end of domain documentation files, typically in a "Last Sync" section.

---

## Technical Deep-Dive

### Technology Stack

- **Language**: Rust (2024 edition, requires Rust 1.85+)
- **Async Runtime**: Tokio (full features)
- **Git Operations**: git2 (libgit2 bindings)
- **CLI Framework**: Clap 4.5 with derive macros
- **Serialization**: Serde + serde_json + serde_yaml
- **Date/Time**: Chrono with serde support
- **Terminal UI**: Colored 3.0 + Indicatif for progress
- **Markdown**: pulldown-cmark for parsing sync markers

### Architecture Pattern

Degenerate follows a **layered command architecture**:

```
main.rs           # CLI entry point, argument parsing
  |
  +-- commands/   # Command implementations
  |     +-- drift.rs
  |     +-- sync.rs
  |     +-- domains.rs
  |     +-- service.rs
  |     +-- init.rs
  |     +-- report.rs
  |
  +-- domain.rs   # Domain and Service models, drift detection logic
  +-- config.rs   # Configuration and state management
  +-- git.rs      # Git repository operations
  +-- sync.rs     # Sync marker update operations
```

**Key Design Decisions:**

1. **Async-First**: All commands are async functions using Tokio, enabling future concurrent operations and event emission.

2. **Domain-Centric Organization**: Rather than tracking individual files, Degenerate organizes services into domains, matching the 33GOD architectural hierarchy.

3. **Git as Source of Truth**: Drift is calculated by comparing commits since the last sync, not by file modification times. This provides accurate tracking even when files are touched without meaningful changes.

4. **State Persistence**: Sync state is stored in JSON format at `docs/sync/last-sync.json`, enabling Degenerate to track history across invocations.

### Key Implementation Details

#### Drift Detection Algorithm

```rust
// Pseudocode for drift detection
fn detect_drift(service: &Service) -> Vec<CommitInfo> {
    let last_synced_commit = service.last_synced_commit;
    let last_sync_date = service.last_sync_date;

    if let Some(hash) = last_synced_commit {
        // Get all commits since the last synced commit
        git_repo.commits_since_hash(service.path, hash)
    } else if let Some(date) = last_sync_date {
        // Fallback: get commits since the last sync date
        git_repo.commits_since(service.path, date)
    } else {
        // No sync yet: show last 5 commits as "drift"
        git_repo.recent_commits(service.path, 5)
    }
}
```

#### Sync Marker Update

The `update_sync_marker` function in `sync.rs` handles two cases:

1. **Existing marker**: Replace content after `<!-- degenerate:sync-marker -->` with new commit info
2. **No marker**: Append a new "Last Sync" section with the marker

```rust
fn update_sync_marker(doc_path: &str, commit_hash: &str) -> Result<()> {
    let content = std::fs::read_to_string(doc_path)?;
    let now = Utc::now().format("%Y-%m-%d %H:%M UTC");

    let new_content = if content.contains("<!-- degenerate:sync-marker -->") {
        // Replace existing marker content
        let parts: Vec<&str> = content.split("<!-- degenerate:sync-marker -->").collect();
        format!(
            "{}<!-- degenerate:sync-marker -->\nCommit: {}\nDate: {}\n",
            parts[0], commit_hash, now
        )
    } else {
        // Append new section
        format!(
            "{}\n\n## Last Sync\n\n<!-- degenerate:sync-marker -->\nCommit: {}\nDate: {}\n",
            content.trim(), commit_hash, now
        )
    };

    std::fs::write(doc_path, new_content)?;
    Ok(())
}
```

#### Domain Configuration Loading

Domains are loaded from markdown files in `docs/domains/`. The `DomainConfig::extract_services` function parses markdown tables to extract service names:

```rust
// Parses tables like:
// | Service | Role | Tech Stack | Status |
// |---------|------|------------|--------|
// | **Bloodbank** | Event bus | Python | Active |
fn extract_services(content: &str) -> Vec<String> {
    // Parse table rows, extract first cell (service name)
    // Remove bold markers (**) from service names
    // Return list of service names
}
```

### Data Models

#### SyncState

Persisted to `docs/sync/last-sync.json`:

```rust
pub struct SyncState {
    pub version: String,                           // State format version
    pub last_sync: Option<DateTime<Utc>>,          // Last global sync time
    pub domains: HashMap<String, DomainState>,     // Per-domain state
    pub service_paths: HashMap<String, String>,    // Service name -> path mapping
}

pub struct DomainState {
    pub services: Vec<String>,                     // Services in this domain
    pub last_commit: Option<String>,               // Last synced commit hash
    pub last_sync_date: Option<DateTime<Utc>>,     // Last sync timestamp
}
```

#### Domain and Service

In-memory models used during drift detection:

```rust
pub struct Domain {
    pub name: String,
    pub doc_path: String,
    pub services: Vec<Service>,
}

pub struct Service {
    pub name: String,
    pub path: String,
    pub domain: String,
    pub last_synced_commit: Option<String>,
    pub last_sync_date: Option<DateTime<Utc>>,
    pub latest_commit: Option<CommitInfo>,
    pub drift_commits: Vec<CommitInfo>,
    pub has_git_repo: bool,
}
```

#### CommitInfo

Git commit metadata:

```rust
pub struct CommitInfo {
    pub hash: String,           // Full commit hash
    pub short_hash: String,     // 7-character short hash
    pub message: String,        // First line of commit message
    pub author: String,         // Author name
    pub date: DateTime<Utc>,    // Commit timestamp
}
```

### Configuration

#### State File Location

- **Path**: `docs/sync/last-sync.json`
- **Created by**: `degenerate init`
- **Updated by**: `degenerate sync`

#### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DEGENERATE_ROOT` | Path to 33GOD root directory | `.` |

#### Directory Structure

Degenerate expects the following structure:

```
33GOD/
  docs/
    domains/
      infrastructure.md
      workspace-management.md
      development-tools.md
      ...
    sync/
      last-sync.json      # Sync state
      drift-report.md     # Generated report
  services/
    registry.yaml         # Service topology
```

---

## Development

### Setup

```bash
# Navigate to component directory
cd /home/delorenj/code/33GOD/degenerate

# Install Rust toolchain (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Ensure Rust 1.85+ is installed
rustup update stable

# Build the project
cargo build
```

### Running Locally

```bash
# From 33GOD root directory
cargo run --manifest-path degenerate/Cargo.toml -- <command>

# Or using mise (recommended)
mise run docs:drift
mise run docs:sync
mise run docs:domains
```

### Testing

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_extract_services
```

### Development Commands

```bash
# Format code
cargo fmt

# Run linter
cargo clippy

# Build release version
cargo build --release

# Check compilation without building
cargo check
```

---

## Deployment

Degenerate is deployed as a CLI tool bundled with the 33GOD repository. It is not a standalone service.

### Installation Methods

**Method 1: Cargo Install (Local Development)**
```bash
cargo install --path degenerate
```

**Method 2: Direct Execution (CI/CD)**
```bash
cargo run --manifest-path degenerate/Cargo.toml --release -- sync
```

**Method 3: Mise Tasks (Recommended)**

The 33GOD `mise.toml` includes tasks for common Degenerate operations:

```toml
[tasks."docs:sync"]
description = "Sync all domain documentation with current code state"
run = "cargo run --manifest-path degenerate/Cargo.toml -- sync"

[tasks."docs:drift"]
description = "Check for documentation drift"
run = "cargo run --manifest-path degenerate/Cargo.toml -- drift --show-commits"

[tasks."docs:domains"]
description = "List all domains and their services"
run = "cargo run --manifest-path degenerate/Cargo.toml -- domains"

[tasks."docs:report"]
description = "Generate drift report"
run = "cargo run --manifest-path degenerate/Cargo.toml -- report"
```

### CI/CD Integration

Degenerate can be integrated into CI/CD pipelines to enforce documentation hygiene:

```yaml
# Example GitHub Actions step
- name: Check documentation drift
  run: |
    cargo run --manifest-path degenerate/Cargo.toml --release -- drift
    if [ $? -ne 0 ]; then
      echo "Documentation drift detected. Please run 'degenerate sync' and commit."
      exit 1
    fi
```

---

## Drift Detection Logic

### How Drift is Calculated

1. **Load Sync State**: Read `docs/sync/last-sync.json` to get the last synced commit for each domain.

2. **Query Git History**: For each service, query the git repository for commits since the last synced commit.

3. **Count Drift**: The number of commits that have occurred since the last sync represents the "drift severity."

4. **Aggregate by Domain**: Sum the drift across all services in a domain to get domain-level drift.

### Drift Severity Interpretation

| Drift Commits | Severity | Recommended Action |
|---------------|----------|-------------------|
| 0 | None | Documentation is current |
| 1-5 | Low | Review changes, sync if significant |
| 6-20 | Medium | Sync soon, review for doc updates needed |
| 20+ | High | Immediate attention required |

### Sync Workflow

```mermaid
sequenceDiagram
    participant User
    participant DEG as Degenerate CLI
    participant GIT as Git Repository
    participant STATE as last-sync.json
    participant DOCS as Domain Docs

    User->>DEG: degenerate sync
    DEG->>GIT: Get HEAD commit
    GIT-->>DEG: Return commit info
    DEG->>STATE: Load current state
    STATE-->>DEG: Return sync state
    DEG->>DEG: Update domain states
    DEG->>DOCS: Update sync markers
    DEG->>STATE: Save updated state
    DEG->>User: Sync complete
```

---

## Git Monitoring

### Repository Discovery

Degenerate discovers git repositories by:

1. **Direct Path**: Check if the service path itself is a git repository
2. **Parent Directories**: Walk up the directory tree looking for a `.git` directory
3. **Root Repository**: Fall back to the 33GOD root repository

This handles both submodule-based and monorepo-based project structures.

### Commit Filtering

When calculating drift, Degenerate filters commits that touched the service path:

```rust
fn commit_touches_path(&self, commit: &Commit, path: &str) -> Result<bool> {
    let tree = commit.tree()?;
    let parent_tree = commit.parent(0)?.tree()?;

    let mut diff_opts = DiffOptions::new();
    diff_opts.pathspec(path);

    let diff = self.repo.diff_tree_to_tree(
        Some(&parent_tree),
        Some(&tree),
        Some(&mut diff_opts)
    )?;

    Ok(diff.deltas().len() > 0)
}
```

This ensures that only commits relevant to the service are counted as drift.

---

## Sync Markers

### Format

```markdown
<!-- degenerate:sync-marker -->
Commit: <short_hash>
Date: <YYYY-MM-DD HH:MM UTC>
```

### Placement

Sync markers should be placed at the end of domain documentation files, typically in a dedicated section:

```markdown
# Domain: Infrastructure

... domain content ...

## Last Sync

<!-- degenerate:sync-marker -->
Commit: abc1234
Date: 2026-02-02 14:30 UTC
```

### Manual vs Automatic

- **Automatic**: The `degenerate sync` command updates markers automatically
- **Manual**: If needed, markers can be added manually, but they will be overwritten on the next sync

---

## Troubleshooting

### Common Issues

| Issue | Cause | Solution |
|-------|-------|----------|
| "Failed to read sync state" | Missing `last-sync.json` | Run `degenerate init` |
| "No git repo found" | Service path is not in a git repository | Check service paths in registry |
| "Domain not found" | Domain name doesn't match file name | Check `docs/domains/*.md` file names |
| Service shows no drift but has changes | Commits don't touch service path | Check pathspec filtering |

### Debug Commands

```bash
# Verbose domain listing
degenerate domains --verbose

# Show commits for specific service
degenerate service bloodbank --commits

# Dry run sync to see what would be updated
degenerate sync --dry-run --verbose

# Check specific domain
degenerate drift --domain infrastructure --show-commits
```

### Log Locations

Degenerate does not maintain persistent logs. For debugging:

1. Use `--verbose` flag on commands that support it
2. Check terminal output for colored error messages
3. Inspect `docs/sync/last-sync.json` for state issues

---

## References

- **Domain Doc**: `docs/domains/development-tools/GOD.md`
- **System Doc**: `docs/GOD.md`
- **Source**: `degenerate/`
- **Registry**: `services/registry.yaml`
- **Mise Tasks**: `mise.toml` (docs:* tasks)
- **Sync State**: `docs/sync/last-sync.json`
- **Drift Reports**: `docs/sync/drift-report.md`
