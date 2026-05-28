mod agent;
mod cli;
mod commands;
mod config;
mod templates;
mod workspace;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use owo_colors::OwoColorize;

fn main() {
    if let Err(err) = run() {
        eprintln!("{} {err:#}", "error:".red().bold());
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init => commands::init::run(),
        Commands::Constitution => commands::constitution::run(),
        Commands::Specify { name } => commands::specify::run(&name),
        Commands::Plan => commands::plan::run(),
        Commands::Run {
            max_iterations,
            once,
        } => commands::run::run(max_iterations, once),
        Commands::Status => commands::status::run(),
    }
}
