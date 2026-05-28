//! `sddesk constitution` — ensure the constitution file exists, then point the
//! user at it to edit.

use crate::templates;
use crate::workspace::Workspace;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;

pub fn run() -> Result<()> {
    let ws = Workspace::discover()?;
    let path = ws.constitution_path();

    if path.exists() {
        println!(
            "{} constitution already exists at {}",
            "note:".yellow().bold(),
            path.display()
        );
    } else {
        std::fs::write(&path, templates::CONSTITUTION)
            .with_context(|| format!("writing {}", path.display()))?;
        println!("{} created {}", "✓".green().bold(), path.display());
    }

    println!(
        "Edit it to encode your project's principles — it is the single source of truth the agent obeys."
    );
    Ok(())
}
