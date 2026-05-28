//! `sddesk run` — the Ralph loop.
//!
//! Each iteration feeds the (fixed) build prompt to a fresh agent invocation.
//! The agent reads the constitution, specs and plan from disk, advances one
//! task, commits, and only emits the completion signal once everything is done.
//! State lives in files and git, never in the agent's context window.

use crate::agent;
use crate::config::Config;
use crate::workspace::Workspace;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub fn run(max_iterations: Option<u32>, once: bool) -> Result<()> {
    let ws = Workspace::discover()?;
    let cfg = Config::load(&ws.config_path())?;

    let prompt = std::fs::read_to_string(ws.build_prompt_path())
        .context("reading .sddesk/prompts/build.md (run `sddesk init`?)")?
        .replace("{{COMPLETION_SIGNAL}}", &cfg.completion_signal);

    // Resolve the iteration cap: --once wins, then --max-iterations, then config.
    let cap = if once {
        1
    } else {
        max_iterations.unwrap_or(cfg.max_iterations)
    };

    // Cooperative Ctrl-C: finish the current iteration, then stop.
    let interrupted = Arc::new(AtomicBool::new(false));
    {
        let flag = interrupted.clone();
        // A second Ctrl-C falls through to the default handler (hard exit).
        let _ = ctrlc::set_handler(move || {
            if flag.swap(true, Ordering::SeqCst) {
                std::process::exit(130);
            }
            eprintln!(
                "\n{} interrupt received — stopping after the current iteration (Ctrl-C again to force quit)",
                "note:".yellow().bold()
            );
        });
    }

    let session = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let session_dir = ws.logs_dir().join(&session);
    std::fs::create_dir_all(&session_dir)
        .with_context(|| format!("creating {}", session_dir.display()))?;

    println!(
        "{} Ralph loop starting — up to {} iteration(s), logging to {}\n",
        "→".cyan().bold(),
        cap,
        rel(&session_dir)
    );

    for iteration in 1..=cap {
        if interrupted.load(Ordering::SeqCst) {
            println!("{} stopped by interrupt.", "■".yellow().bold());
            return Ok(());
        }

        println!(
            "{} iteration {}/{}",
            "▶".blue().bold(),
            iteration.bold(),
            cap
        );

        let result = agent::run(&cfg.agent, &prompt, &ws.root)?;

        // Persist this iteration's output as the durable record.
        let log_path = session_dir.join(format!("iteration-{iteration:02}.log"));
        std::fs::write(&log_path, &result.stdout)
            .with_context(|| format!("writing {}", log_path.display()))?;

        if !result.success {
            eprintln!(
                "{} agent exited non-zero on iteration {iteration}; see {}",
                "warning:".yellow().bold(),
                rel(&log_path)
            );
        }

        if agent::contains_completion_signal(&result.stdout, &cfg.completion_signal) {
            println!(
                "\n{} completion signal detected on iteration {iteration}. All work reported done.",
                "✓".green().bold()
            );
            return Ok(());
        }

        if iteration < cap && !interrupted.load(Ordering::SeqCst) && cfg.iteration_delay_secs > 0 {
            std::thread::sleep(Duration::from_secs(cfg.iteration_delay_secs));
        }
    }

    println!(
        "\n{} reached the iteration cap ({cap}) without a completion signal. \
Inspect the logs, refine specs/plan, and run again.",
        "■".yellow().bold()
    );
    Ok(())
}

/// Render a path relative to cwd when possible.
fn rel(path: &Path) -> String {
    std::env::current_dir()
        .ok()
        .and_then(|cwd| path.strip_prefix(&cwd).ok().map(|p| p.display().to_string()))
        .unwrap_or_else(|| path.display().to_string())
}
