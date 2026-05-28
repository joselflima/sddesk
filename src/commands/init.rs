//! `sddesk init` — scaffold a workspace in the current directory.

use crate::config::Config;
use crate::templates;
use crate::workspace::Workspace;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;
use std::path::Path;

pub fn run() -> Result<()> {
    let cwd = std::env::current_dir().context("getting current directory")?;
    let ws = Workspace::at(cwd);

    if ws.dot_dir().is_dir() {
        println!(
            "{} workspace already initialized at {}",
            "note:".yellow().bold(),
            ws.dot_dir().display()
        );
    }

    // Directories.
    std::fs::create_dir_all(ws.prompts_dir()).context("creating .sddesk/prompts")?;
    std::fs::create_dir_all(ws.specs_dir()).context("creating specs/")?;
    std::fs::create_dir_all(ws.logs_dir()).context("creating logs/")?;

    // Files (never overwrite existing user content).
    let config_path = ws.config_path();
    if config_path.exists() {
        println!("  {} {} (kept existing)", "·".dimmed(), display_rel(&config_path));
    } else {
        Config::default().save(&config_path)?;
        println!("  {} {}", "+".green(), display_rel(&config_path));
    }
    write_if_absent(&ws.plan_prompt_path(), templates::PLAN_PROMPT)?;
    write_if_absent(&ws.build_prompt_path(), templates::BUILD_PROMPT)?;
    write_if_absent(&ws.constitution_path(), templates::CONSTITUTION)?;
    write_if_absent(
        &ws.plan_path(),
        "# Implementation Plan\n\n## In Priority Order\n\n_Run `sddesk plan` to generate tasks from your specs._\n",
    )?;

    println!("{} initialized sddesk workspace", "✓".green().bold());
    println!("\nNext steps:");
    println!("  1. Edit {} to set your principles", "constitution.md".cyan());
    println!("  2. {} \"your first feature\"", "sddesk specify".cyan());
    println!("  3. {} to generate the task plan", "sddesk plan".cyan());
    println!("  4. {} to start the build loop", "sddesk run".cyan());
    Ok(())
}

/// Write `contents` to `path` only if it does not already exist.
fn write_if_absent(path: &Path, contents: &str) -> Result<()> {
    if path.exists() {
        println!("  {} {} (kept existing)", "·".dimmed(), display_rel(path));
        return Ok(());
    }
    std::fs::write(path, contents)
        .with_context(|| format!("writing {}", path.display()))?;
    println!("  {} {}", "+".green(), display_rel(path));
    Ok(())
}

/// Display a path relative to the current dir when possible, for tidy output.
fn display_rel(path: &Path) -> String {
    std::env::current_dir()
        .ok()
        .and_then(|cwd| path.strip_prefix(&cwd).ok().map(|p| p.display().to_string()))
        .unwrap_or_else(|| path.display().to_string())
}
