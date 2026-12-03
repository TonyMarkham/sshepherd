AUDIT_LENS:
- verification-operations-security-and-order

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint af3213bf7be3f3bdc38ba3cd46ebf00f5f54dc4a)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\003\diff.patch (read in full, all 7964 lines)

DIRECTIVE_LEDGER:
- Plan "Final verification": `just confidence` -> run as its parts, with `cargo fmt --all --check` in place of `cargo fmt` (the contract forbids the rewriting form). All parts exit 0. See VALIDATION_RUN.
- Plan "Final verification": `just check-cross` -> the three `cargo check --workspace --all-targets --target ...` commands each exit 0.
- Plan "Final verification": `mdbook build docs/mdbook` -> exit 0 (built to the scratchpad with `-d`, so nothing was written to the tree).
- Plan "Final verification": `git diff --check` -> exit 0, no output. The trailing-whitespace scan of new files prints nothing.
- Plan "Final verification": no new `unwrap`/`expect`/`panic!`/primitive `as` -> both rg commands print nothing.
- Plan D5 (note after both of `start`'s lines) -> verified live and read-only on the running agent: `SSH_AUTH_SOCK='\\.\pipe\sshepherd-review-nothing' sshepherd start` prints the already-running line, then the note, and exits 0. Without the variable, no note.
- Plan D6 (pipe wait, 100 ms / 5 s, ServiceStalled) -> `crates/platform/src/backend/windows_backend.rs:123-128`, `:253`. `wait_for_pipe` is unit tested. Its use inside `start` from a stopped agent is not (see NOT_VERIFIED).
- Plan D7 (env) -> verified live from PowerShell, read-only. With a foreign `SSH_AUTH_SOCK`, stdout is the PowerShell, fish and bash lines exactly as D7's table gives them. With it unset, stdout is empty, the nothing-to-set line is on stderr, and the exit code is 0. `--shell ksh` gives the unknown-shell error and exits 1. In Git Bash both lines go to stderr and stdout is empty.
- Plan D8/D9 (relaunch with `--account`, list once) -> `setup_step`, `relaunch_arguments` and `elevated_arguments` are unit tested. `main.rs:64` skips the early relaunch for `setup` (`relaunches_itself` is tested). The live UAC path is not verified (see NOT_VERIFIED).
- Plan D10 as corrected by aug (ACE `(A;;CCLCRPWP;;;<SID>)`) -> `windows_setup.rs` `STOP_ACE_RIGHTS = "CCLCRPWP"`. Checked against the access each command asks for: `status` asks for `QUERY_STATUS|QUERY_CONFIG` (`windows_backend.rs:98`), `start` for `START|QUERY_STATUS` (`:111`), and `stop` for `STOP|QUERY_STATUS` (`:139`). The ACE covers all three.
- Plan D11 (listing needs no admin) -> verified live: from a console that is not elevated, `sshepherd setup --dry-run` lists the three changes, prints `nothing changed, because of --dry-run`, and exits 0.
- Plan D12 (off-Windows commands) -> they compile for linux x86_64, linux aarch64 and macOS aarch64. The `NotBuiltHere` arms are never executed (see NOT_VERIFIED).
- Plan 4.2 (`15-setup` setup doc "sets the start type to Manual") -> S59 disables the agent instead. The aug does not cover this. The tree's choice is the only one consistent with test 01's expected `will change: enable the SSH agent`, since Manual would make that change already in place. Counted minor.
- Plan 5.2/5.3 (test counts in PLAN_win.md/PLAN.md "become the counts `cargo test --workspace` reports") -> the stated per-crate figures do not match the per-binary result lines `cargo test` printed here. Under the contract, counts are not evidence and a count disagreement is not a finding. Counted minor.
- AGENTS.md "When reporting work, say exactly what was checked and how, and what was not checked" -> PLAN_win.md's progress table and Verified/Progress sections name unit tests and say "not run live" or "before the pipe wait and the note were added" where that applies. Consistent with what I found.
- mdbook-manual-tests SKILL "every result written by Claude marked unverified" -> every new expected block in the diff carries `__unverified__`. The captured `--help` blocks keep no class and gain a WARNING instead of being altered.

COVERAGE:
- Every file in the diff: Cargo.toml/lock, PLAN.md, PLAN_win.md, aug-PLAN_win_finish.md, README_win.md, every cli/core/platform source and test file, and every mdbook page, setup doc, teardown doc and summary.
- Behaviours traced to tests: start note (`ssh_note`), pipe wait (`wait_for_pipe`), `ssh_finds_agent` (via `is_native_pipe` and pre-existing `ssh_endpoint` tests), setup step choice, setup change-making order and stop-on-failure, setup words, relaunch arguments, DACL check and edit, SID canonicalisation and aliases, ManagedBlock find/matches/apply, config_action, atomic config write, env_output, env shell parse/default/quoting, error messages, `relaunches_itself`.
- Security boundaries: the service DACL edit (who may stop/start/query the machine-wide agent); the hidden `--account` passed across the UAC boundary and its SDDL-injection guard (`canonical_account`); the `--attach-console`-as-relaunched signal; the replacement of the `~/.ssh/config` file; the `ssh -G` subprocess now run by `start` and `config`.
- Error disclosure: new error variants show user-supplied text (`AccountInvalid`, `UnknownShell`), the user's own paths, and the code location (the existing project convention). Nothing reaches a party other than the local user.
- Operator-facing: no new environment variables or config keys. New machine-level change (service DACL) with no automatic rollback. New user-file rewrite (`~/.ssh/config`). `start` can now block up to 5 s longer.
- Dependency order: the whole change is one uncommitted set. The trait methods, every backend impl, FakeBackend, the `relaunch_elevated` signature and both callers, and the cfg-gated arms all compile together on all four targets. The new `tempfile` dev-dependency is already a workspace dependency.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read (rules for every feature, `start`/`setup`/`config`/`env`/`sudo-env` definitions; the rest of the changed sections through the diff)
- PLAN_win.md: read through the diff (every changed section); the unchanged sections were not read line by line
- PLAN_win_finish.md (plan): read in full
- aug-PLAN_win_finish.md: read in full (it is in the diff)
- .claude/skills/rust-standards/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read in part (the rules on unverified and captured results, Next cards and summaries)

EVIDENCE:
- Config rewrite replaces the file's ACL. `crates/cli/src/commands/config_command.rs:137-164` (`write`) creates `config.sshepherd-new` with `File::create` (`:161`), then `fs::rename`s it over the target (`:148`). I reproduced the effect in the scratchpad with a standalone program that does exactly `File::create` + `write_all` + `sync_all` + `std::fs::rename` (C:\Users\tony\AppData\Local\Temp\claude\e319598d226597c8\1c0badd2-2576-4045-b5c9-34411387fb7b\scratchpad\renametool\rn.rs, driven by acl.ps1 in the same folder). The folder had an inheritable `Everyone:(OI)(CI)(R)` ACE, and `config` had inheritance removed and only `tony:(F)`. Before: `config DESKTOP-NEW\tony:(F)`. After: `config Everyone:(I)(R) / NT AUTHORITY\SYSTEM:(I)(F) / BUILTIN\Administrators:(I)(F) / DESKTOP-NEW\tony:(I)(F)`. The file's own DACL is gone, and the folder's inherited one is in its place.
- Untested Windows setup readings. No test references `current_account`, `service_dacl`, `set_service_dacl`, `WindowsBackend::setup_changes` or `WindowsBackend::make_setup_change` (Grep of `crates/**/tests/**` for those names: only FakeBackend's own impls match). The in-place mapping is inline at `windows_backend.rs:211` (`start_type != ServiceStartType::Disabled`) and `:215` (`start_type == ServiceStartType::AutoStart`). The comparable pre-existing mapping `startup_type()` (`:280`) is a pure function with tests.
- Untested config/env orchestration. No test calls `config()` (`config_command.rs:64`) or `env()` (`env_command.rs:39`). Grep of the test files for `dry_run` finds only `SetupArguments`/`Command` literals and the `setup_step` DryRun test.
- Read-only live runs of `target/release/sshepherd.exe` (up to date per `cargo build --release`): `--help` lists setup/config/env/sudo-env (exit 0). `setup --dry-run` -> `already in place: enable…`, `already in place: start…at boot`, `will change: let you stop…`, `nothing changed, because of --dry-run` (exit 0). `config --dry-run` -> `nothing to add: ssh already finds the SSH agent` (exit 0). With a foreign `SSH_AUTH_SOCK` -> `C:\Users\tony\.ssh\config gets this block:`, the 3 indented lines, then `nothing written, because of --dry-run` (exit 0). `sudo-env --install` -> the not-needed line (exit 0). `env --shell ksh` -> `unknown shell ksh; give --shell bash, zsh, fish or powershell [crates\cli\src\commands\env_shell.rs:65:22]` (exit 1). `status` -> running (automatic), ssh uses the Windows service (exit 0).
- Not a finding: the setup ACE gives a single user stop/start rights on the machine-wide `ssh-agent` service, which serves every account on the machine. This is the plan-approved D10. The elevated copy trusts `--account` from the copy that is not elevated, which is the plan-approved D8, and `canonical_account` (`windows_setup.rs`, `ConvertStringSidToSidW` round trip) stops SDDL injection through it.

VALIDATION_RUN:
- `cargo fmt --all --check` -> exit 0, no output
- `cargo check --workspace` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0; every test binary reported `ok`, 0 failed
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo build --release` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0
- `mdbook build docs/mdbook -d <scratchpad>/book` -> exit 0
- `git diff --check` -> exit 0, no output (only CRLF conversion notices)
- `git ls-files --others --exclude-standard | grep -v '^.review/' | xargs -r rg -n '[ \t]+$'` -> no matches
- `git diff -U0 -- crates | rg '^\+[^+]' | rg '<forbidden pattern>'` -> exit 1, no matches; `git ls-files --others --exclude-standard -- crates | xargs -r rg -n '<forbidden pattern>'` -> no matches
- Read-only CLI runs listed under EVIDENCE: every exit code matched PLAN.md's definitions
- `git status --porcelain` before and after -> identical. `target/` and `docs/mdbook/book/` are gitignored. `docs/mdbook/book/` was rewritten at 00:18:01, after my scratchpad-only mdbook build at 00:15:54, so that was not me.
- Disagreements with claims: none on results. PLAN.md/PLAN_win.md's "passes `just confidence`" and "`just check-cross` passes" reproduce. The stated test counts differ from cargo's output, but under the contract that is not a finding.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- `sshepherd config` swaps the user's existing `~/.ssh/config` for a newly created file, so the original file's own DACL and owner are replaced by whatever a new file in `.ssh` inherits. `crates/cli/src/commands/config_command.rs` `write` (`:137-164`): `File::create(pending)` at `:161`, then `fs::rename(&pending, &target)` at `:148`. Reproduced with the same std calls (EVIDENCE): an owner-only explicit ACL became the folder's inherited set, including `Everyone:(I)(R)`. No test checks it, and no doc mentions it. PLAN_win.md and README_win.md promise only that the file's other lines are kept, and help says "the rest of the file stays as you wrote it". The aug requires the write-then-rename, so this asks only that the replacement keep the target's security descriptor (for example, apply the original's DACL and owner to the pending file before the rename, or use `ReplaceFileW`, which keeps the target's ACL). It does not ask to drop the atomic write.
  breaks: any user whose `~/.ssh/config` has its own ACL narrower than what the `.ssh` folder's inheritable ACEs grant. This is common after following the usual fix for Win32-OpenSSH's "Bad permissions" error on that file alone. The first `sshepherd config` that adds or updates the block silently widens who can read the file, and the old ACL cannot be recovered. If the inherited ACEs grant write to another principal, other accounts can edit a file that `ssh` executes directives from (`ProxyCommand`, `Match exec`), or Win32-OpenSSH's permission check refuses the file and every `ssh` fails. It happens on the `Add`/`Update` paths, not on `--dry-run`, `UpToDate` or `NothingToAdd`.
- `setup`'s Windows-side readings and actions have no test that would fail if they regressed. (1) `current_account` (`crates/platform/src/backend/windows_setup.rs:139`) is unsafe FFI: a token buffer, an alignment assumption, and `TOKEN_USER` read at `:187`. Nothing calls it under test, though it needs nothing more than a Windows test host. (2) The in-place mapping in `WindowsBackend::setup_changes` (`crates/platform/src/backend/windows_backend.rs:211`, `:215`) is inline, unlike the tested pure `startup_type` mapping beside it (`:280`). Inverting either comparison fails no test. (3) The `make_setup_change` dispatch (`:226-233`: EnableAgent->`enable`, StartAtBoot->`set_autostart(true)`, AllowStop->`allow_stop`) and the early return in `allow_stop` when already in place (`:238-247`) are untested. `dacl_allows_stop`, `with_stop_ace` and `canonical_account` are tested, but the code joining them to the service is not.
  breaks: users running `sshepherd setup`, whenever this code regresses. A wrong in-place reading prints `already in place:` for a change that isn't, so the agent is left disabled or not starting at boot while setup reports success and exits 0. Or setup asks for UAC for nothing. A regression in `current_account` hands the wrong SID, or garbage, to the ACE. No automated test would notice. The only check is manual tests 15/01-05, all `__unverified__` and never run.
- The `--dry-run` guarantee of `config` (and the "nothing written" paths) has no test. `config()` (`crates/cli/src/commands/config_command.rs:64-111`) reads the real home folder and prints directly, so no test drives it. Moving the `if dry_run` block (`:94-97`) below `create_dir_all`/`write` (`:101-102`), or writing on the `UpToDate`/`NothingToAdd` arms, fails no test. `env()` (`crates/cli/src/commands/env_command.rs:39-60`) is the same: PLAN.md requires "Nothing is printed to standard output on an error, so `eval` runs nothing", which depends on parsing the shell before `--start` and printing last, and no test enforces that order. The rule that makes `--dry-run` binding is PLAN.md "Rules for every feature": "Every feature that writes a system or config file (`setup`, `config` and `sudo-env --install`) shows the change first, and offers `--dry-run`." The rust-standards Tests section says "Put dependencies behind traits so tests can mock them".
  breaks: a user who runs `sshepherd config --dry-run` to preview. If the ordering regresses, their `~/.ssh/config` is rewritten (with the ACL effect above) despite `--dry-run`, and nothing automated catches it before release. For `env`, a regression would leak `start` output or partial code into `eval "$(sshepherd env --start)"` / `| Invoke-Expression`.

MINOR_OPTIONAL_IGNORED:
- 12 minor:
  - the stated test counts do not match cargo's output
  - S59 disables the agent where plan 4.2 says Manual; the tree's choice is the consistent one
  - no documented undo for setup's DACL change, and the prior DACL is not recorded anywhere
  - README_win.md does not say that `setup` lets the user stop the shared machine-wide agent for every account
  - `dacl_allows_stop` ignores deny ACEs that precede the user's allow ACEs
  - the `SetupStopped` message carries two code locations
  - `sudo-env --install --elevate` shows a UAC prompt only to say it isn't needed
  - `config --elevate` under over-the-shoulder UAC edits the admin account's profile
  - `start`/`config` now run `ssh -G`, which evaluates `Match exec` (already true of `status`)
  - `sudo_env` has no unit test (PLAN_win.md says so)
  - the UAC prompt does not show the `--account` target (D8-approved)
  - the rename breaks a hard-linked `~/.ssh/config`

NOT_VERIFIED:
- Tests on Linux and macOS: only `cargo check --all-targets` could be run for those targets. No Linux or macOS host is available, so the `#[cfg(not(windows))]` test (`given_command_not_built_here_when_shown_then_says_so`) and the `NotBuiltHere` dispatch arms in `Command::run` were compiled but never executed.
- `start` from a stopped agent (the `wait_for_pipe` integration at `windows_backend.rs:127` and the `ServiceStalled` path when the pipe never appears): this needs stopping the service, which needs admin and changes the machine.
- `setup --elevate` end to end (UAC relaunch, `--account` handoff, `SetServiceObjectSecurity`, `changed:` lines in the parent console) and `config` without `--dry-run` against the real `~/.ssh/config`: both change the machine or the user's files, so they are left to manual tests 15 and 16, which are all `__unverified__`.
- Whether Win32-OpenSSH refuses a `~/.ssh/config` whose inherited ACL grants write to another principal: confirming it means replacing the real `~/.ssh/config` (`-F` skips the check), which I did not do. The ACL replacement itself is confirmed.
- PLAN_win.md's unchanged sections were not re-read line by line. Only the changed hunks were.

ZERO_CHANGES_REQUIRED:
- no
