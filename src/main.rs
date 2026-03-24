use std::path::PathBuf;

fn main() {
    println!("worktrunk firing range");
}

/// Returns the default worktree base directory.
#[cfg(unix)]
fn default_worktree_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".worktrees")
}

#[cfg(windows)]
fn default_worktree_dir() -> PathBuf {
    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".to_string());
    PathBuf::from(home).join(".worktrees")
}

/// List all worktree directories under the base path.
fn list_worktrees(base: &PathBuf) -> Vec<PathBuf> {
    match std::fs::read_dir(base) {
        Ok(entries) => entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect(),
        Err(_) => Vec::new(),
    }
}
