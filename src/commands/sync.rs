//! Sync command implementation

use crate::domain::{load_domain, load_domains};
use crate::sync::{sync_all, sync_domain};
use anyhow::Result;
use colored::Colorize;
use std::path::Path;

pub async fn run(
    root: &Path,
    dry_run: bool,
    domain_filter: Option<String>,
    verbose: bool,
) -> Result<()> {
    println!("{}", "🔄 Syncing documentation state...".cyan().bold());
    println!();

    let domains = if let Some(ref name) = domain_filter {
        match load_domain(root, name)? {
            Some(d) => vec![d],
            None => {
                eprintln!("{} Domain '{}' not found", "Error:".red().bold(), name);
                return Ok(());
            }
        }
    } else {
        load_domains(root)?
    };

    for domain in &domains {
        let drift_count = domain.total_drift();
        let status = if drift_count > 0 {
            format!("{} commits behind", drift_count).yellow()
        } else {
            "up to date".green().to_string().normal()
        };

        println!(
            "  {} {} ({})",
            "→".cyan(),
            domain.name.bold(),
            status
        );

        if verbose && drift_count > 0 {
            for service in domain.drifted_services() {
                println!(
                    "      {} {} ({} commits)",
                    "·".dimmed(),
                    service.name,
                    service.drift_severity()
                );
                for commit in &service.drift_commits {
                    println!(
                        "        {} {} {}",
                        commit.short_hash.dimmed(),
                        commit.message.dimmed(),
                        format!("({})", commit.author).dimmed()
                    );
                }
            }
        }
    }

    println!();

    if dry_run {
        println!(
            "{}",
            "Dry run: No changes made. Run without --dry-run to sync."
                .yellow()
                .bold()
        );
    } else {
        if domain_filter.is_some() {
            for domain in &domains {
                sync_domain(root, domain)?;
            }
        } else {
            sync_all(root, &domains)?;
        }
        println!("{}", "✓ Sync complete.".green().bold());
    }

    Ok(())
}
