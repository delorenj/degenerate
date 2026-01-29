//! Sync operations for updating documentation state

use crate::config::SyncState;
use crate::domain::Domain;
use crate::git::GitRepo;
use anyhow::Result;
use chrono::Utc;
use std::path::Path;

/// Update the sync state for a domain
pub fn sync_domain(root: &Path, domain: &Domain) -> Result<()> {
    let mut state = SyncState::load(root)?;
    let git_repo = GitRepo::open(root)?;

    // Get current HEAD commit
    let head = git_repo.head_commit()?;

    // Update domain state
    if let Some(domain_state) = state.domains.get_mut(&domain.name) {
        domain_state.last_commit = Some(head.hash.clone());
        domain_state.last_sync_date = Some(Utc::now());
    }

    // Update sync marker in domain doc
    update_sync_marker(&domain.doc_path, &head.short_hash)?;

    // Save state
    state.last_sync = Some(Utc::now());
    state.save(root)?;

    Ok(())
}

/// Update all domains
pub fn sync_all(root: &Path, domains: &[Domain]) -> Result<()> {
    for domain in domains {
        sync_domain(root, domain)?;
    }
    Ok(())
}

/// Update the sync marker in a domain markdown file
fn update_sync_marker(doc_path: &str, commit_hash: &str) -> Result<()> {
    let content = std::fs::read_to_string(doc_path)?;
    let now = Utc::now().format("%Y-%m-%d %H:%M UTC");

    // Find and replace the sync marker section
    let new_content = if content.contains("<!-- degenerate:sync-marker -->") {
        // Replace everything after the marker until end of file or next section
        let parts: Vec<&str> = content.split("<!-- degenerate:sync-marker -->").collect();
        if parts.len() >= 2 {
            format!(
                "{}<!-- degenerate:sync-marker -->\nCommit: {}\nDate: {}\n",
                parts[0], commit_hash, now
            )
        } else {
            content
        }
    } else {
        // Append sync marker at end
        format!(
            "{}\n\n## Last Sync\n\n<!-- degenerate:sync-marker -->\nCommit: {}\nDate: {}\n",
            content.trim(),
            commit_hash,
            now
        )
    };

    std::fs::write(doc_path, new_content)?;
    Ok(())
}
