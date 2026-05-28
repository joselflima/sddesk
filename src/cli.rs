//! Command-line interface definition (clap derive).

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "sddesk",
    version,
    about = "Ralph-inspired CLI for Spec-Driven Development with AI coding agents",
    long_about = "sddesk scaffolds a Spec-Driven Development workspace and runs an \
autonomous Ralph-style build loop: a fresh-context AI agent is fed a fixed prompt \
each iteration, picking up state from files and git rather than its context window."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Scaffold an sddesk workspace in the current directory.
    Init,

    /// Create the project constitution (single source of truth).
    Constitution,

    /// Create a new feature spec from the template.
    Specify {
        /// Human-readable feature name, e.g. "user login".
        name: String,
    },

    /// Run the AI agent once in plan mode to (re)generate IMPLEMENTATION_PLAN.md.
    Plan,

    /// Run the autonomous Ralph build loop.
    Run {
        /// Override the configured max iteration cap.
        #[arg(long)]
        max_iterations: Option<u32>,
        /// Run a single iteration and stop.
        #[arg(long)]
        once: bool,
    },

    /// Show workspace status: constitution, specs, plan progress, last run.
    Status,
}
