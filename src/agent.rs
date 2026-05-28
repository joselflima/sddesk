//! The one place that knows how to invoke an AI coding agent.
//!
//! The prompt is written to the agent's stdin; stdout is streamed to the
//! console and simultaneously captured so the caller can scan it for the
//! completion signal. Keeping invocation isolated here means supporting another
//! agent later is purely a config change (`AgentConfig`), with no edits to the
//! command handlers.

use crate::config::AgentConfig;
use anyhow::{Context, Result};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// Outcome of one agent invocation.
pub struct AgentRun {
    /// Everything the agent wrote to stdout.
    pub stdout: String,
    /// Whether the process exited successfully.
    pub success: bool,
}

/// Run the agent once with `prompt` on stdin, executing in `cwd`.
///
/// stdout is echoed line-by-line to our own stdout (so the user sees live
/// progress) and also collected into the returned string.
pub fn run(agent: &AgentConfig, prompt: &str, cwd: &Path) -> Result<AgentRun> {
    let mut child = Command::new(&agent.command)
        .args(&agent.args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .with_context(|| format!("spawning agent `{}`", agent.command))?;

    // Write the prompt to stdin, then drop it to signal EOF.
    {
        let mut stdin = child
            .stdin
            .take()
            .context("agent stdin was not captured")?;
        stdin
            .write_all(prompt.as_bytes())
            .context("writing prompt to agent stdin")?;
    }

    let mut captured = String::new();
    if let Some(out) = child.stdout.take() {
        let reader = BufReader::new(out);
        let mut stdout = std::io::stdout();
        for line in reader.lines() {
            let line = line.context("reading agent stdout")?;
            let _ = writeln!(stdout, "{line}");
            captured.push_str(&line);
            captured.push('\n');
        }
    }

    let status = child.wait().context("waiting for agent process")?;
    Ok(AgentRun {
        stdout: captured,
        success: status.success(),
    })
}

/// Does `output` contain the completion signal? Matched as a substring so the
/// agent can surround it with other text on the line.
pub fn contains_completion_signal(output: &str, signal: &str) -> bool {
    output.contains(signal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_signal_substring() {
        let sig = "<promise>DONE</promise>";
        assert!(contains_completion_signal("all done <promise>DONE</promise>", sig));
        assert!(contains_completion_signal("<promise>DONE</promise>\n", sig));
        assert!(!contains_completion_signal("still working...", sig));
        assert!(!contains_completion_signal("<promise>NOPE</promise>", sig));
    }

    #[test]
    fn runs_external_command_and_captures_stdout() {
        // Use a stub agent (`printf`) so the test costs nothing and is hermetic.
        let agent = AgentConfig {
            command: "printf".to_string(),
            args: vec!["done <promise>DONE</promise>\\n".to_string()],
        };
        let run = run(&agent, "ignored prompt", &std::env::temp_dir()).unwrap();
        assert!(run.success);
        assert!(contains_completion_signal(&run.stdout, "<promise>DONE</promise>"));
    }
}
