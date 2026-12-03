AUDIT_LENS:
- verification-operations-security-and-order

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint 1528ad3999e0dfc2a4ade7a2a0bce0fab3aacd60)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\005\diff.patch (read in full, all 9143 lines)

DIRECTIVE_LEDGER:
- AGENTS.md "When reporting work, say exactly what was checked and how, and what was not checked" -> applies to this report; VALIDATION_RUN and NOT_VERIFIED list every command and every gap.
- AGENTS.md edit-approval, question-dialog and read-whole-file rules -> govern the implementer's process, which the diff cannot show; PLAN_win_finish.md "Approval" records the blanket yes. Not assessable from the tree.
- PLAN_win_finish.md "Final verification": `just confidence` -> reproduced component by component (fmt as `--check`, not `cargo fmt`), every one exit 0. `just check-cross` -> reproduced for all three targets, exit 0. `mdbook build docs/mdbook` -> exit 0 (built to the scratchpad with `-d`). `git diff --check` -> exit 0. Trailing-whitespace scan of new files -> no matches. The two unwrap/expect/panic/`as`-cast scans -> no matches.
- PLAN_win_finish.md D12 "`just check-cross` must still pass" -> holds; the `NotBuiltHere` arms compile on x86_64/aarch64 Linux and aarch64 macOS, and clippy with `-D warnings` is clean on x86_64 Linux and aarch64 macOS.
- PLAN_win_finish.md 5.1 "Every command and message in it must be the code's own" (README_win.md) -> spot-checked ten strings with `rg -F` against non-test code; all ten found.
- PLAN_win_finish.md 4.2 says S59 "sets the start type to Manual, so the first two changes have something to do"; S59 disables the agent instead. The augmentation does not cover this. The plan's own sentence is inconsistent, because Manual leaves `enable` already in place, and Disabled delivers what it intends, so this is counted as minor.
- mdbook-manual-tests conventions.md, teardown rules -> T55 has a recovery-path gap. See MATERIAL_FINDINGS.
- rust-standards "Run `cargo miri test` for every crate with `unsafe` code" -> not run. See NOT_VERIFIED.

COVERAGE:
- Every file in the diff: Cargo.toml/Cargo.lock (new `Win32_Security_Authorization` feature; `tempfile` as a platform dev-dependency), PLAN.md, PLAN_win.md, README_win.md, aug-PLAN_win_finish.md, every crates/cli, crates/core and crates/platform file (changed and new), every docs/mdbook page (changed and new), including setup docs S59 to S65 and teardown docs T55 to T57.
- Behaviours mapped to tests:
  - `start`'s note: `ssh_note` and `start_report` tests in crates/cli/src/tests/command.rs.
  - pipe wait: `wait_for_pipe` tests in crates/platform/src/tests/windows_backend.rs.
  - `setup` decision logic: `setup_step`, `change_lines`, `make_changes`, `relaunch_arguments` and `setup_change_words` tests in crates/cli/src/tests/setup_command.rs; `Command::run` exit code in tests/command.rs; `Cli::invocation` in tests/cli.rs; relaunch command line in tests/command_line.rs.
  - setup state on Windows: `setup_changes_for` in tests/windows_backend.rs; DACL check and edit, SID canonicalisation, the alias round trip and the token SID in tests/windows_setup.rs.
  - `config`: `config_action` (all five outcomes, BOM), `config_in` (add, dry-run, nothing to add, up to date), `write` (replace, read-only failure leaves the file and no stray pending file, DACL kept via icacls, new file) in tests/config_command.rs; ManagedBlock in crates/core/src/tests/managed_block.rs.
  - `env`: tests/env_command.rs and tests/env_shell.rs.
  - `sudo-env`: tests/command.rs.
  - error texts: tests/error.rs.
- Security boundaries examined:
  - the hidden `--account` flag and SDDL injection (blocked by the `ConvertStringSidToSidW` round trip in `canonical_account`, windows_setup.rs:76-95);
  - `--attach-console` marking `relaunched`, which skips the elevation check but cannot raise privilege because every change still goes through the SCM;
  - DACL read with `READ_CONTROL`/`DACL_SECURITY_INFORMATION` only, and write with `WRITE_DAC`/`DACL_SECURITY_INFORMATION` only, so owner, group and SACL are untouched;
  - the ACE granted (`CCLCRPWP` to one SID);
  - `LocalMemory` ownership of every `LocalAlloc` buffer;
  - the `config` write path (pending file, DACL copy, rename);
  - error text disclosure (code locations, as in every existing error; paths are the user's own).
- Operator-facing: no new environment variable the program depends on beyond reading `MSYSTEM`. The service DACL change persists and has no automatic rollback; the manual tests record it and restore it in S59/S60 and T55. README_win.md describes `setup` but not how to undo it, and no rule requires that (minor).
- Dependency order: one uncommitted change set, so bisectability does not apply. All four `AgentBackend` implementors (Windows, Linux, macOS, `FakeBackend`) gained the three new methods in the same change, and the cross-target checks prove it builds everywhere. `cargo check --workspace --locked --all-targets` exits 0, so Cargo.lock is consistent.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read (the sections the diff touches, the rules for every feature, and the `setup` and Platform README definitions)
- PLAN_win.md: read through the diff hunks and their context
- PLAN_win_finish.md: read in full
- aug-PLAN_win_finish.md: read in full (it is part of the diff)
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read

EVIDENCE:
- crates/cli/src/main.rs:64 `if cli.elevate && !cli.command.relaunches_itself() && !is_elevated()?` keeps `setup` from being relaunched before it lists its changes. Only the predicate is unit-tested (tests/command.rs `given_setup_when_asked_whether_it_relaunches_itself_then_yes`); this line is covered by manual tests 15/03 and 15/05 (minor).
- crates/cli/src/commands/config_command.rs:153-154 (doc comment) and :159 `fs::canonicalize(path)`: "When `path` is a link, the file it points to is replaced and the link stays". aug-PLAN_win_finish.md (entry for line 444) requires the same. No unit or manual test exercises a link.
- docs/mdbook/src/manual-testing/common/teardown/T55-recorded-service-settings.md:84-85: the DACL comparison warns on a mismatch, then `Remove-Item $record` runs anyway. Line 21 anticipates step 1 failing ("In an ordinary console `sc.exe` fails with `Access is denied`, and nothing is put back"). Line 111 tells the tester to "Run this teardown again", but step 1 then throws because the record is missing. docs/mdbook/src/manual-testing/00-before-you-start/01-windows-ssh-agent.md has no DACL or `sdset` step (`grep -i -E "dacl|sdset|permission"` returned nothing).
- Release binary run against a scratch home (USERPROFILE redirected to the scratchpad, never the real home), non-elevated shell:
  - `config --dry-run` printed the block and "nothing written, because of --dry-run", exit 0;
  - `config` added the block and kept `\r\n`, with no `config.sshepherd-new` left behind, exit 0;
  - `config` again printed "is already up to date", exit 0;
  - `env` with another pipe printed the PowerShell line on stdout, exit 0;
  - `env` with `SSH_AUTH_SOCK` unset printed nothing on stdout, exit 0;
  - `env` with `MSYSTEM=MINGW64` and a Git socket printed only the Git Bash note, exit 0;
  - `env --shell ksh` gave the unknown-shell error, exit 1;
  - `sudo-env --install` printed the not-needed line, exit 0;
  - `setup --dry-run` listed three lines plus the dry-run line from a non-elevated process, exit 0, which bears out "listing needs no admin";
  - `setup` without `--elevate` listed the changes, then printed "setup needs administrator rights; run it again with --elevate [crates\cli\src\commands\setup_command.rs:128:13]", exit 1;
  - `--help` lists setup, config, env and sudo-env between keys and help, as 02-command-line/01's new warning says.
- Symlink creation in the scratchpad failed: `New-Item -ItemType SymbolicLink` gave "Administrator privilege required for this operation."

VALIDATION_RUN:
- `cargo fmt --all --check` -> exit 0
- `cargo check --workspace --all-targets` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0, then 5 more consecutive runs -> exit 0 each (no flakiness seen in the timing-based `wait_for_pipe` test or the icacls test)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo build` -> exit 0; `cargo build --release` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps --target x86_64-unknown-linux-gnu -- -D warnings` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps --target aarch64-apple-darwin -- -D warnings` -> exit 0
- `cargo check --workspace --locked --all-targets` -> exit 0
- `mdbook build docs/mdbook -d <scratchpad>/book` -> exit 0
- `git diff --check` -> exit 0
- `git ls-files --others --exclude-standard | grep -v '^\.review/' | xargs -r rg -n '[ \t]+$'` -> no matches (xargs 123 from rg's no-match exit, nothing on stderr)
- The plan's two unwrap/expect/panic/`as`-cast scans -> no matches (rg exit 1 / xargs 123)
- `git status --porcelain=v1 -uall` before and after -> identical; HEAD unchanged at 2997073. I created nothing in the tree except this report.
- Disagreements with claimed results: none. PLAN.md and PLAN_win.md claim that `just confidence` and `just check-cross` pass; every component command reproduced green. Test counts were not compared, as the contract directs.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- T55's check step deletes the only record of the original service DACL even when the restore failed, so the doc's own recovery instruction cannot work. docs/mdbook/src/manual-testing/common/teardown/T55-recorded-service-settings.md:84-85: `Remove-Item $record` runs whether or not the comparison on line 84 passed. Line 111 then says "Run this teardown again", but step 1 (lines 38-40) throws "...is missing, so nothing was put back". 00-before-you-start/01-windows-ssh-agent.md has no step that restores the DACL.
  breaks: any tester whose step 1 did not take effect, such as one who ran it in an ordinary console, the case line 21 itself anticipates, or one whose `sc.exe sdset` failed. Their machine keeps `(A;;CCLCRPWP;;;<their SID>)` on the ssh-agent service permanently, with no record of the original descriptor to restore. After S59 the agent is also left Disabled until 01. Windows SSH Agent is run. This happens on the first failed teardown of any 15-setup test.
  rule: conventions.md, teardown docs: "A teardown doc: restores everything the setup recorded, in the reverse order it was changed; can be run after a failed or abandoned test, not only after a pass". Deleting the record makes a second run unable to restore anything.
- The link-preserving write in `config` has no test that would fail if it regressed. crates/cli/src/commands/config_command.rs:153-159 (`write`), required by aug-PLAN_win_finish.md (entry for line 444): "When `~/.ssh/config` is a link, the file it points to is replaced, and the link stays". No unit test in crates/cli/src/tests/config_command.rs and no 16-config manual test exercises a linked `config`. Creating a symbolic link needs privilege or Developer Mode on Windows (refused on this machine), so a unit test would have to skip when link creation is refused.
  breaks: a user whose `~/.ssh/config` is a symbolic link into a dotfiles folder. If `canonicalize` were dropped or changed, `sshepherd config` would silently replace the link with a regular file, cutting the user's config off from their dotfiles, and nothing in the suite would notice. This happens whenever that path is next edited.
  rule: review contract, material criterion: "it leaves a changed behaviour with no test that would fail if that behaviour regressed".

MINOR_OPTIONAL_IGNORED:
- 13 minor items:
  - untested wiring with a tested predicate or manual coverage (3): the main.rs:64 relaunch condition; `start`'s "started" line plus its note; `env --start` carrying the note into its messages;
  - untested edge paths (2): `config_in` creating a missing `.ssh` folder; a dangling link at `~/.ssh/config`, which takes the NotFound branch and is replaced by a regular file;
  - message cosmetics (1): `SetupStopped` shows two code locations;
  - security hardening (2): hidden `--account` accepts group aliases such as `WD`, which needs admin consent anyway; the pending file briefly carries the folder's inherited DACL before `copy_file_access`;
  - operational docs (4): README_win.md doesn't say how to undo `setup`; S59/S60 expected prose names only auto and delayed-auto; 15/04's expected `start` output assumes no note while S60 leaves `SSH_AUTH_SOCK` as it is; `setup --elevate` from a session outside the Interactive group fails before relaunch with the needs-`--elevate` message;
  - plan divergence (1): S59 uses Disabled where plan 4.2 says Manual.

NOT_VERIFIED:
- The linked `~/.ssh/config` path: no symbolic link could be created in the scratchpad ("Administrator privilege required for this operation").
- What `sc.exe sdset ssh-agent <D:-only string>` (T55 line 41) does to the service's SACL. Checking it needs an elevated change to the service, which I did not make. If sc.exe writes SACL information as well, the default audit SACL would be cleared, and T55 step 3 compares only the DACL, so it would not notice.
- Live elevated behaviour: the `setup --elevate` UAC relaunch and its `changed:` lines; `allow_stop` writing the DACL; `stop`/`start` without admin after setup; `wait_for_pipe` inside a real service start. All of these change the machine's service state, so I left them to the manual tests.
- `cfg(not(windows))` tests (such as `given_command_not_built_here_when_shown_then_says_so`) were compiled through the cross checks but not executed, because no Linux or macOS runner was available.
- `cargo miri test` (rust-standards, for crates with `unsafe`) was not run. The `unsafe` code is Win32 FFI, which miri cannot run, and the repository's gate does not include it.

ZERO_CHANGES_REQUIRED:
- no
