//! `sddesk specify <name>` — create a new numbered feature spec.

use crate::templates;
use crate::workspace::{slugify, Workspace};
use anyhow::{anyhow, Context, Result};
use owo_colors::OwoColorize;

pub fn run(name: &str) -> Result<()> {
    let ws = Workspace::discover()?;
    std::fs::create_dir_all(ws.specs_dir()).context("creating specs/")?;

    let slug = slugify(name);
    if slug.is_empty() {
        return Err(anyhow!(
            "could not derive a slug from \"{name}\"; please use a name with letters or digits"
        ));
    }

    let number = ws.next_spec_number()?;
    let id = format!("{number:03}-{slug}");
    let filename = format!("{id}.md");
    let path = ws.specs_dir().join(&filename);

    if path.exists() {
        return Err(anyhow!("spec already exists: {}", path.display()));
    }

    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let body = templates::render_spec(&id, name, &date);
    std::fs::write(&path, body).with_context(|| format!("writing {}", path.display()))?;

    println!("{} created spec {}", "✓".green().bold(), id.cyan());
    println!("  {}", path.display());
    println!("\nFill in requirements and acceptance criteria, then run `sddesk plan`.");
    Ok(())
}
