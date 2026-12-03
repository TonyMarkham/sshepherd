# mature-plan settings for PLAN_win_finish.md

This is the contents of `D:\git\mature-plan\settings\claude\config.toml` for running [PLAN_win_finish.md](PLAN_win_finish.md) through mature-plan, with `runtime.toml`'s `active = "claude"`.

`[worktree].copy_from` copies sshepherd's gitignored `.claude/` folder into the worktree. That folder holds the skills the plan names as reference docs. An absolute entry lands at the worktree's root under its own name, so the folder arrives as `.claude/`. `copy_from_after_delete` and `copy_to` then add mature-plan's own files to it.

```toml
# One file for every tool here. Paths are relative to this file unless a
# comment says otherwise.
#
# This file lives in settings/claude/, so the entries reaching this
# repository's own shared material — the `../../.claude` ones below — climb
# out of it. Everything else is absolute or read from the worktree.
#
# Each tool reads `[global]` and its own `[<binary>]` table. A field set in a
# table beats the same field in `[global]`, and a flag on the command line beats
# both. Tables for other tools are ignored, so each one only has to know its own
# share of this file.
#
# Moving the whole run to a new plan is `label_stub` and `target_plan` below.
# Moving it to a new worktree is `[worktree].destination`.

[global]

# Start of every workspace name, with each table's "label_suffix" after it.
label_stub = "PLAN_win_finish"

# Plan the run is working from.
# Passed through as written: the sessions read it from the worktree, not here.
target_plan = "PLAN_win_finish.md"

# Docs listed in place of "<reference-docs>" in a prompt. Optional.
# Left as written too, for the same reason. The .claude/ ones exist in the
# worktree because [worktree].copy_from copies sshepherd's .claude/ in.
reference_docs = [
    "AGENTS.md",
    "PLAN.md",
    "PLAN_win.md",
    ".claude/skills/rust-standards/SKILL.md",
    ".claude/skills/mdbook-manual-tests/SKILL.md",
    ".claude/skills/mdbook-manual-tests/reference/conventions.md",
]

# Where the diff and the reports are written. Optional.
# Relative to the worktree root, not to this file. Defaults to ".review".
# The diff excludes this directory, so a second pass does not review the first
# pass's reports.
reports = ".review"

# Skip every permission check in the sessions. Optional, defaults to false.
# Only defensible because the worktree is disposable. Override for one run with
# --no-dangerously-approve.
dangerously_approve = true


# ---------------------------------------------------------------------------- #

[worktree]

# Nothing in this table is inherited from [global]. This tool runs before there
# is a plan to name or a workspace to label.

# The git repo to make a worktree from.
source = "D:/git/sshepherd"

# Where the new worktree goes.
# Every other tool defaults its "directory" to this.
destination = "D:/temp/worktrees/2026-12-02-sshepherd-win-finish"

# Branch to create and check out. Optional.
# Leave it out and the worktree is made on a detached HEAD, with no branch.
# branch = "my-feature"

# What to branch off of. Optional. Defaults to the repo's current HEAD.
# start_point = "main"

# Directories copied into the worktree after it is made, each under its own
# name. Optional. Useful for untracked folders like ".soul".
#
# sshepherd's .claude/ is gitignored, so the worktree has none until this
# copies it in. It holds the skills the plan reads: rust-standards,
# mdbook-manual-tests, and the mdbook skills those name.
copy_from = [
    "D:/git/sshepherd/.claude",
]

# Paths to delete from the worktree, relative to its root. Optional.
# Runs last, so it can remove things "copy_from" brought in.
# Folders go with everything inside them. Missing paths are ignored.
#
# sshepherd's own local Claude Code settings are not the run's settings.
delete = [
    ".claude/settings.local.json",
]

# Same as "copy_from", but applied after the deletes above, so whatever it
# brings in survives them. Optional.
copy_from_after_delete = [
    "../../.claude/references/review-contract.md",
    "../../.claude/references/plan-operation-format.md",
    "../../.claude/agents/audit-repo-directives-and-architecture.md",
    "../../.claude/agents/audit-code-api-error-and-data-flow.md",
    "../../.claude/agents/audit-verification-operations-security-and-order.md",
    "../../.claude/skills/implement-plan/SKILL.md",
    "../../.claude/skills/review-repo-directives-and-architecture/SKILL.md",
    "../../.claude/skills/review-code-api-error-and-data-flow/SKILL.md",
    "../../.claude/skills/review-verification-operations-security-and-order/SKILL.md",
    "../../.claude/skills/aggregate-review/SKILL.md",
    "../../.claude/skills/address-findings/SKILL.md",
    "../../.claude/skills/write-plan/SKILL.md"
]

# Files copied to a path you name, rather than under their own name. Optional.
# Applied with "copy_from_after_delete", so they survive the deletes too.
#
# The settings below cannot live in this repo's own .claude/: it has no
# .mcp.json, so enabling those servers here would have Claude Code try to start
# binaries that do not exist. They have to be born in the worktree.
copy_to = [
    { from = "./worktree-settings.json", to = ".claude/settings.json" }
]

# Shell commands run inside the worktree, in order, once every step above has
# worked. Optional. The first one to fail stops the rest.
#
# sshepherd has no submodules, so there is nothing to run.
commands = [
]

# ---------------------------------------------------------------------------- #

[implement]

# File holding the opening prompt for the session.
prompt = "./prompts/implement-prompt.txt"

# No "label_suffix": this runs first, so it gets the bare stub.
# -> "PLAN_win_finish"

# Directory to start the session in. Optional.
# Defaults to [worktree].destination.
# directory = "/tmp/..."

# Program to start. Optional. Defaults to "claude".
# program = "claude"

# Arguments passed before the prompt. Optional.
# args = ["--permission-mode", "acceptEdits"]

# ---------------------------------------------------------------------------- #

[review]

# File holding the opening prompt for each reviewer.
prompt = "./prompts/review-prompt.txt"

# -> "PLAN_win_finish review"
label_suffix = "review"

# Worktree to review. Optional. Defaults to [worktree].destination.
# directory = "/tmp/..."

# Paths left out of the diff, relative to the worktree root. Optional.
# For scaffolding the worktree carries that was never part of the work.
# Covers deletions as well as additions, which a .gitignore in the worktree
# cannot: an ignore rule only governs files git does not already track.
exclude = [".claude"]

# Shell commands run in the worktree before any reviewer starts. Optional.
# The reviewers query these indexes, so they are rebuilt against the implemented
# tree first: the copies that came in with the worktree describe the source
# repository as it was when it was made.
#
# Runs before the diff is captured, so the snapshot and the tree the reviewers
# inspect are the same state, and before the pass directory is claimed, so a
# failure here leaves nothing behind. The first one to fail stops the rest.
commands = [
]

# Program to start. Optional. Defaults to "claude".
# program = "claude"

# Arguments passed before the prompt. Optional.
# args = ["--agent", "plan-reviewer"]

# ---------------------------------------------------------------------------- #

[aggregate]

# File holding the opening prompt.
prompt = "./prompts/aggregate-prompt.txt"

# -> "PLAN_win_finish aggregate"
label_suffix = "aggregate"

# Worktree whose reviews are being aggregated. Optional.
# Defaults to [worktree].destination.
# directory = "/tmp/..."

# Consecutive clean passes that mean the implementation has converged.
# Optional, defaults to 3 — one per audit lens, so every lens has seen the final
# tree and found nothing. Lowering it to 1 buys speed by accepting a single
# lens's clean report as the whole answer.
convergence_passes = 3

# Program to start. Optional. Defaults to "claude".
# program = "claude"

# Arguments passed before the prompt. Optional.
# args = ["--agent", "aggregate-review"]

# ---------------------------------------------------------------------------- #

[address]

# File holding the opening prompt.
prompt = "./prompts/address-prompt.txt"

# -> "PLAN_win_finish address"
label_suffix = "address"

# The inherited "reference_docs" are the same conventions the implementer was
# held to: a correction that breaks one is a finding next pass.

# Worktree whose findings are being answered. Optional.
# Defaults to [worktree].destination.
# directory = "/tmp/..."

# Program to start. Optional. Defaults to "claude".
# program = "claude"

# Arguments passed before the prompt. Optional.
# args = ["--agent", "address-findings"]

# ---------------------------------------------------------------------------- #

[write]

# File holding the opening prompt.
prompt = "./prompts/write-prompt.txt"

# -> "PLAN_win_finish write"
label_suffix = "write"

# The output is named after the plan:
# "PLAN_win_finish.md" becomes "PLAN_win_finish-mature.md".

# Worktree holding the settled implementation. Optional.
# Defaults to [worktree].destination.
# directory = "/tmp/..."

# Repository the plan is written into. Optional.
# Defaults to the repository the worktree belongs to, read from git.
# This is the one write outside the worktree in the whole arrangement, and it
# has to be: the worktree is deleted and the plan is the deliverable.
# source = "D:/git/sshepherd"

# Program to start. Optional. Defaults to "claude".
# program = "claude"

# Arguments passed before the prompt. Optional.
# args = ["--agent", "..."]
```
