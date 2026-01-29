//! Domain model and drift detection

use crate::config::{DomainConfig, SyncState};
use crate::git::{CommitInfo, GitRepo};
use anyhow::Result;
use chrono::{DateTime, Utc};
use std::path::Path;

/// A service within a domain
#[derive(Debug, Clone)]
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

impl Service {
    /// Check if this service has drifted from its last sync
    pub fn has_drift(&self) -> bool {
        !self.drift_commits.is_empty()
    }

    /// Get drift severity (number of commits since last sync)
    pub fn drift_severity(&self) -> usize {
        self.drift_commits.len()
    }
}

/// A domain containing multiple services
#[derive(Debug, Clone)]
pub struct Domain {
    pub name: String,
    pub doc_path: String,
    pub services: Vec<Service>,
}

impl Domain {
    /// Check if any service in this domain has drifted
    pub fn has_drift(&self) -> bool {
        self.services.iter().any(|s| s.has_drift())
    }

    /// Get total drift commits across all services
    pub fn total_drift(&self) -> usize {
        self.services.iter().map(|s| s.drift_severity()).sum()
    }

    /// Get services that have drifted
    pub fn drifted_services(&self) -> Vec<&Service> {
        self.services.iter().filter(|s| s.has_drift()).collect()
    }
}

/// Try to open a git repo for a service path
/// Checks the service path itself and parent directories
fn open_git_repo_for_service(root: &Path, service_path: &str) -> Option<GitRepo> {
    let full_path = root.join(service_path);

    // Try the service path directly
    if let Ok(repo) = GitRepo::open(&full_path) {
        return Some(repo);
    }

    // Try parent directories
    let mut current = full_path.as_path();
    while let Some(parent) = current.parent() {
        if parent == root || parent.as_os_str().is_empty() {
            break;
        }
        if let Ok(repo) = GitRepo::open(parent) {
            return Some(repo);
        }
        current = parent;
    }

    None
}

/// Load all domains with their services and drift status
pub fn load_domains(root: &Path) -> Result<Vec<Domain>> {
    let sync_state = SyncState::load(root)?;
    let domain_configs = DomainConfig::load_all(root)?;

    let mut domains = Vec::new();

    for config in domain_configs {
        let domain_state = sync_state.domains.get(&config.name);
        let mut services = Vec::new();

        for service_name in &config.services {
            // Get the service path from sync state
            let service_path = sync_state
                .service_path(service_name)
                .map(|s| s.as_str())
                .unwrap_or(service_name);

            // Get last sync info for this service's domain
            let (last_synced_commit, last_sync_date) = domain_state
                .map(|d| (d.last_commit.clone(), d.last_sync_date))
                .unwrap_or((None, None));

            // Try to open git repo for this service
            let git_repo = open_git_repo_for_service(root, service_path);
            let has_git_repo = git_repo.is_some();

            let (latest_commit, drift_commits) = if let Some(repo) = git_repo {
                // Get latest commit for this service path
                let latest = repo.latest_commit_for_path(".").ok().flatten();

                // Get drift commits (commits since last sync)
                let drift = if let Some(ref hash) = last_synced_commit {
                    repo.commits_since_hash(".", hash).unwrap_or_default()
                } else if let Some(date) = last_sync_date {
                    repo.commits_since(".", date).unwrap_or_default()
                } else {
                    // No sync yet, get last 5 commits as "drift"
                    repo.recent_commits(".", 5).unwrap_or_default()
                };

                (latest, drift)
            } else {
                (None, Vec::new())
            };

            services.push(Service {
                name: service_name.clone(),
                path: service_path.to_string(),
                domain: config.name.clone(),
                last_synced_commit,
                last_sync_date,
                latest_commit,
                drift_commits,
                has_git_repo,
            });
        }

        domains.push(Domain {
            name: config.name,
            doc_path: config.doc_path,
            services,
        });
    }

    Ok(domains)
}

/// Load a single domain by name
pub fn load_domain(root: &Path, name: &str) -> Result<Option<Domain>> {
    let domains = load_domains(root)?;
    Ok(domains.into_iter().find(|d| d.name == name))
}

/// Load a single service by name
pub fn load_service(root: &Path, name: &str) -> Result<Option<Service>> {
    let domains = load_domains(root)?;
    for domain in domains {
        for service in domain.services {
            if service.name.to_lowercase() == name.to_lowercase() {
                return Ok(Some(service));
            }
        }
    }
    Ok(None)
}
