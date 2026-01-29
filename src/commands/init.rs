//! Initialize sync state command

use crate::config::SyncState;
use anyhow::Result;
use colored::Colorize;
use std::path::Path;

pub async fn run(root: &Path, force: bool) -> Result<()> {
    let sync_path = root.join("docs/sync/last-sync.json");

    if sync_path.exists() && !force {
        println!(
            "{}",
            "Sync state already exists. Use --force to reinitialize.".yellow()
        );
        return Ok(());
    }

    println!(
        "{}",
        "🚀 Initializing degenerate sync state...".cyan().bold()
    );

    // Load current state or create default
    let state = if sync_path.exists() {
        SyncState::load(root)?
    } else {
        // Create default state
        println!("  {} Creating default sync state", "→".cyan());
        let content = include_str!("../../../docs/sync/last-sync.json");
        serde_json::from_str(content)?
    };

    // Ensure directories exist
    std::fs::create_dir_all(root.join("docs/sync"))?;
    std::fs::create_dir_all(root.join("docs/domains"))?;

    // Save state
    state.save(root)?;

    println!(
        "{}",
        "✓ Initialization complete. Run `degenerate drift` to check status.".green()
    );

    Ok(())
}
