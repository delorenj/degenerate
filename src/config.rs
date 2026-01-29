//! Configuration and state management for degenerate

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Sync state persisted to docs/sync/last-sync.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncState {
    pub version: String,
    pub last_sync: Option<DateTime<Utc>>,
    pub domains: HashMap<String, DomainState>,
    pub service_paths: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainState {
    pub services: Vec<String>,
    pub last_commit: Option<String>,
    pub last_sync_date: Option<DateTime<Utc>>,
}

impl SyncState {
    /// Load sync state from file
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join("docs/sync/last-sync.json");
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read sync state from {:?}", path))?;
        serde_json::from_str(&content).with_context(|| "Failed to parse sync state JSON")
    }

    /// Save sync state to file
    pub fn save(&self, root: &Path) -> Result<()> {
        let path = root.join("docs/sync/last-sync.json");
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write sync state to {:?}", path))?;
        Ok(())
    }

    /// Get the path for a service relative to root (normalized lookup)
    pub fn service_path(&self, service: &str) -> Option<&String> {
        // Try exact match first
        if let Some(path) = self.service_paths.get(service) {
            return Some(path);
        }
        // Try normalized match (lowercase, no spaces, no hyphens)
        let normalized = Self::normalize_name(service);
        for (key, value) in &self.service_paths {
            if Self::normalize_name(key) == normalized {
                return Some(value);
            }
        }
        None
    }

    /// Normalize a service name for comparison (lowercase, no spaces, no hyphens)
    fn normalize_name(name: &str) -> String {
        name.to_lowercase().replace(' ', "").replace('-', "")
    }

    /// Get domain containing a service
    pub fn domain_for_service(&self, service: &str) -> Option<&str> {
        for (domain_name, domain) in &self.domains {
            if domain.services.contains(&service.to_string()) {
                return Some(domain_name);
            }
        }
        None
    }
}

/// Domain configuration from docs/domains/*.md
#[derive(Debug, Clone)]
pub struct DomainConfig {
    pub name: String,
    pub services: Vec<String>,
    pub doc_path: String,
}

impl DomainConfig {
    /// Load all domain configs from docs/domains/
    pub fn load_all(root: &Path) -> Result<Vec<Self>> {
        let domains_dir = root.join("docs/domains");
        let mut configs = Vec::new();

        for entry in std::fs::read_dir(&domains_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "md") {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
                    .to_string();

                // Parse the markdown to extract services from the table
                let content = std::fs::read_to_string(&path)?;
                let services = Self::extract_services(&content);

                configs.push(DomainConfig {
                    name,
                    services,
                    doc_path: path.to_string_lossy().to_string(),
                });
            }
        }

        Ok(configs)
    }

    /// Extract service names from the markdown table
    fn extract_services(content: &str) -> Vec<String> {
        let mut services = Vec::new();
        let mut in_table = false;
        let mut header_passed = false;

        for line in content.lines() {
            if line.starts_with("| Service") || line.starts_with("| **") {
                in_table = true;
                continue;
            }
            if in_table && line.starts_with("|---") {
                header_passed = true;
                continue;
            }
            if in_table && header_passed && line.starts_with('|') {
                // Parse table row: | **ServiceName** | ... |
                if let Some(first_cell) = line.split('|').nth(1) {
                    let cleaned = first_cell
                        .trim()
                        .trim_start_matches("**")
                        .trim_end_matches("**")
                        .to_string();
                    if !cleaned.is_empty() && !cleaned.starts_with("Service") {
                        services.push(cleaned);
                    }
                }
            }
            if in_table && !line.starts_with('|') {
                in_table = false;
                header_passed = false;
            }
        }

        services
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_services() {
        let content = r#"
# Domain: Test

## Services

| Service | Role | Tech Stack | Status |
|---------|------|------------|--------|
| **Bloodbank** | Event bus | Python | Active |
| **Holyfields** | Schema registry | TypeScript | Active |

Some other content.
"#;
        let services = DomainConfig::extract_services(content);
        assert_eq!(services, vec!["Bloodbank", "Holyfields"]);
    }
}
