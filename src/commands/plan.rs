//! `sddesk plan` — invoke the agent once in plan mode to (re)generate
//! IMPLEMENTATION_PLAN.md. No application code is written in this phase.

use crate::agent;
use crate::config::Config;
use crate::workspace::Workspace;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;

pub fn run() -> Result<()> {
    let ws = Workspace::discover()?;
    let cfg = Config::load(&ws.config_path())?;

    let prompt = std::fs::read_to_string(ws.plan_prompt_path())
        .context("reading .sddesk/prompts/plan.md (run `sddesk init`?)")?;

    println!(
        "{} running agent in plan mode (gap analysis → IMPLEMENTATION_PLAN.md)...\n",
        "→".cyan().bold()
    );

    let result = agent::run(&cfg.agent, &prompt, &ws.root)?;
    if !result.success {
        return Err(anyhow::anyhow!("agent exited with a non-zero status"));
    }

    println!(
        "\n{} plan phase complete. Review {} before running the build loop.",
        "✓".green().bold(),
        "IMPLEMENTATION_PLAN.md".cyan()
    );
    Ok(())
}
