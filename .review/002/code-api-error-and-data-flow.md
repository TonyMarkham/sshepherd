AUDIT_LENS:
- code-api-error-and-data-flow

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c, diff fingerprint 0f916590e83fe05325a8dc751bb964fcda9fd5d2)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\002\diff.patch (read in full, lines 1-7655)

DIRECTIVE_LEDGER:
- AGENTS.md "ALWAYS read the whole page or file before proposing a change" / "NEVER edit a file without first showing the exact change" -> PLAN_win_finish.md "Approval" records the user's approval of every listed edit; no violation found in the diff. Review itself proposes no edits.
- AGENTS.md "When reporting work, say exactly what was checked and how, and what was not checked" -> this report gives commands and exit codes; NOT_VERIFIED lists what was not checked.
- PLAN.md "Elevated changes are idempotent. Running one again changes nothing." and the `setup` definition "Running `setup` twice changes nothing the second time." -> NOT met for a user whose SID SDDL writes as an alias (MATERIAL_FINDINGS #1). Met for an ordinary user SID (verified by SDDL round-trip, see EVIDENCE).
- PLAN_win_finish.md D4 (`ssh_finds_agent` from `ssh_endpoint` + native-pipe compare) -> met: crates/platform/src/backend/windows_backend.rs:194-197 uses `ssh_endpoint` and `is_native_pipe`.
- D5 (note after either result line; failure gives no note) -> met: crates/cli/src/commands/command.rs `start` / `ssh_note` (`matches!(.., Ok(false))`).
- D6 (pipe wait, 100 ms / 5 s, ServiceStalled on timeout, busy counts as served) -> met: windows_backend.rs:126-135, 253-265.
- D7 (env decision, Git Bash, quoting, order: parse shell, then --start, then print) -> met: env_command.rs `env` / `env_output`, env_shell.rs `set_line` (fish escapes backslash before quote, correct order).
- D8 (SID passed with hidden --account, canonicalised with ConvertStringSidToSidW, no SDDL injection) -> met: setup_command.rs `relaunch_arguments`, windows_setup.rs:186 `canonical_account`, windows_backend.rs:238 `allow_stop` re-canonicalises before building the ACE.
- D9 (list once; relaunched copy prints only `changed:`; already-elevated process makes changes itself; all-in-place does not elevate) -> met: setup_command.rs `setup` / `setup_step` (lines 93-116), main.rs `relaunches_itself` guard.
- D10/D11 + aug (ACE `(A;;CCLCRPWP;;;SID)`, top-level ACE parsing, hex/code rights, no substring search, insert before `S:`) -> met as written; the SID comparison the plan prescribes is the cause of MATERIAL_FINDINGS #1.
- D12 (NotBuiltHere off Windows; check-cross passes) -> met: command.rs `#[cfg(not(windows))]` arms; `cargo check --all-targets` passed for x86_64/aarch64 Linux and aarch64 macOS.
- aug PLAN_win_finish.md:444 (write to `config.sshepherd-new`, flush, rename; link target replaced; ConfigWrite on failure, pending file removed) -> met: config_command.rs `write` / `write_whole`.
- Plan 3.2 (`Command::run` -> `CliResult<ExitCode>`, `Invocation`, `relaunch_elevated(extra)`, every existing caller passes `&[]`) -> met: main.rs:66 `relaunch_elevated(&[])`, setup_command.rs:73.
- Plan "no unwrap/expect/panic/as casts" -> met: plan's own grep commands printed nothing (see VALIDATION_RUN).

COVERAGE:
- Every file in the diff: Cargo.toml; PLAN.md; PLAN_win.md; README_win.md; aug-PLAN_win_finish.md; all crates/cli, crates/core, crates/platform source and test files listed in the diff header and new-file sections; all docs/mdbook pages (SUMMARY, 15-setup, 16-config, 17-env, 18-sudo-env, S59-S64, T55-T57, edited README/test pages).
- Public API changes traced: `AgentBackend` (+`ssh_finds_agent`, `setup_changes`, `make_setup_change`); new `SetupChange`, `SetupChangeKind` (both `#[non_exhaustive]`), `ManagedBlock`, `CoreError::ManagedBlockUnterminated`; platform `Operation::{FindSshAgent, Setup}`, `PlatformError::{AccountUnknown, AccountInvalid, SecurityRead, SecurityWrite}`, `not_implemented` un-gated, `IDENTITY_AGENT_PATH`, `is_native_pipe`; CLI `Command::run` signature, `relaunch_elevated` signature, `Invocation`.
- Implementors/callers: LinuxBackend, MacosBackend, WindowsBackend, tests::FakeBackend (text search for `impl AgentBackend for`, rg); completeness established by the compiler: `cargo check --workspace --all-targets` on Windows, x86_64 Linux, aarch64 Linux, aarch64 macOS all exit 0, which a missed implementor or caller would fail.
- Error paths followed to what the user sees: ConfigRead/ConfigWrite/ConfigBlockUnterminated; UnknownShell; SetupStopped (reason = Display of the converted CliError); AccessDenied{Setup} -> NeedsElevation "setup needs administrator rights; run it again with --elevate"; service_dacl/set_service_dacl access-denied mapping; canonical_account -> AccountInvalid -> Backend message; ssh_finds_agent never errors on Windows.
- Data flow traced: SID from token (`current_account`) -> AllowStop.account -> `--account` relaunch arg -> `canonical_account` -> `with_stop_ace` -> SDDL -> SetServiceObjectSecurity, and back through QueryServiceObjectSecurity -> SDDL -> `dacl_allows_stop`. Config file bytes -> BOM split -> line-ending detection -> locate/replace -> pending file -> rename. SSH_AUTH_SOCK / MSYSTEM -> env_output -> stdout/stderr.
- Persistence: config write ordering (create pending, write_all, sync_all, rename; pending removed on any failure); setup changes made in order, first failure stops, later ones untried (tested by `given_change_that_fails_when_changes_made_then_stops_there_naming_it`).

REFERENCE_DOCS:
- AGENTS.md: read in full
- PLAN_win_finish.md: read in full
- aug-PLAN_win_finish.md: read in full
- PLAN.md: read the diffed sections and, in full, "Rules for every feature" and the `start`, `setup`, `config`, `env`, `sudo-env` definitions; the rest not read line by line
- PLAN_win.md: read the diffed sections; the rest not read line by line
- .claude/skills/rust-standards/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/reference/conventions.md: section headings only (outside this lens)
- .claude/references/review-contract.md: read in full

EVIDENCE:
- crates/platform/src/backend/windows_setup.rs:435 `ace_allows_stop`: `*kind == ALLOW_ACE_TYPE && sid.eq_ignore_ascii_case(account) && rights_allow_stop(rights)` compares the SDDL SID field textually with the account's `S-1-...` string.
- SDDL round-trip on this machine (PowerShell P/Invoke of ConvertStringSecurityDescriptorToSecurityDescriptorW then ConvertSecurityDescriptorToStringSecurityDescriptorW with DACL_SECURITY_INFORMATION, script in the session scratchpad, read-only):
  - current user's SID -> `D:(A;;CCLCRPWP;;;S-1-5-21-...)` (full SID: ordinary users are fine)
  - this machine's built-in Administrator (RID 500) SID -> `D:(A;;CCLCRPWP;;;LA)`
  - `S-1-5-18` -> `D:(A;;CCLCRPWP;;;SY)`
- crates/platform/src/backend/windows_backend.rs:199-224 `setup_changes` computes AllowStop.in_place with `dacl_allows_stop(&dacl, &account)`; :238-247 `allow_stop` re-checks the same way and otherwise appends via `with_stop_ace` (windows_setup.rs:339), which never removes an existing identical ACE.
- crates/cli/src/commands/setup_command.rs:93-116 `setup_step`: an already-elevated process (built-in Administrator runs elevated by default) goes straight to `MakeChanges` whenever any change is not in place.
- Other paths checked and found correct: `ManagedBlock::locate`/`apply_to` (BOM kept first, CRLF detection, replace-in-place keeps the end marker's own line ending, unterminated -> error before any write); `config_action` mapping incl. BOM cases; `write` removes the pending file on failure and reports the write's own error; `env_output` decision table; fish/POSIX/PowerShell escaping; `wait_for_pipe` loops at least once and treats only NotFound as absent; `relaunch_arguments` adds `--account` only when the user gave none (no clap duplicate-flag error); `make_changes` order and stop-at-first-failure.

VALIDATION_RUN:
- `git status --porcelain` before and after: identical (diff exit 0). Only this report was written.
- `cargo fmt --check` -> exit 0
- `cargo check` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0 (no failures in any binary)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0
- `git diff --check` -> exit 0
- trailing-whitespace grep over untracked files (excluding .review/) -> no matches
- plan's unwrap/expect/panic/as-cast greps over changed and new crate files -> no matches
- No disagreement between my results and the implementation's claimed results (test counts not compared, per contract).

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- 1. `setup`'s "let you stop the SSH agent" check never sees its own ACE for an account whose SID SDDL writes as an alias, so `setup` is not idempotent for that account.
  crates/platform/src/backend/windows_setup.rs:322 `dacl_allows_stop` -> :426-435 `ace_allows_stop` compare the ACE's SID field to the `S-1-...` string with `eq_ignore_ascii_case`. `ConvertSecurityDescriptorToStringSecurityDescriptorW` writes some SIDs as two-letter aliases. Verified here: the machine's built-in Administrator (RID 500) comes back as `LA`, and `S-1-5-18` as `SY`. `current_account()` and `canonical_account()` return the full `S-1-5-21-...-500` form. So after `allow_stop` (windows_backend.rs:238-247) writes `(A;;CCLCRPWP;;;S-1-5-21-...-500)`, the DACL read back holds `...;;;LA)`. `setup_changes` (windows_backend.rs:217-222) reports AllowStop as not in place again, and `allow_stop` adds another identical ACE through `with_stop_ace` (windows_setup.rs:339).
  breaks: a user signed in as the machine's built-in Administrator account. That account runs elevated by default, so `setup_step` (setup_command.rs:108-109) makes the change without a prompt. On every `sshepherd setup` after the first, it prints `will change:`/`changed: let you stop the SSH agent without administrator rights` and adds one more duplicate ACE to the ssh-agent service DACL, so the DACL grows with each run. The same happens for any `--account` given as an alias or as a well-known SID (`SY`, `BA`, `S-1-5-18`). This breaks PLAN.md's rule, quoted: "Elevated changes are idempotent. Running one again changes nothing." It also breaks the `setup` definition: "Running `setup` twice changes nothing the second time." README_win.md's "Running it again changes nothing" is false for these users. No unit test covers an aliased SID. The plan's D11 prescribes the textual comparison, but the aug file does not correct it, and the rule it breaks is in PLAN.md.

MINOR_OPTIONAL_IGNORED:
- 10 minor findings, in these groups:
  - error-message wording/duplication (SetupStopped reason carries the inner error's own location and, for an access-denied `enable`, says "enable needs administrator rights; run it again with --elevate"; `setup --elevate` when the non-elevated DACL read is itself denied tells the user to add `--elevate` they already gave)
  - config write edge cases (rename replaces an explicitly tightened file ACL/attributes with the folder-inherited ones; `fs::canonicalize` failure on unusual file systems becomes ConfigWrite; a dangling symlink is replaced rather than followed; `config --elevate` under a different UAC account writes that account's file)
  - plan-mandated env behaviour (processes that inherit `MSYSTEM` from Git Bash count as Git Bash; "nothing to set: ssh finds the SSH agent…" is printed when SSH_AUTH_SOCK is unset even if an `IdentityAgent` line points elsewhere)
  - duplicated constants (`NATIVE_PIPE`, `AUTH_SOCK_VARIABLE` redefined in the cli crate)
  - untested in-process mappings outside this lens (WindowsBackend::setup_changes start-type -> in_place mapping; `setup()` suppressing the list in the relaunched copy)

NOT_VERIFIED:
- The `semantic_graph` and `soul` MCP index tools were not available in this session's toolset. Caller and implementor completeness was established by compiling every target with `--all-targets`, which covers the workspace, plus a labelled `rg` for `impl AgentBackend for`. No external crate can be checked, and none is published.
- Live Windows behaviour was not run, because it changes machine state: UAC relaunch, QueryServiceObjectSecurity/SetServiceObjectSecurity against the real service, the pipe wait against a real start, and the rename of the real `~/.ssh/config`.
- Whether a domain account with RID 500 (domain Administrator) also comes back as `LA` was not checked. Only this machine's local RID-500 account was round-tripped.
- `mdbook build docs/mdbook` was not run. The docs are outside this lens, and the build output path was not confirmed as gitignored.

ZERO_CHANGES_REQUIRED:
- no
