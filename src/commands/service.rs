//! Service info command

use crate::domain::load_service;
use anyhow::Result;
use colored::Colorize;
use std::path::Path;

pub async fn run(root: &Path, name: &str, show_commits: bool) -> Result<()> {
    let service = load_service(root, name)?;

    match service {
        Some(svc) => {
            println!("{}", format!("📦 Service: {}", svc.name).cyan().bold());
            println!();

            println!("  {} {}", "Domain:".bold(), svc.domain);
            println!("  {} {}", "Path:".bold(), svc.path);

            if let Some(ref commit) = svc.last_synced_commit {
                println!("  {} {}", "Last Synced:".bold(), commit);
            } else {
                println!("  {} {}", "Last Synced:".bold(), "never".yellow());
            }

            if let Some(ref commit) = svc.latest_commit {
                println!(
                    "  {} {} - {}",
                    "Latest Commit:".bold(),
                    commit.short_hash,
                    commit.message
                );
            }

            let drift = svc.drift_severity();
            if drift > 0 {
                println!(
                    "  {} {}",
                    "Drift:".bold(),
                    format!("{} commits behind", drift).yellow()
                );

                if show_commits {
                    println!();
                    println!("  {}", "Drift Commits:".bold());
                    for commit in &svc.drift_commits {
                        println!(
                            "    {} {} - {} ({})",
                            commit.short_hash.cyan(),
                            commit.message,
                            commit.author.dimmed(),
                            commit.date.format("%Y-%m-%d")
                        );
                    }
                }
            } else {
                println!("  {} {}", "Drift:".bold(), "none (in sync)".green());
            }
        }
        None => {
            eprintln!(
                "{} Service '{}' not found",
                "Error:".red().bold(),
                name
            );
            eprintln!(
                "{}",
                "Run `degenerate domains` to see available services.".dimmed()
            );
        }
    }

    Ok(())
}
