PASS:
- 005

BLOCKING:
none

MATERIAL:
1. PLAN_win_finish.md:539 — the plan says the 15-setup setup doc sets the start type to Manual; S59 (docs/mdbook/src/manual-testing/common/setup/S59-recorded-service-settings-and-disabled-agent.md:108-149) disables the agent instead, and the augmentation has no entry for this line.
   breaks: whoever executes the plan in the live repository writes a setup doc that sets Manual, so `enable the SSH agent` is already in place and the first expected line of 15-setup tests 01-03 is wrong.

2. PLAN_win_finish.md:619-623 — the final-verification whitespace check (`git ls-files --others --exclude-standard | xargs -r rg -n '[ \t]+$'`) also scans the untracked `.review/*/diff.patch` files, whose diff context lines are a single space.
   breaks: anyone running the plan's final verification in this worktree gets hundreds of hits that are not defects, and cannot tell a real one among them.
   remedies: correct the check so it leaves `.review/` out; or have git ignore `.review/`.

3. crates/cli/src/commands/config_command.rs:153-159 — `write` replaces the file a linked `~/.ssh/config` points to and keeps the link, but no unit test or 16-config manual test uses a linked `config`; on the gate machine a unit test cannot create the link without the symlink privilege or Developer Mode.
   breaks: if the `canonicalize` step regressed, `sshepherd config` would replace a user's dotfiles link with a regular file, cutting their config off from their dotfiles, and nothing would fail.

4. docs/mdbook/src/manual-testing/02-command-line/01-help-lists-the-commands.md:21-25, :58-62 — the warnings say only that four more lines appear between `keys` and `help`; the page never gives the text of the `setup`, `config`, `env` and `sudo-env` help lines.
   breaks: a tester cannot check the help-text requirements of Stage 3.8 (setup names its changes and says `--dry-run` needs no admin, env gives the `eval`/`Invoke-Expression` lines, sudo-env says it is not needed on Windows), so a wrong or missing help text passes.

5. docs/mdbook/src/manual-testing/common/teardown/T55-recorded-service-settings.md:84-85 — `Remove-Item $record` runs even when the DACL comparison on line 84 fails, so line 111's "Run this teardown again" then stops at step 1 because the record is gone.
   breaks: a tester whose restore did not take effect (the ordinary-console case line 21 anticipates, or a failed `sc.exe sdset`) is left with the `(A;;CCLCRPWP;;;<SID>)` ACE on the ssh-agent service for good, and after S59 a disabled agent, with no record to restore from.

NEEDS_DECISION:
1. PLAN.md:833, :846 and PLAN_win.md:24, :70, :72-73, :86-88, :93, :517 — edits recording that on Windows `status`, `start` and `stop` need admin outside the Interactive and Service groups until `setup`, and downgrading `status` to Partly. They are outside the edits PLAN_win_finish.md lists, and the plan's approval covers only those and corrections toward the plan; the `status` behaviour they record predates this work.
   keep them: PLAN_win.md:51's rule that every difference from a definition is listed is met, but AGENTS.md requires the user's explicit yes to these exact lines, which nobody has given.
   revert them: AGENTS.md is met, but PLAN.md and PLAN_win.md again say `status` needs no admin and is built, which the service's default DACL contradicts, against PLAN_win.md:51.

UNRESOLVED_COUNT:
- 5
