AUDIT_LENS:
- verification-operations-security-and-order

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (commit 2997073d4be7dacc0099306385f81fa66800df4c; HEAD unchanged at the end of this review)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\002\diff.patch (diff fingerprint 0f916590e83fe05325a8dc751bb964fcda9fd5d2), read in full, lines 1-7656

DIRECTIVE_LEDGER:
- AGENTS.md "When reporting work, say exactly what was checked and how, and what was not checked" -> this report lists every command and its exit status under VALIDATION_RUN, and what was not checked under NOT_VERIFIED.
- AGENTS.md editing rules (show the change and wait for a yes; read the whole file first) -> PLAN_win_finish.md "Approval" records the user's blanket yes for the edits the plan lists. Not contradicted by anything in the diff.
- PLAN_win_finish.md "Final verification": `just confidence` -> reproduced as its components, with `cargo fmt --all -- --check` in place of `cargo fmt`. All exit 0.
- PLAN_win_finish.md "Final verification": `just check-cross` -> reproduced for all three targets. Exit 0.
- PLAN_win_finish.md "Final verification": `mdbook build docs/mdbook` -> reproduced, with output sent to scratch. Exit 0.
- PLAN_win_finish.md "Final verification": `git diff --check`, trailing whitespace in new files, and no new `unwrap`/`expect`/`panic!`/primitive `as` -> reproduced. Clean.
- PLAN.md rule "**Elevated changes are idempotent.** Running one again changes nothing." and the `setup` definition "Running `setup` twice changes nothing the second time." -> VIOLATED for the built-in Administrator account. See MATERIAL_FINDINGS 1.
- aug-PLAN_win_finish.md:28-33 (`config` writes to `config.sshepherd-new`, then renames it, "so a write that fails part way leaves the user's file as it was ... and the new file is removed") -> implemented in `crates/cli/src/commands/config_command.rs:2711-2742` (diff lines). The failure path works when exercised, but no test covers it. See MATERIAL_FINDINGS 2.
- PLAN_win_finish.md D6 ("Not found" is retried every 100 ms for up to 5 s) -> implemented (`wait_for_pipe`), but no test would fail if the retry were removed. See MATERIAL_FINDINGS 3.
- PLAN_win_finish.md D8 / PLAN_win.md ("a malformed `--account` can't inject SDDL") -> verified live, read-only. `setup --dry-run --account "S-1-5-18)(A;;GA;;;WD"` is refused with `... is not a Windows account SID`, exit 1.
- PLAN_win_finish.md D12 (`setup`, `config`, `env` and `sudo-env` exist off Windows and say they are not built there) -> compiled for Linux and macOS by check-cross. Not executed off Windows (see NOT_VERIFIED).
- PLAN_win_finish.md 4.2 (S59 "sets the start type to Manual") -> S59 disables the agent instead. The augmentation does not cover this. Nothing breaks: with Manual, `enable the SSH agent` would already be in place, and 15-setup/01-03 would contradict their own expected output. Minor.

COVERAGE:
- Every file in the diff: Cargo.toml; PLAN.md; PLAN_win.md; README_win.md; aug-PLAN_win_finish.md; crates/cli (command.rs, mod.rs, config_action.rs, config_command.rs, env_arguments.rs, env_command.rs, env_output.rs, env_shell.rs, invocation.rs, setup_arguments.rs, setup_command.rs, setup_step.rs, elevation/command_line.rs, elevation/unsupported_elevation.rs, elevation/windows_elevation.rs, error/mod.rs, main.rs, every changed or new test file including fake_backend.rs); crates/core (agent_backend.rs, agent/mod.rs, setup_change.rs, setup_change_kind.rs, ssh_config/mod.rs, ssh_config/managed_block.rs, error/mod.rs, lib.rs, tests); crates/platform (linux_backend.rs, macos_backend.rs, backend/mod.rs, local_memory.rs, windows_backend.rs, windows_detection.rs, windows_setup.rs, error/mod.rs, lib.rs, operation.rs, tests); every new or changed mdBook page, setup doc, teardown doc, README and SUMMARY.md.
- Unchanged code the diff depends on, read in the worktree: crates/cli/src/main.rs (whole), crates/cli/src/cli.rs (whole), windows_detection.rs:100-330 (`detect`, `ssh_endpoint`, `endpoint_for`, `same_endpoint`, `identity_agent`, `pipe_agent`), windows_backend.rs:95-370 (`status`, `start`, `stop`, `enable`, `set_autostart`, `open_service`, `change_start_type`), crates/cli/src/error/mod.rs:852-884 (`From<PlatformError>`).
- For each changed behaviour, whether a unit or manual test would fail if it regressed:
  - `start`'s note: unit `ssh_note` (3 cases); manual 03-start-and-stop/05.
  - `start`'s pipe wait: unit `wait_for_pipe` for "never there" and "there" only. Nothing tests the retry. See MATERIAL 3.
  - `ssh_finds_agent`: unit `is_native_pipe`; manual 16-config/01 and 03, and 03/05.
  - `setup`: unit `setup_step` (every branch), `make_changes` (order, and stopping at a failure), `relaunch_arguments`, `setup_change_words`, `relaunches_itself`, `dacl_allows_stop`, `with_stop_ace` and `canonical_account`; manual 15-setup/01-05 for `current_account`, the DACL read and write, the UAC relaunch, and the list printed once. No test uses an SDDL alias. See MATERIAL 1.
  - `config`: unit `config_action` (every result, plus BOM cases), `write` (success cases only), and the messages; manual 16-config/01-05. The failure and link paths of `write` are untested. See MATERIAL 2.
  - `env`: unit `env_output`, every `EnvShell` function, and the message; manual 17-env/01-06.
  - `sudo-env`: manual 18-sudo-env/01.
  - Off-Windows `NotBuiltHere`: unit test compiled by check-cross, not run.
- Security boundaries: the hidden `--account` across the UAC boundary, SDDL construction, `SetServiceObjectSecurity` (DACL only), the rights granted (`CCLCRPWP`: no change-config, no WRITE_DAC), shell code that `env` asks the user to eval (only the constant `NATIVE_PIPE` reaches it, not environment input), the atomic config write, and handle and `LocalFree` ownership.
- What errors disclose: new messages carry the user's own paths, the input SID text and code locations. That matches PLAN.md's error rule, and none reaches anyone other than the invoking user.
- Operations: no new environment variables to set, no migrations, no change to defaults. `setup` persistently changes the service DACL, and nothing reverts it (no undo command; README_win.md is silent). Manual-test S59/S60/T55 record and restore the DACL and start type. S61-63/T56 back up and restore `~/.ssh/config`, with a hash check.
- Dependency order: one uncommitted change, so there is no intermediate commit to bisect. Within it, the trait methods (core), all three backend impls (platform) and the `windows-sys` `Win32_Security_Authorization` feature (Cargo.toml) arrive together. Cargo.lock is unchanged and needs no change. Every caller of the changed `relaunch_elevated(&[OsString])` and `Command::run(.., &Invocation)` signatures compiles on Windows and all three cross targets, which shows they were all updated.

REFERENCE_DOCS:
- .claude/references/review-contract.md: read
- PLAN_win_finish.md: read (whole)
- aug-PLAN_win_finish.md: read (whole, in the diff)
- AGENTS.md: read
- PLAN.md: read (rules, the `setup`, `config`, `env`, `sudo-env` and Platform READMEs definitions, and every changed section in the diff)
- PLAN_win.md: read (every changed section in the diff)
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read

EVIDENCE:
- `dacl_allows_stop` compares SID text, but Windows writes some SIDs as SDDL aliases:
  - `crates/platform/src/backend/windows_setup.rs` `ace_allows_stop`: `sid.eq_ignore_ascii_case(account)`, where `account` comes from `canonical_account`/`current_account` (always `S-1-...` form via `ConvertSidToStringSidW`) and `sid` comes from `ConvertSecurityDescriptorToStringSecurityDescriptorW` (alias form where an alias exists).
  - Verified in memory with .NET `RawSecurityDescriptor`, which round-trips through the same Win32 conversions: `D:(A;;CCLCRPWP;;;S-1-5-21-<machine>-500)` comes back as `D:(A;;CCLCRPWP;;;LA)`. A normal user SID (this machine's current user) round-trips unchanged.
  - Live, read-only: `target/debug/sshepherd.exe setup --dry-run --account S-1-5-18` prints `will change: let you stop the SSH agent without administrator rights`, although the default DACL already holds `(A;;CCLCSWRPWPDTLOCRRC;;;SY)`, which includes WP. Exit 0.
- `--account` accepts SDDL group aliases: `setup --dry-run --account WD` and `--account BA` are accepted, exit 0. An injection attempt and `not-a-sid` are refused with exit 1.
- `config` write failure path, run on a scratch copy of `write`/`write_whole` (identical code, std only, in the scratchpad, outside the tree):
  - target is a directory: `PermissionDenied`, the directory is untouched, and no `.sshepherd-new` is left;
  - target is a read-only file: `PermissionDenied`, the contents are still `"orig"`, and no `.sshepherd-new` is left.
  - So the behaviour is correct, and an ordinary read-only temp file would test it.
- `wait_for_pipe` tests (`crates/platform/src/tests/windows_backend.rs`, both new tests) both pass `Duration::ZERO`. A version that opens once and returns, with no loop, passes both.
- `setup` reads before deciding to elevate: `setup_command.rs` `setup()` calls `backend.setup_changes(..)?` before `setup_step`. `open_service` (windows_backend.rs:307-317) maps a refused open to `AccessDenied`, which becomes `NeedsElevation`. A standard user without READ_CONTROL therefore gets "run it again with --elevate" even when `--elevate` was given. This applies only to non-interactive logons: the default DACL grants RC to IU and SU. Minor.
- No semantic_graph or soul MCP tools were available to this reviewer. Symbol questions (callers of changed signatures, trait impls) were settled by the compiler on four targets. Text search was used only for literal messages and links.

VALIDATION_RUN:
- `cargo fmt --all -- --check` -> exit 0
- `cargo check` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0 (every test binary `test result: ok`, 0 failed)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo build` -> exit 0
- `cargo build --release` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0
- `mdbook build docs/mdbook -d <scratchpad>/book` -> exit 0, no warnings or errors in its output
- `git diff --check` -> exit 0 (git printed only its LF->CRLF normalisation warnings for 5 files)
- trailing-whitespace scan (`rg -n '[ \t]+$'`) over each untracked file in the diff -> 0 matches
- `git diff -U0 -- crates | rg '^\+[^+]' | rg '<unwrap/expect/panic/as pattern>'` -> exit 1 (no matches)
- the same pattern with `rg` per untracked file under crates/ -> 0 matches
- relative `.md` link check over every changed or new markdown file -> 0 broken
- `target/debug/sshepherd.exe setup --dry-run --account {WD|BA|S-1-5-18}` -> exit 0 each; `--account not-a-sid` -> exit 1; `--account "S-1-5-18)(A;;GA;;;WD"` -> exit 1; `setup --dry-run` -> exit 0 (read-only: every run printed `nothing changed, because of --dry-run`)
- `pwsh` in-memory `RawSecurityDescriptor` round trip -> `LA` for RID 500
- scratch `cargo run` of the copied `write` failure path -> results as in EVIDENCE
- `git status --porcelain` before and after -> identical; HEAD unchanged; Cargo.lock unchanged; the scratch temp directory was removed
- Disagreements with the implementation's claims: none. PLAN.md and PLAN_win.md say `just confidence` and `just check-cross` pass on Windows, and both reproduce. Test counts were not compared, as the contract directs.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- 1. `setup` never sees its own stop ACE for an account whose SID Windows writes as an SDDL alias. For the built-in Administrator it adds a duplicate ACE on every run.
  - Where: `crates/platform/src/backend/windows_setup.rs`, `ace_allows_stop` (`*kind == ALLOW_ACE_TYPE && sid.eq_ignore_ascii_case(account) && ...`), reached from `dacl_allows_stop` in `WindowsBackend::setup_changes` and `allow_stop` (`crates/platform/src/backend/windows_backend.rs`, the `setup_changes` and `allow_stop` hunks).
  - Why: the account is always the `S-1-5-21-...-500` form, but the DACL text that `service_dacl` reads names that account `LA` (verified above). So the check is false before the change and stays false after it.
  - No test in `crates/platform/src/tests/windows_setup.rs` uses an alias SID, so none would catch this.
  breaks: for anyone signed in as the built-in Administrator account (RID 500; usual on Windows Server and many VMs), every `sshepherd setup` prints `will change: let you stop the SSH agent without administrator rights`. Their token is already elevated, so it makes the change in-process each time, and `allow_stop` re-reads, finds no match, and appends another `(A;;CCLCRPWP;;;<SID>)` to the service DACL. The DACL grows by one redundant ACE per run, and `already in place:` is never printed. The same mismatch already shows for `--account S-1-5-18`, which reports "will change" although `SY` already holds WP.
  rule: PLAN.md, Rules for every feature: "**Elevated changes are idempotent.** Running one again changes nothing." PLAN.md, Feature `setup`: "Running `setup` twice changes nothing the second time."
- 2. The atomic-write failure behaviour the augmentation added has no test.
  - Where: `crates/cli/src/commands/config_command.rs`, `write` (the `if let Err(source) = write_whole(..).and_then(|()| fs::rename(..))` branch, with `let _ = fs::remove_file(&pending)`), and the link-following `fs::canonicalize` branch.
  - Tests: `crates/cli/src/tests/config_command.rs` covers only two successful writes (`given_existing_file_when_written_then_holds_only_new_contents_and_nothing_left_beside_it`, `given_no_file_when_written_then_file_holds_contents`). No manual page triggers a failed write.
  - The failure path is easy to test. A read-only target, exercised on a scratch copy of the same code, gives `PermissionDenied`, leaves the original contents, and leaves no `.sshepherd-new`.
  breaks: aug-PLAN_win_finish.md:28-33 exists so that "a write that fails part way leaves the user's file as it was ... and the new file is removed". If the cleanup line is dropped, or the write goes back to writing the target directly, every test still passes. A user whose `~/.ssh/config` cannot be replaced (read-only, locked by an editor, on a full disk) would then be left with a stray `config.sshepherd-new`, or a truncated config, with nothing to flag it. The behaviour is correct today, but nothing guards it.
- 3. `start`'s wait for the pipe has no test that fails if the wait is removed.
  - Where: `crates/platform/src/backend/windows_backend.rs`, `wait_for_pipe` (the `loop` with `PIPE_POLL_INTERVAL`/`PIPE_WAIT_LIMIT`), used by `WindowsBackend::start`.
  - Tests: both new tests in `crates/platform/src/tests/windows_backend.rs` (`given_pipe_nobody_serves_when_waited_for_then_not_there`, `given_path_that_exists_when_waited_for_then_there`) pass `Duration::ZERO`, so a single open with no retry passes both.
  - The function takes any path, so a test could create a file in a temp folder after a short delay and expect `true` within a limit.
  breaks: D6 is the fix for `start` reporting success before the agent's pipe accepts connections. If the retry is lost, every unit test still passes, and the only remaining check is manual 03-start-and-stop/04, which catches it only when the timing happens to expose it. The user running `sshepherd start` then `ssh-add`, or `sshepherd env --start` in a profile script, gets the "Error connecting to agent" race back with nothing failing.

MINOR_OPTIONAL_IGNORED:
- 12 minor, by category:
  - plan divergences with no victim (S59 disables instead of setting Manual; `config_action` takes a `path`; the WP-boundary fixture is `LCSWPLLO` rather than the plan's `LCSWRPLO`);
  - for non-interactive standard users, `setup --elevate` still tells them to add `--elevate`;
  - hidden `--account` accepts SDDL group aliases (WD, BA), but only with admin consent and with no privilege gain;
  - errors carry two code locations when nested (existing precedent in `Backend`);
  - the rename-based config write replaces an existing file's own DACL with the inherited one, and replaces a dangling link with a file;
  - README_win.md gives no way to undo `setup`'s DACL change (no rule requires one);
  - `--elevate` on `config`/`env`/`sudo-env` relaunches for nothing, and under over-the-shoulder UAC `config --elevate` targets the admin's profile;
  - `ssh_finds_agent` reads a failed `ssh -G` (such as a config syntax error) as "no IdentityAgent";
  - `env` checking the shell before `--start`, and `setup` passing on the relaunch exit code, have no test of their own;
  - git LF->CRLF normalisation warnings on 5 files;
  - 03-start-and-stop/05 never checks with `2>$null` that the note goes to stderr.

NOT_VERIFIED:
- Every live, machine-changing behaviour: the DACL write through `SetServiceObjectSecurity`, the UAC relaunch with `--account` and `--attach-console`, the real pipe wait against the service, `config` writing the real `~/.ssh/config`, and `env --start`. Each changes this machine's service or files. They are left to the manual-testing pages (all `__unverified__`), as PLAN_win_finish.md D13 and "Final verification" direct.
- Off-Windows execution of `given_command_not_built_here_when_shown_then_says_so` and the `NotBuiltHere` arms. check-cross only type-checks them, and no Linux or macOS runner was available.
- Whether `sc.exe sdset ssh-agent <DACL-only SDDL>` in T55 leaves the owner, group and SACL alone. Checking it would mean running a teardown that changes service security.
- The alias mismatch (MATERIAL 1) was confirmed through the SDDL conversion and the `S-1-5-18` dry run. Duplicate ACEs on the real service were not reproduced, because that needs `setup` to run as the built-in Administrator, which is disabled on this machine, and it would change the service DACL.
- No semantic_graph or soul index tools were available to this reviewer. Symbol-level questions were settled by compilation on Windows and the three cross targets instead.

ZERO_CHANGES_REQUIRED:
- no
