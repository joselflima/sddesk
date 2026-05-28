//! Workspace configuration, persisted at `.sddesk/config.toml`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The default completion signal the agent emits when all work is done.
pub const DEFAULT_COMPLETION_SIGNAL: &str = "<promise>DONE</promise>";

/// How to invoke the AI coding agent. The command is run with the prompt
/// supplied on stdin, so the loop stays agent-agnostic: swapping `claude` for
/// another CLI is a config edit, not a code change.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentConfig {
    /// Executable to run, e.g. `claude`.
    pub command: String,
    /// Arguments passed to the executable. The prompt itself is piped on stdin.
    pub args: Vec<String>,
}

impl Default for AgentConfig {
    fn default() -> Self {
        // Claude Code headless: read the prompt from stdin (`-p` with no
        // inline prompt), auto-accept edits so the loop runs unattended.
        Self {
            command: "claude".to_string(),
            args: vec![
                "-p".to_string(),
                "--permission-mode".to_string(),
                "acceptEdits".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    /// The agent invocation.
    pub agent: AgentConfig,
    /// Exact line the agent prints when every task is complete.
    pub completion_signal: String,
    /// Safety cap on loop iterations.
    pub max_iterations: u32,
    /// Seconds to pause between iterations.
    pub iteration_delay_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            agent: AgentConfig::default(),
            completion_signal: DEFAULT_COMPLETION_SIGNAL.to_string(),
            max_iterations: 25,
            iteration_delay_secs: 2,
        }
    }
}

impl Config {
    /// Serialize to a pretty TOML string.
    pub fn to_toml(&self) -> Result<String> {
        toml::to_string_pretty(self).context("serializing config to TOML")
    }

    /// Load config from the given path.
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading config at {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("parsing config at {}", path.display()))
    }

    /// Write config to the given path.
    pub fn save(&self, path: &Path) -> Result<()> {
        std::fs::write(path, self.to_toml()?)
            .with_context(|| format!("writing config at {}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrips_through_toml() {
        let cfg = Config::default();
        let text = cfg.to_toml().unwrap();
        let parsed: Config = toml::from_str(&text).unwrap();
        assert_eq!(cfg, parsed);
    }

    #[test]
    fn defaults_are_sane() {
        let cfg = Config::default();
        assert_eq!(cfg.completion_signal, DEFAULT_COMPLETION_SIGNAL);
        assert_eq!(cfg.agent.command, "claude");
        assert!(cfg.max_iterations > 0);
    }

    #[test]
    fn partial_toml_fills_defaults() {
        // `#[serde(default)]` means a sparse config still parses.
        let parsed: Config = toml::from_str("max_iterations = 5").unwrap();
        assert_eq!(parsed.max_iterations, 5);
        assert_eq!(parsed.completion_signal, DEFAULT_COMPLETION_SIGNAL);
    }
}
