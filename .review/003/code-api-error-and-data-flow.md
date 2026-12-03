AUDIT_LENS:
- code-api-error-and-data-flow

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c, diff fingerprint af3213bf7be3f3bdc38ba3cd46ebf00f5f54dc4a)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\003\diff.patch (read in full, lines 1-7964)

DIRECTIVE_LEDGER:
- AGENTS.md "read the whole page or file before proposing a change" / "show the exact change and wait for a yes" -> the plan's Approval section waives the show-and-wait rule for listed edits. The diff can't show how the work was done, so not checkable from it.
- AGENTS.md "When reporting work, say exactly what was checked and how" -> applies to the implementer's report, which was not given to this lens. Not checkable.
- Plan D1 (IdentityAgent uses forward slashes) -> IDENTITY_AGENT_PATH = "//./pipe/openssh-ssh-agent" (windows_backend.rs), used by config_command::managed_block. Met.
- Plan D2/D4 (config writes only when ssh misses the agent; IdentityAgent, then SSH_AUTH_SOCK, then the fixed pipe) -> WindowsBackend::ssh_finds_agent uses ssh_endpoint + is_native_pipe; config_action covers all five results. Met.
- Plan D3 (block at top, replaced in place, file's own line endings, unterminated block fails and writes nothing) -> ManagedBlock::apply_to/find/locate. config_command::config maps an unterminated block to ConfigBlockUnterminated before any write. Met. The BOM handling goes beyond D3 and agrees with PLAN.md's new text.
- Augmentation line 444 (write to config.sshepherd-new, flush, rename; a link keeps pointing at the replaced file; any failure removes the new file) -> config_command::write, lines 137-156. Implemented. The link case has no test and could not be checked here (see MATERIAL_FINDINGS and NOT_VERIFIED).
- Plan D5 (the note follows both start result lines; a lookup failure gives no note) -> command.rs start (376-387) and ssh_note (410). Implemented. The already-running path has no test (see MATERIAL_FINDINGS).
- Plan D6 (pipe wait: 100 ms poll, 5 s limit, ServiceStalled{Start}) -> PIPE_POLL_INTERVAL, PIPE_WAIT_LIMIT, wait_for_pipe, and WindowsBackend::start. Met. Unit tests cover wait_for_pipe.
- Plan D7 (env decisions, Git Bash, quoting, unknown shell, order: parse, then --start, then print) -> env_command::env/env_output, env_shell::EnvShell. Met. I checked the quoting by hand for PowerShell, POSIX and fish.
- Plan D8 (the SID goes to the elevated copy and is checked with ConvertStringSidToSidW) -> relaunch_arguments, canonical_account, and allow_stop re-canonicalises the SID before building the ACE. Met.
- Plan D9 (list once; the elevated copy prints only changed lines; nothing to do means no elevation) -> setup_command::setup/setup_step. main.rs skips its own relaunch through Command::relaunches_itself. Met.
- Plan D10/D11 with augmentation (ACE CCLCRPWP; combined rights 0x25 or GENERIC_ALL; aliases resolved through full_sid; DACL-only query; LocalMemory frees every allocation) -> windows_setup.rs. Met.
- Plan D12 (commands present off Windows, NotBuiltHere) -> Command::run cfg arms. `cargo check --all-targets` passed for all three cross targets.
- Plan 3.2 (Command::run returns ExitCode; Invocation in its own file; relaunch_elevated(extra)) -> met.
- Rust standards "No unwrap()/expect()/panic! outside tests", "no as casts" -> the plan's own grep commands printed nothing (exit 1 and 123, i.e. no match).
- Rust standards "A // SAFETY: comment above every unsafe block and a # Safety section on every unsafe fn" -> windows_setup.rs and local_memory.rs: every unsafe block and both unsafe fns have them. Met.
- Rust standards "Never ignore an error silently" -> config_command.rs:152 `let _ = fs::remove_file(&pending)` and LocalMemory::drop both say why in a comment. ssh_note dropping errors is what D5 asks for.
- Plan "Final verification" -> just confidence (fmt replaced by fmt --check), check-cross, mdbook build and git diff --check all run. Results are under VALIDATION_RUN.

COVERAGE:
- Every code file in the diff, read in full from the diff: Cargo.toml, Cargo.lock, crates/platform/Cargo.toml; cli commands/{command,mod,config_action,config_command,env_arguments,env_command,env_output,env_shell,invocation,setup_arguments,setup_command,setup_step}.rs; cli elevation/{command_line,unsupported_elevation,windows_elevation}.rs; cli error/mod.rs, main.rs; cli tests/{command,command_line,error,mod,config_command,env_command,env_shell,fake_backend,setup_command}.rs; core agent/{agent_backend,mod,setup_change,setup_change_kind}.rs, error/mod.rs, lib.rs, ssh_config/{mod,managed_block}.rs, tests/{mod,managed_block}.rs; platform backend/{linux_backend,macos_backend,mod,windows_backend,windows_detection,windows_setup,local_memory}.rs, error/mod.rs, lib.rs, operation.rs, tests/{mod,windows_backend,windows_detection,windows_setup}.rs.
- Source outside the diff that I read to follow callers and data: windows_backend.rs (status/start/stop/enable/set_autostart, open_service, open_installed_service, query_start_type, change_start_type), windows_detection.rs (detect, ssh_endpoint, endpoint_for, same_endpoint, identity_agent, expand), cli error/mod.rs (From<PlatformError>, From<CoreError>, KeyFolderCreate), command.rs (status, stop, enable), core key_file_scan.rs (default_directory), core agent_status.rs Display.
- Public API changes and their callers: the AgentBackend trait gained ssh_finds_agent, setup_changes and make_setup_change, all required. All four implementors were found by text search: WindowsBackend, LinuxBackend, MacosBackend and the test FakeBackend. Each implements all three, and the compiler confirms it on Windows and on the three cross targets. Command::run's signature changed (adds &Invocation, returns ExitCode). Its only caller is main.rs::run, which was updated. relaunch_elevated gained `extra`, and both callers (main.rs, setup_command.rs) pass it. ManagedBlock, SetupChange, SetupChangeKind, IDENTITY_AGENT_PATH and is_native_pipe are new public exports. Platform Error::not_implemented lost its cfg(not(windows)) gate, and the Windows backend now uses it.
- Error paths traced to what the user sees: an unterminated block (core error -> ConfigBlockUnterminated, nothing written); read and write failures (ConfigRead/ConfigWrite, pending file removed); setup listing denied (AccessDenied{Setup} -> NeedsElevation "setup needs administrator rights..."); a setup change failing (SetupStopped after the changed lines, later changes not tried); an unknown shell (fails before --start and before any stdout); env --start failing (? before any print, so stdout stays empty); the pipe never appearing (ServiceStalled{Start} -> StartStalled); an invalid --account (AccountInvalid -> Backend message).
- Persistence: config reads, then decides, then shows the block, then honours --dry-run, then creates the .ssh folder, then writes to a pending file, syncs it and renames it over the target. No write happens before the dry-run check or the unterminated-block check. The setup DACL edit reads, checks, edits text, converts back and calls SetServiceObjectSecurity on the same handle opened READ_CONTROL|WRITE_DAC.
- Data flow: the SID goes from current_account in the copy that isn't elevated, to AllowStop.account, to the --account argument, to canonical_account in the elevated copy, to the ACE. SSH_AUTH_SOCK and MSYSTEM are read once per env run and passed into the pure env_output. I followed the BOM through find and apply_to.
- Documentation in the diff (PLAN.md, PLAN_win.md, README_win.md, aug file, mdBook pages and summaries): read in full for agreement with the code. README_win's quoted messages were checked against source constants with grep.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN_win_finish.md: read in full
- aug-PLAN_win_finish.md: read in full
- PLAN.md: read the rules for every feature and the definitions of start, --elevate, setup, config, env and sudo-env (lines 39-160, 271-340, 674-775). The rest was read only as it appears in the diff.
- PLAN_win.md: read as changed in the diff. Not read in full outside the diff.
- .claude/skills/rust-standards/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/reference/conventions.md: unread (outside this lens; the mdBook pages were checked only for agreement with the code)

EVIDENCE:
- crates/cli/src/commands/command.rs:376-387 `start`: prints the start_agent line, then the ssh_note result on stderr. Lines 391-408 `start_agent` return either the already-running line or the started line.
- crates/cli/src/commands/config_command.rs:137-156 `write`: canonicalize(path), falling back to path when NotFound; pending = target + ".sshepherd-new"; write_whole (create, write_all, sync_all), then rename. On failure the pending file is removed and ConfigWrite carries the original `path`.
- crates/core/src/ssh_config/managed_block.rs `locate`: splits on '\n' inclusively, strips \r\n or \n per line, and collects `before`, the block lines and `after` (which starts with the end marker's own ending). find and apply_to strip a leading BOM. apply_to joins the block with \r\n when the body has any \r\n.
- crates/platform/src/backend/windows_setup.rs `dacl_allows_stop`: no D: part or NO_ACCESS_CONTROL gives true. Otherwise it ORs rights_mask over top-level "A" ACEs whose SID matches the account case-insensitively or through full_sid, then tests GENERIC_ALL or STOP_RIGHTS (0x25). `with_stop_ace` inserts "(A;;CCLCRPWP;;;SID)" at the end of the DACL, before the next top-level part.
- crates/platform/src/backend/windows_backend.rs:199-230 `setup_changes` opens QUERY_CONFIG|READ_CONTROL. :238-247 `allow_stop` opens READ_CONTROL|WRITE_DAC, re-reads, returns early when already allowed, and writes with the canonical SID.
- crates/cli/src/commands/setup_command.rs:126-139 `make_changes`: skips changes in place, stops at the first failure with SetupStopped(words, reason).
- Text search (rg/grep, literal): no manual-test page expects the `note:` line after "the SSH agent is already running at". The only page with the note is 03-start-and-stop/05, which expects it after "started". No test in crates/cli/src/tests/config_command.rs or docs/mdbook/src/manual-testing/16-config or S61-S63 creates a link.
- README_win.md messages checked against source constants by grep: ENABLED_MESSAGE, ALREADY_ENABLED_MESSAGE, SSH_USES_PREFIX, NATIVE_NAME, OTHER_AGENT_WARNING_PREFIX, the locking error, PRIVATE_KEY_LABEL, PUBLIC_KEY_LABEL, INSTALL_HINT and the AgentStatus Display format. All match.

VALIDATION_RUN:
- `git status --porcelain` before the review, saved to the scratchpad -> captured
- `cargo fmt --all --check` -> exit 0 (run instead of the `cargo fmt` step in `just confidence`, which rewrites source)
- `cargo check` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0, every test binary "ok", no failures
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo build` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0
- `mdbook build docs/mdbook` -> exit 0 (writes docs/mdbook/book/, which is gitignored)
- `git diff --check` -> exit 0
- `git ls-files --others --exclude-standard | xargs -r grep -nE '[ \t]+$'` (excluding .review/) -> no output
- The plan's two no-unwrap/expect/panic/as-cast commands, run with grep -E instead of rg -> no match in either
- `cargo run` of a scratchpad-only probe (outside the tree) copying config_command::write's canonicalize-then-rename steps on a symlink -> could not run: creating a symlink failed with "A required privilege is not held by the client. (os error 1314)"
- `git status --porcelain` after, diffed against before -> identical (diff exit 0). The tree is unchanged by this review.
- No implementation report was given to this lens, so I had no claimed results to compare against. Every gate I ran passed.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- D5's note after the already-running line has no test. crates/cli/src/commands/command.rs:376-387 `start` calls `ssh_note(backend)` after both result lines, as D5 requires ("The note follows `the SSH agent is already running at {endpoint}` as well as `started the SSH agent at {endpoint}`"). Unit tests in crates/cli/src/tests/command.rs cover only `ssh_note` itself, not `start`: FakeBackend::status always fails, so `start` can't be driven. The only manual test with the note, 03-start-and-stop/05, covers the started path only. 03-start-and-stop/01 (already running) expects no note.
  breaks: nothing today. If `start` stopped printing the note on the already-running path, no unit or manual test would fail. A user whose SSH_AUTH_SOCK or IdentityAgent points elsewhere, and whose agent is already running (the common case once `setup` sets it to start at boot), would then never be told to run `sshepherd config`.
  rule: review contract, "it leaves a changed behaviour with no test that would fail if that behaviour regressed".
- Keeping a linked ~/.ssh/config a link has no test. crates/cli/src/commands/config_command.rs:137-156 `write` resolves the path with `fs::canonicalize` and renames the new contents over the resolved target, so a symlinked `~/.ssh/config` stays a link. The augmentation (line 444) requires exactly this: "When `~/.ssh/config` is a link, the file it points to is replaced, and the link stays". crates/cli/src/tests/config_command.rs tests an existing file, a missing file and a read-only file, but no link. No manual page in 16-config or S61-S63 uses one either. I also couldn't confirm the behaviour by hand, because this machine refuses to create symlinks without the privilege (os error 1314).
  breaks: nothing known today. If the canonicalize step regressed (for example, renaming over `path` directly), `sshepherd config` would replace a user's symlinked `~/.ssh/config`, as kept by a dotfiles repository, with a plain file, and no test would fail. Their config would silently stop following the repository, and later dotfile changes would no longer reach `ssh`.
  rule: review contract, "it leaves a changed behaviour with no test that would fail if that behaviour regressed".

MINOR_OPTIONAL_IGNORED:
- 9 minor, by category:
  - Error text: SetupStopped's reason embeds the inner error's own code locations, so the line ends with two or more `[...]`. This matches the existing Error::Backend pattern.
  - Error text: AccountInvalid's message starts with the account text, an upper-case `S`. The plan gives that wording.
  - Edge path: a session outside the Interactive and Service groups can't read the DACL, so `setup --elevate` there tells the user to rerun with --elevate.
  - Edge path: a hand-typed hidden `--attach-console` makes `setup` skip the list and the elevation check. It then fails cleanly.
  - Edge path: `--elevate` on `config` or `env` runs as the elevating account's profile. This is the existing `--elevate` behaviour.
  - Persistence detail: replacing the file by rename drops the old file's own ACL, attributes and hard links, and the new file inherits from `.ssh`. The augmentation prescribes this approach.
  - Persistence detail: a dangling `~/.ssh/config` link is replaced by a plain file.
  - DACL parsing: deny and inherit-only ACEs are ignored, and a quoted ')' in a conditional ACE could unbalance the depth count. Neither appears in a service's DACL as Windows writes it by default.
  - Error handling: `let _ = fs::remove_file(&pending)` drops its error on purpose, and a comment says why.

NOT_VERIFIED:
- Keeping a linked `~/.ssh/config` a link (config_command::write): couldn't be checked, because creating a symlink on this machine needs a privilege this session lacks (os error 1314).
- Live Windows behaviour that changes the machine: UAC relaunch with `--account`, QueryServiceObjectSecurity/SetServiceObjectSecurity on the real ssh-agent service, the pipe wait against the real service, `ssh -G` output with the managed block. As the plan says, these are left to the manual-testing pages, which this lens must not run.
- Whether text search found every AgentBackend implementor: no symbol-index (semantic_graph) tool was available in this session. The compiler's success on Windows and all three cross targets confirms every implementor in the workspace implements the new methods.

ZERO_CHANGES_REQUIRED:
- no
