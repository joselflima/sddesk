# sddesk

A Ralph-inspired CLI (in Rust) for **Spec-Driven Development** with AI coding agents.

`sddesk` combines two ideas:

- **[Ralph](https://ghuntley.com/ralph/)** (Geoffrey Huntley) — the loop
  `while :; do cat PROMPT.md | agent; done`. A coding agent runs with a **fresh
  context every iteration**; all progress lives in **files and git history**,
  not the model's context window.
- **[Spec-Driven Development](https://github.com/github/spec-kit)** — describe
  *what* to build and refine it through structured phases
  (`constitution → specify → plan → implement`) before the agent writes code.

## How it works

You write down your project's principles (the *constitution*) and feature
*specs*. `sddesk plan` asks the agent to turn those into a prioritized
`IMPLEMENTATION_PLAN.md`. Then `sddesk run` drives the Ralph loop: each iteration
feeds a fixed build prompt to a fresh agent that reads the
constitution/specs/plan from disk, completes **one** task, commits, and only
emits a completion signal (`<promise>DONE</promise>`) once everything is done.

## Install

```bash
cargo install --path .
# or run from the repo:
cargo build --release   # binary at target/release/sddesk
```

Requires the [`claude`](https://docs.claude.com/en/docs/claude-code) CLI on your
PATH (the default agent backend).

## Workspace layout

```
.sddesk/
  config.toml            # agent command, max_iterations, completion_signal, ...
  prompts/{plan,build}.md
constitution.md          # single source of truth
specs/NNN-<slug>.md      # one spec per feature
IMPLEMENTATION_PLAN.md   # persistent, prioritized task list
logs/<session>/iteration-NN.log
```

## Commands

| Command | Description |
| --- | --- |
| `sddesk init` | Scaffold a workspace in the current directory (idempotent). |
| `sddesk constitution` | Create the constitution file, then edit it. |
| `sddesk specify "<name>"` | Create a new numbered feature spec from the template. |
| `sddesk plan` | Run the agent once in plan mode to (re)generate `IMPLEMENTATION_PLAN.md`. |
| `sddesk run [--max-iterations N] [--once]` | Run the autonomous build loop. |
| `sddesk status` | Show constitution, specs, plan progress, and last run. |

## Typical flow

```bash
sddesk init
$EDITOR constitution.md          # encode your principles
sddesk specify "user login"
$EDITOR specs/001-user-login.md  # fill in requirements + acceptance criteria
sddesk plan                      # agent generates the task list
sddesk run                       # agent works the loop until DONE
sddesk status                    # check progress anytime
```

## Configuration (`.sddesk/config.toml`)

```toml
completion_signal = "<promise>DONE</promise>"
max_iterations = 25
iteration_delay_secs = 2

[agent]
command = "claude"
args = ["-p", "--permission-mode", "acceptEdits"]
```

The prompt is piped to the agent on **stdin**, so swapping in another agent CLI
(Codex, Gemini, …) is a config edit — no code change. The loop stops when the
agent prints the completion signal, when the iteration cap is reached, or on
Ctrl-C (which finishes the current iteration first).

## Development

```bash
cargo test       # unit + loop tests (uses a stub agent, no API cost)
cargo clippy
```

## License

MIT
