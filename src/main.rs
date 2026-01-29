//! degenerate: Fight the entropy of documentation
//!
//! A CLI tool to sync, detect drift, and maintain documentation sanity
//! in the 33GOD ecosystem. Because everything tends toward disorder,
//! but we can at least document the decline.

use anyhow::Result;
use clap::{Parser, Subcommand};

mod commands;
mod config;
mod domain;
mod git;
mod sync;

#[derive(Parser)]
#[command(name = "degenerate")]
#[command(author = "Jarad DeLorenzo")]
#[command(version)]
#[command(about = "Fight the entropy of documentation", long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Path to 33GOD root directory
    #[arg(short, long, env = "DEGENERATE_ROOT", default_value = ".")]
    root: String,

    /// Output format (text, json)
    #[arg(short, long, default_value = "text")]
    format: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Sync documentation with current code state
    Sync {
        /// Only check for drift, don't update
        #[arg(short, long)]
        dry_run: bool,

        /// Specific domain to sync (default: all)
        #[arg(short, long)]
        domain: Option<String>,

        /// Include detailed git history in report
        #[arg(long)]
        verbose: bool,
    },

    /// Check for documentation drift without syncing
    Drift {
        /// Specific domain to check
        #[arg(short, long)]
        domain: Option<String>,

        /// Show commits since last sync
        #[arg(long)]
        show_commits: bool,
    },

    /// List all domains and their services
    Domains {
        /// Show detailed service info
        #[arg(short, long)]
        verbose: bool,
    },

    /// Show status of a specific service
    Service {
        /// Service name
        name: String,

        /// Show recent commits
        #[arg(long)]
        commits: bool,
    },

    /// Initialize sync state (first run)
    Init {
        /// Force re-initialization
        #[arg(short, long)]
        force: bool,
    },

    /// Generate drift report
    Report {
        /// Output file (default: stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// Include all services, not just drifted
        #[arg(long)]
        all: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Resolve root path
    let root = std::path::Path::new(&cli.root).canonicalize()?;

    match cli.command {
        Commands::Sync {
            dry_run,
            domain,
            verbose,
        } => {
            commands::sync::run(&root, dry_run, domain, verbose).await?;
        }
        Commands::Drift {
            domain,
            show_commits,
        } => {
            commands::drift::run(&root, domain, show_commits).await?;
        }
        Commands::Domains { verbose } => {
            commands::domains::run(&root, verbose).await?;
        }
        Commands::Service { name, commits } => {
            commands::service::run(&root, &name, commits).await?;
        }
        Commands::Init { force } => {
            commands::init::run(&root, force).await?;
        }
        Commands::Report { output, all } => {
            commands::report::run(&root, output, all).await?;
        }
    }

    Ok(())
}
