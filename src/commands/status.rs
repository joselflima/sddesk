//! `sddesk status` — a quick read of where the workspace stands.

use crate::workspace::Workspace;
use anyhow::Result;
use owo_colors::OwoColorize;

pub fn run() -> Result<()> {
    let ws = Workspace::discover()?;

    println!("{} {}\n", "sddesk workspace:".bold(), ws.root.display());

    // Constitution.
    let constitution = if ws.constitution_path().exists() {
        "present".green().to_string()
    } else {
        "missing (run `sddesk constitution`)".red().to_string()
    };
    println!("  Constitution: {constitution}");

    // Specs.
    let specs = ws.specs()?;
    println!("  Specs: {}", specs.len().to_string().cyan());
    for spec in &specs {
        if let Some(name) = spec.file_name().and_then(|n| n.to_str()) {
            println!("    · {name}");
        }
    }

    // Plan progress.
    match std::fs::read_to_string(ws.plan_path()) {
        Ok(text) => {
            let (done, total) = count_checkboxes(&text);
            let label = if total == 0 {
                "no tasks yet (run `sddesk plan`)".dimmed().to_string()
            } else {
                format!("{done}/{total} tasks complete")
            };
            println!("  Plan: {label}");
        }
        Err(_) => println!("  Plan: {}", "missing".red()),
    }

    // Last run.
    match latest_session(&ws) {
        Some(name) => println!("  Last run: {}", name.cyan()),
        None => println!("  Last run: {}", "none yet".dimmed()),
    }

    Ok(())
}

/// Count completed and total markdown checkboxes (`- [ ]` / `- [x]`).
fn count_checkboxes(text: &str) -> (usize, usize) {
    let mut done = 0;
    let mut total = 0;
    for line in text.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("- [") {
            if let Some(marker) = rest.chars().next() {
                if rest.get(1..2) == Some("]") {
                    total += 1;
                    if marker == 'x' || marker == 'X' {
                        done += 1;
                    }
                }
            }
        }
    }
    (done, total)
}

/// Name of the most recent session directory under `logs/`, if any.
fn latest_session(ws: &Workspace) -> Option<String> {
    let mut names: Vec<String> = std::fs::read_dir(ws.logs_dir())
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names.pop()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_checkboxes() {
        let text = "\
# Plan
- [x] done one
- [X] done two
- [ ] not done
  - [ ] nested not done
- not a checkbox
* [x] wrong bullet
";
        assert_eq!(count_checkboxes(text), (2, 4));
    }

    #[test]
    fn empty_plan_has_no_tasks() {
        assert_eq!(count_checkboxes("# Plan\n\nnothing here"), (0, 0));
    }
}
