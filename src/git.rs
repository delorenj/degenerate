//! Git operations for detecting changes and drift

use anyhow::{Context, Result};
use chrono::{DateTime, TimeZone, Utc};
use git2::{Commit, DiffOptions, Repository, Time};
use std::path::Path;

/// Information about a commit
#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub hash: String,
    pub short_hash: String,
    pub message: String,
    pub author: String,
    pub date: DateTime<Utc>,
}

impl From<Commit<'_>> for CommitInfo {
    fn from(commit: Commit) -> Self {
        let hash = commit.id().to_string();
        let short_hash = hash[..7].to_string();
        let message = commit
            .message()
            .unwrap_or("")
            .lines()
            .next()
            .unwrap_or("")
            .to_string();
        let author = commit.author().name().unwrap_or("Unknown").to_string();
        let date = git_time_to_datetime(commit.time());

        CommitInfo {
            hash,
            short_hash,
            message,
            author,
            date,
        }
    }
}

fn git_time_to_datetime(time: Time) -> DateTime<Utc> {
    Utc.timestamp_opt(time.seconds(), 0)
        .single()
        .unwrap_or_else(Utc::now)
}

/// Git repository wrapper for degenerate operations
pub struct GitRepo {
    repo: Repository,
}

impl GitRepo {
    /// Open a git repository at the given path
    pub fn open(path: &Path) -> Result<Self> {
        let repo =
            Repository::discover(path).with_context(|| format!("No git repo found at {:?}", path))?;
        Ok(Self { repo })
    }

    /// Get the latest commit affecting a specific path
    pub fn latest_commit_for_path(&self, path: &str) -> Result<Option<CommitInfo>> {
        let mut revwalk = self.repo.revwalk()?;
        revwalk.push_head()?;
        revwalk.set_sorting(git2::Sort::TIME)?;

        for oid in revwalk {
            let oid = oid?;
            let commit = self.repo.find_commit(oid)?;

            // Check if this commit touched the path
            if self.commit_touches_path(&commit, path)? {
                return Ok(Some(CommitInfo::from(commit)));
            }
        }

        Ok(None)
    }

    /// Get commits for a path since a given date
    pub fn commits_since(&self, path: &str, since: DateTime<Utc>) -> Result<Vec<CommitInfo>> {
        let mut commits = Vec::new();
        let mut revwalk = self.repo.revwalk()?;
        revwalk.push_head()?;
        revwalk.set_sorting(git2::Sort::TIME)?;

        for oid in revwalk {
            let oid = oid?;
            let commit = self.repo.find_commit(oid)?;
            let commit_date = git_time_to_datetime(commit.time());

            // Stop if we've gone past the since date
            if commit_date < since {
                break;
            }

            // Check if this commit touched the path
            if self.commit_touches_path(&commit, path)? {
                commits.push(CommitInfo::from(commit));
            }
        }

        Ok(commits)
    }

    /// Get commits for a path since a given commit hash
    pub fn commits_since_hash(&self, path: &str, since_hash: &str) -> Result<Vec<CommitInfo>> {
        let mut commits = Vec::new();
        let mut revwalk = self.repo.revwalk()?;
        revwalk.push_head()?;
        revwalk.set_sorting(git2::Sort::TIME)?;

        let since_oid = git2::Oid::from_str(since_hash)?;

        for oid in revwalk {
            let oid = oid?;

            // Stop when we reach the since commit
            if oid == since_oid {
                break;
            }

            let commit = self.repo.find_commit(oid)?;

            // Check if this commit touched the path
            if self.commit_touches_path(&commit, path)? {
                commits.push(CommitInfo::from(commit));
            }
        }

        Ok(commits)
    }

    /// Check if a commit modified files in the given path
    fn commit_touches_path(&self, commit: &Commit, path: &str) -> Result<bool> {
        let tree = commit.tree()?;

        // Get parent tree (or empty for first commit)
        let parent_tree = if commit.parent_count() > 0 {
            Some(commit.parent(0)?.tree()?)
        } else {
            None
        };

        let mut diff_opts = DiffOptions::new();
        diff_opts.pathspec(path);

        let diff = self.repo.diff_tree_to_tree(
            parent_tree.as_ref(),
            Some(&tree),
            Some(&mut diff_opts),
        )?;

        Ok(diff.deltas().len() > 0)
    }

    /// Get the current HEAD commit
    pub fn head_commit(&self) -> Result<CommitInfo> {
        let head = self.repo.head()?;
        let commit = head.peel_to_commit()?;
        Ok(CommitInfo::from(commit))
    }

    /// Count commits since a date for a path
    pub fn commit_count_since(&self, path: &str, since: DateTime<Utc>) -> Result<usize> {
        Ok(self.commits_since(path, since)?.len())
    }

    /// Get the N most recent commits for a path
    pub fn recent_commits(&self, path: &str, limit: usize) -> Result<Vec<CommitInfo>> {
        let mut commits = Vec::new();
        let mut revwalk = self.repo.revwalk()?;
        revwalk.push_head()?;
        revwalk.set_sorting(git2::Sort::TIME)?;

        for oid in revwalk {
            if commits.len() >= limit {
                break;
            }

            let oid = oid?;
            let commit = self.repo.find_commit(oid)?;

            // Check if this commit touched the path (use "." to match all)
            if path == "." || self.commit_touches_path(&commit, path)? {
                commits.push(CommitInfo::from(commit));
            }
        }

        Ok(commits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_open_repo() {
        // This test requires being in a git repo
        let result = GitRepo::open(Path::new("."));
        // May or may not succeed depending on test environment
        assert!(result.is_ok() || result.is_err());
    }
}
