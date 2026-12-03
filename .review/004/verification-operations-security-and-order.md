AUDIT_LENS:
- verification-operations-security-and-order

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (HEAD 2997073; `git rev-parse HEAD^{tree}` gave the same ID before and after this review)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\004\diff.patch (fingerprint 83f23066cf9a80a9805417000666487a9500499e), read in full, all 8557 lines

DIRECTIVE_LEDGER:
- AGENTS.md "When reporting work, say exactly what was checked and how, and what was not checked" -> followed in VALIDATION_RUN and NOT_VERIFIED below.
- AGENTS.md "NEVER edit a file without first showing the exact change" -> the plan's Approval section waives this for the listed edits. This review edited nothing; `git status --porcelain` was the same before and after.
- PLAN_win_finish.md "Final verification": `just confidence`, `just check-cross`, `mdbook build docs/mdbook`, `git diff --check`, the trailing-whitespace scan and the banned-pattern scans. All re-run, all pass (see VALIDATION_RUN).
- PLAN_win_finish.md D6 (pipe wait), D5 (note after both lines), D7 (env), D8/D9 (setup's SID and list-once), D10/D11 as corrected by aug-PLAN_win_finish.md (`CCLCRPWP`, combined rights, alias SIDs), D12 (NotBuiltHere off Windows). The code matches. D9's list-once has no automated test (MATERIAL 2).
- PLAN_win_finish.md 4.2 says "it sets the start type to Manual", but S59 disables the agent instead. The augmentation doesn't cover this. Nothing breaks, because all three changes then have something to do, so it's counted as minor.
- rust-standards "Run `cargo miri test` for every crate with `unsafe` code" -> not runnable here (NOT_VERIFIED).
- rust-standards "Before saying Rust work is done" (fmt --check, clippy, test, doc) -> all run, all exit 0.
- mdbook-manual-tests "Run `mdbook build <book>`. It must exit 0." -> run into the scratchpad, exit 0.

COVERAGE:
- Every file in the diff. That includes Cargo.toml/Cargo.lock (new `Win32_Security_Authorization` feature, `tempfile` dev-dependency), PLAN.md, PLAN_win.md, README_win.md and aug-PLAN_win_finish.md. In crates/core: the trait, SetupChange, SetupChangeKind, ManagedBlock and the error. In crates/platform: the windows/linux/macos backends, windows_setup, windows_file_access, local_memory, detection, operation, error and lib. In crates/cli: command, main, error, elevation, the config, env and setup modules, invocation, and every new or extended test file. In the docs: all 18 new mdBook pages, 6 new setup docs, 3 new teardown docs and every edited summary.
- Behaviours checked against tests: the start note (`ssh_note`, `start_report`), `wait_for_pipe`, `ssh_finds_agent` (through `ssh_endpoint` and `is_native_pipe`), `setup_changes_for`, `dacl_allows_stop`, `with_stop_ace`, `canonical_account`, `full_sid`, `current_account`, `setup_step`, `make_changes`, `relaunch_arguments`, `elevated_arguments`, `config_action`, `config_in`, `write` (atomic replace, failure leaves the file alone, DACL kept), `ManagedBlock` find/matches/apply_to, `env_output`, `env_report`, `EnvShell`, and the new error messages.
- Security boundaries: the persistent change to the service DACL and who it grants what; `--account` validation and SDDL injection; the hidden `--attach-console` flag deciding `relaunched`; the `env` output that gets eval'd (a constant value, so no injection); `config`'s write path (pending file, rename, DACL copy, symlink target); `ssh -G` now spawned by `start`, `config` and `env --start`.
- Error disclosure: the new messages include the path, the OS reason and the source location `[crates\...:line:col]`. That's the existing convention for every error. Nothing new crosses a trust boundary: no secrets, and no other user's data.
- Operator-facing: no new environment variables and no changed defaults. `setup` makes a persistent change to the machine-wide service DACL that only a manual `sc.exe sdset` undoes (T55 does this for the tests; README_win.md doesn't mention it).
- Dependency order: one uncommitted change with no history, so there's no bisect to break. The `AgentBackend` trait gained three required methods. The four implementors `rg "impl AgentBackend for"` found (WindowsBackend, LinuxBackend, MacosBackend, test FakeBackend) are all updated, and check-cross compiles the Linux and macOS ones.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read through the diff (changed hunks)
- PLAN_win.md: read through the diff (changed hunks)
- PLAN_win_finish.md: read in full
- aug-PLAN_win_finish.md: read in full
- .claude/skills/rust-standards/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read in full
- .claude/references/review-contract.md: read in full

EVIDENCE:
- Ran the debug binary from the worktree. Only read-only commands, plus `config` against a scratch USERPROFILE:
  - `sshepherd --help` lists setup, config, env and sudo-env between keys and help (exit 0).
  - `sshepherd sudo-env --install --dry-run` prints "sudo-env isn't needed here: an elevated process uses the same SSH agent" (exit 0).
  - `sshepherd setup --dry-run` prints two `already in place:` lines, `will change: let you stop the SSH agent without administrator rights` and `nothing changed, because of --dry-run` (exit 0). No UAC prompt, no change.
  - In pwsh with `SSH_AUTH_SOCK` set to a pipe nobody serves:
    - `start` printed the already-running line plus the `note: ssh won't find this agent yet; run `sshepherd config`` line (exit 0).
    - `config --dry-run` showed the 3-line block and wrote nothing.
    - `env` printed `$env:SSH_AUTH_SOCK = '\\.\pipe\openssh-ssh-agent'`. `env --shell fish` and `env --shell bash` print exactly D7's lines.
    - `env --shell Fish` exits 1 with the unknown-shell message.
    - `env | Invoke-Expression` set the variable to the native pipe.
  - In Git Bash (MSYSTEM=MINGW64), `env` prints only the Git Bash note when SSH_AUTH_SOCK names another agent, and no code.
  - `config` with USERPROFILE pointed at the scratchpad:
    - on a `\r\n` file it added the block plus an empty line at the top, keeping `\r\n`, and printed "added the sshepherd block to ...".
    - a second run printed "... is already up to date".
    - no `config.sshepherd-new` was left behind.
    - an unterminated block exits 1 with the no-end-marker message.
    - a UTF-16 file exits 1 with "failed to read ...: stream did not contain valid UTF-8".
- crates/cli/src/commands/setup_command.rs:99-101: `setup_step` returns `MakeChanges` whenever `invocation.relaunched`, before it checks `dry_run`, the in-place list or elevation. `relaunched` is `cli.attach_console.is_some()` (crates/cli/src/main.rs:70). The plan's 3.4 step 1 specifies this order, and only the hidden `--attach-console` flag reaches it, so it's counted as minor.
- crates/platform/src/backend/windows_setup.rs `canonical_account`: `ConvertStringSidToSidW` also accepts SDDL aliases, so `--account WD` canonicalises to S-1-1-0. Only an elevated copy acts on it, so no unprivileged boundary is crossed (minor).
- No test calls `Command::run`, `setup_command::setup`, `command::sudo_env`, `config_command::config` or `env_command::env` (`rg -n "setup\(|sudo_env|SudoEnv|\.run\(&" crates/cli/src/tests` matched nothing). Their pure helpers are tested.

VALIDATION_RUN:
- `cargo fmt --all -- --check` -> exit 0
- `cargo check` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0 (run twice, exit 0 both times, no FAILED or panicked lines)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo build` -> exit 0
- `cargo build --release` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps --target x86_64-unknown-linux-gnu -- -D warnings` -> exit 0 (beyond the gate)
- `cargo clippy --workspace --all-targets --no-deps --target aarch64-apple-darwin -- -D warnings` -> exit 0 (beyond the gate)
- `mdbook build docs/mdbook --dest-dir <scratchpad>/book` -> exit 0, no warnings or errors in its output
- `git diff --check` -> exit 0 (LF/CRLF notices only)
- `git ls-files --others --exclude-standard | grep -v '^\.review/' | xargs -r rg -n '[ \t]+$'` -> no matches (rg exit 1 per file, xargs 123)
- `git diff -U0 -- crates | rg '^\+[^+]' | rg 'unwrap\(|expect\(|panic!\(|\bas (u|i)(8|16|32|64|128|size)\b|\bas f(32|64)\b'` -> no matches (exit 1)
- `git ls-files --others --exclude-standard -- crates | xargs -r rg -n '<same pattern>'` -> no matches
- `cargo miri --version` -> "the 'miri' component ... is not available for the 'stable-x86_64-pc-windows-msvc' toolchain"
- `git status --porcelain`, before and after -> identical
- Disagreements with the implementation's claims: none. PLAN.md and PLAN_win.md claim `just confidence` and `just check-cross` pass, and every command they comprise passed here. `just confidence` was not invoked as-is, because its `fmt` recipe runs `cargo fmt`, which rewrites source. `cargo fmt --all -- --check` was run in its place.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- `sudo-env` on Windows, and the `Command::run` arms for the four new subcommands, have no test that would fail if they regressed.
  `sudo_env` (crates/cli/src/commands/command.rs:278-281) and its dispatch arm (command.rs:260) are new behaviour: one fixed line on stdout, exit 0, for any flags, and no backend call. No test calls either function, and PLAN_win.md:267 says so ("No unit test: it prints one fixed line"). The same holds for the `#[cfg(windows)]` arms that route `Setup`, `Config` and `Env` to `setup`, `config` and `env`, and for `.map(|()| ExitCode::SUCCESS)` (command.rs:250-267). Only the helpers behind them are tested. Off Windows, the only test of `NotBuiltHere` (crates/cli/src/tests/error.rs `given_command_not_built_here_when_shown_then_says_so`) is `#[cfg(not(windows))]`. No gate runs it, because `just test` runs on Windows and `just check-cross` only compiles.
  breaks: whoever next edits `Command::run` or `sudo_env`. If `sudo-env` starts calling the backend, failing, exiting non-zero or printing different words, or if an arm is routed to the wrong function, `just confidence` stays green. Only a manual run of 18-sudo-env (still `__unverified__`) would catch it.
- `setup`'s "list once" behaviour (D9) and the `relaunched` wiring in main have no test.
  `setup` (crates/cli/src/commands/setup_command.rs:49-77) prints the `will change:` / `already in place:` lines only when `!invocation.relaunched` (line 59). The elevated copy is told it's that copy by `relaunched: cli.attach_console.is_some()` (crates/cli/src/main.rs:70). Tests cover `setup_step`, `make_changes` and `relaunch_arguments`, but nothing calls `setup` or builds the `Invocation` the way main does. PLAN_win.md's setup "Verified" list doesn't claim this either.
  breaks: a user running `setup --elevate` after a regression in either place. The elevated copy would print the full list again into the user's console, or the first copy would print nothing before the UAC prompt (D9). No automated test would fail. Only manual test 15-setup/03, still unverified, would show it.

MINOR_OPTIONAL_IGNORED:
- 10 minor items:
  - the hidden `--attach-console` makes `setup` skip `--dry-run`, the in-place check and the elevation check (the plan specifies this order)
  - `--account` accepts SDDL aliases such as `WD`, which grant a group (only an admin-approved copy acts on it)
  - README_win.md doesn't say how to undo `setup`'s persistent change to the machine-wide service DACL, or that the granted user can then stop the agent for every user
  - S59 disables the agent where plan 4.2 says it sets Manual
  - `dacl_allows_stop` ignores deny ACEs and group membership, so it can report "already in place" on unusual DACLs
  - `copy_file_access` is tested only on a protected DACL; the common inherited case is untested
  - a UTF-16 `~/.ssh/config` gives a clean ConfigRead error rather than being handled
  - `setup --elevate` in a session without READ_CONTROL/QUERY_CONFIG says "run it again with --elevate"
  - the pipe-wait wiring in `WindowsBackend::start`, the re-check in `allow_stop` and the symlink path of `write` are untested (they need the real service, or symlink privilege)
  - the command_line test compares the joined string where plan 3.9 describes a split round-trip

NOT_VERIFIED:
- `#[cfg(not(windows))]` tests and the NotBuiltHere arms only type-checked for Linux and macOS. No Linux or macOS runner here executes them.
- `cargo miri test` (rust-standards rule for crates with `unsafe`): the miri component isn't available for this toolchain. The new `unsafe` is all Windows FFI, which miri can't execute anyway.
- Live, machine-changing behaviour, which this review must not trigger:
  - the UAC relaunch of `setup --elevate`
  - `SetServiceObjectSecurity` writing the DACL
  - `stop` without `--elevate` after `setup`
  - the pipe wait when starting a stopped agent
  - `env --start` from a stopped agent
  - the `sc.exe sdset` restore in T55
  These are covered only by the `__unverified__` manual-testing pages.
- Symbol-level caller analysis: no `semantic_graph` index tool was available in this session. Trait implementors and test callers were found with `rg`, which can miss macro-generated or aliased uses.

ZERO_CHANGES_REQUIRED:
- no
