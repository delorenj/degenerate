//! Drift detection command

use crate::domain::{load_domain, load_domains};
use anyhow::Result;
use colored::Colorize;
use std::path::Path;

pub async fn run(root: &Path, domain_filter: Option<String>, show_commits: bool) -> Result<()> {
    println!("{}", "🔍 Checking for documentation drift...".cyan().bold());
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

    let mut total_drift = 0;
    let mut drifted_domains = 0;

    for domain in &domains {
        let drift = domain.total_drift();
        if drift > 0 {
            drifted_domains += 1;
            total_drift += drift;

            println!(
                "{} {} ({} commits behind)",
                "⚠".yellow(),
                domain.name.bold(),
                drift.to_string().yellow()
            );

            for service in domain.drifted_services() {
                println!(
                    "    {} {} ({} commits)",
                    "→".cyan(),
                    service.name,
                    service.drift_severity()
                );

                if show_commits {
                    for commit in &service.drift_commits {
                        println!(
                            "        {} {} - {}",
                            commit.short_hash.dimmed(),
                            commit.message,
                            commit.author.dimmed()
                        );
                    }
                }
            }
            println!();
        } else {
            println!("{} {} (up to date)", "✓".green(), domain.name.dimmed());
        }
    }

    println!();
    if total_drift > 0 {
        println!(
            "{} {} domain(s) with {} total commits of drift.",
            "Summary:".bold(),
            drifted_domains.to_string().yellow(),
            total_drift.to_string().yellow()
        );
        println!(
            "{}",
            "Run `degenerate sync` to update documentation state.".dimmed()
        );
    } else {
        println!(
            "{}",
            "✓ All domains are in sync. The heat death of the universe is momentarily delayed."
                .green()
                .bold()
        );
    }

    Ok(())
}
