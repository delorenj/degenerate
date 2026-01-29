//! List domains command

use crate::domain::load_domains;
use anyhow::Result;
use colored::Colorize;
use std::path::Path;

pub async fn run(root: &Path, verbose: bool) -> Result<()> {
    println!("{}", "📚 33GOD Documentation Domains".cyan().bold());
    println!();

    let domains = load_domains(root)?;

    for domain in &domains {
        let drift = domain.total_drift();
        let status = if drift > 0 {
            format!("⚠ {} commits behind", drift).yellow()
        } else {
            "✓ synced".green().to_string().normal()
        };

        println!("  {} {}", domain.name.bold(), status);

        if verbose {
            for service in &domain.services {
                let svc_status = if !service.has_git_repo {
                    "(no git repo)".dimmed().to_string()
                } else if service.has_drift() {
                    format!("({} commits)", service.drift_severity()).yellow().to_string()
                } else {
                    "".to_string()
                };

                println!(
                    "      {} {} {}",
                    "·".dimmed(),
                    service.name,
                    svc_status
                );

                if let Some(ref commit) = service.latest_commit {
                    println!(
                        "        {} {}",
                        "latest:".dimmed(),
                        format!("{} - {}", commit.short_hash, commit.message).dimmed()
                    );
                }
            }
        } else {
            let services: Vec<&str> = domain.services.iter().map(|s| s.name.as_str()).collect();
            println!("      {}", services.join(", ").dimmed());
        }
        println!();
    }

    Ok(())
}
