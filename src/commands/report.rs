//! Generate drift report command

use crate::domain::load_domains;
use anyhow::Result;
use chrono::Utc;
use colored::Colorize;
use std::io::Write;
use std::path::Path;

pub async fn run(root: &Path, output: Option<String>, include_all: bool) -> Result<()> {
    println!(
        "{}",
        "📊 Generating drift report...".cyan().bold()
    );

    let domains = load_domains(root)?;
    let now = Utc::now().format("%Y-%m-%d %H:%M UTC");

    let mut report = String::new();
    report.push_str(&format!("# 33GOD Documentation Drift Report\n\n"));
    report.push_str(&format!("Generated: {}\n\n", now));

    // Summary
    let total_drift: usize = domains.iter().map(|d| d.total_drift()).sum();
    let drifted_count = domains.iter().filter(|d| d.has_drift()).count();

    report.push_str("## Summary\n\n");
    report.push_str(&format!("- **Total Domains**: {}\n", domains.len()));
    report.push_str(&format!("- **Drifted Domains**: {}\n", drifted_count));
    report.push_str(&format!("- **Total Drift Commits**: {}\n\n", total_drift));

    // Domain details
    report.push_str("## Domain Status\n\n");

    for domain in &domains {
        let drift = domain.total_drift();

        if !include_all && drift == 0 {
            continue;
        }

        let status = if drift > 0 {
            format!("⚠️ {} commits behind", drift)
        } else {
            "✅ Synced".to_string()
        };

        report.push_str(&format!("### {}\n\n", domain.name));
        report.push_str(&format!("**Status**: {}\n\n", status));

        if drift > 0 {
            report.push_str("| Service | Drift | Latest Commit |\n");
            report.push_str("|---------|-------|---------------|\n");

            for service in &domain.services {
                let svc_drift = service.drift_severity();
                let latest = service
                    .latest_commit
                    .as_ref()
                    .map(|c| format!("{} - {}", c.short_hash, c.message))
                    .unwrap_or_else(|| "N/A".to_string());

                if svc_drift > 0 || include_all {
                    report.push_str(&format!(
                        "| {} | {} | {} |\n",
                        service.name, svc_drift, latest
                    ));
                }
            }
            report.push_str("\n");

            // List drift commits
            report.push_str("**Drift Commits**:\n\n");
            for service in domain.drifted_services() {
                if !service.drift_commits.is_empty() {
                    report.push_str(&format!("*{}*:\n", service.name));
                    for commit in &service.drift_commits {
                        report.push_str(&format!(
                            "- `{}` {} ({})\n",
                            commit.short_hash, commit.message, commit.author
                        ));
                    }
                    report.push_str("\n");
                }
            }
        }
    }

    // Output
    match output {
        Some(path) => {
            let mut file = std::fs::File::create(&path)?;
            file.write_all(report.as_bytes())?;
            println!("{} Report written to {}", "✓".green(), path);
        }
        None => {
            // Write to docs/sync/drift-report.md
            let default_path = root.join("docs/sync/drift-report.md");
            std::fs::write(&default_path, &report)?;
            println!(
                "{} Report written to {}",
                "✓".green(),
                default_path.display()
            );
        }
    }

    Ok(())
}
