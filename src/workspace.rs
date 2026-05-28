//! Locating and resolving paths within an sddesk workspace.
//!
//! A workspace is any directory tree containing a `.sddesk/` directory. Commands
//! resolve the workspace root by walking up from the current directory, so they
//! work from any subdirectory (like `git`).

use anyhow::{anyhow, Context, Result};
use std::path::{Path, PathBuf};

/// The marker directory that identifies a workspace root.
pub const DOT_DIR: &str = ".sddesk";

/// Paths within a workspace, all derived from the root.
pub struct Workspace {
    pub root: PathBuf,
}

impl Workspace {
    /// Build a workspace rooted at `root` without checking that it exists.
    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    /// Walk up from `start` looking for a `.sddesk/` directory.
    pub fn find_from(start: &Path) -> Result<Self> {
        let mut dir = Some(start);
        while let Some(d) = dir {
            if d.join(DOT_DIR).is_dir() {
                return Ok(Self::at(d.to_path_buf()));
            }
            dir = d.parent();
        }
        Err(anyhow!(
            "not inside an sddesk workspace (no {DOT_DIR}/ found). Run `sddesk init` first."
        ))
    }

    /// Locate the workspace from the current working directory.
    pub fn discover() -> Result<Self> {
        let cwd = std::env::current_dir().context("getting current directory")?;
        Self::find_from(&cwd)
    }

    pub fn dot_dir(&self) -> PathBuf {
        self.root.join(DOT_DIR)
    }
    pub fn config_path(&self) -> PathBuf {
        self.dot_dir().join("config.toml")
    }
    pub fn prompts_dir(&self) -> PathBuf {
        self.dot_dir().join("prompts")
    }
    pub fn plan_prompt_path(&self) -> PathBuf {
        self.prompts_dir().join("plan.md")
    }
    pub fn build_prompt_path(&self) -> PathBuf {
        self.prompts_dir().join("build.md")
    }
    pub fn constitution_path(&self) -> PathBuf {
        self.root.join("constitution.md")
    }
    pub fn specs_dir(&self) -> PathBuf {
        self.root.join("specs")
    }
    pub fn plan_path(&self) -> PathBuf {
        self.root.join("IMPLEMENTATION_PLAN.md")
    }
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    /// List spec files (`specs/NNN-*.md`) sorted by filename.
    pub fn specs(&self) -> Result<Vec<PathBuf>> {
        let dir = self.specs_dir();
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut out: Vec<PathBuf> = std::fs::read_dir(&dir)
            .with_context(|| format!("reading {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map(|e| e == "md").unwrap_or(false))
            .collect();
        out.sort();
        Ok(out)
    }

    /// Compute the next zero-padded spec number, e.g. `002`.
    pub fn next_spec_number(&self) -> Result<u32> {
        let mut max = 0u32;
        for path in self.specs()? {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                if let Some(num) = stem
                    .split('-')
                    .next()
                    .and_then(|p| p.parse::<u32>().ok())
                {
                    max = max.max(num);
                }
            }
        }
        Ok(max + 1)
    }
}

/// Turn an arbitrary title into a filesystem-friendly slug.
///
/// Lowercases, keeps alphanumerics, collapses every other run of characters
/// into a single hyphen, and trims leading/trailing hyphens.
/// e.g. `"My Feature!"` -> `"my-feature"`.
pub fn slugify(input: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = true; // suppress leading dash
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_handles_punctuation_and_spaces() {
        assert_eq!(slugify("My Feature!"), "my-feature");
        assert_eq!(slugify("  User   Login  "), "user-login");
        assert_eq!(slugify("Add OAuth2 support"), "add-oauth2-support");
        assert_eq!(slugify("___"), "");
    }

    #[test]
    fn find_from_walks_up_to_marker() {
        let tmp = std::env::temp_dir().join(format!("sddesk-ws-{}", std::process::id()));
        let nested = tmp.join("a").join("b");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir_all(tmp.join(DOT_DIR)).unwrap();

        let ws = Workspace::find_from(&nested).unwrap();
        assert_eq!(ws.root, tmp);

        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn next_spec_number_increments_max() {
        let tmp = std::env::temp_dir().join(format!("sddesk-spec-{}", std::process::id()));
        let ws = Workspace::at(tmp.clone());
        std::fs::create_dir_all(ws.specs_dir()).unwrap();
        std::fs::write(ws.specs_dir().join("001-a.md"), "x").unwrap();
        std::fs::write(ws.specs_dir().join("004-b.md"), "x").unwrap();
        assert_eq!(ws.next_spec_number().unwrap(), 5);
        std::fs::remove_dir_all(&tmp).ok();
    }
}
