PASS:
- 002

BLOCKING:
none

MATERIAL:
1. crates/platform/src/backend/windows_setup.rs:426 — `ace_allows_stop` compares the ACE's SID field as text with the account's `S-1-...` string, but Windows writes some SIDs back as SDDL aliases (RID 500 as `LA`, `S-1-5-18` as `SY`), so the stop ACE `setup` adds is never recognised for those accounts.
   breaks: for a user signed in as the built-in Administrator (already elevated, so no prompt), every `sshepherd setup` reports "will change", appends another duplicate `(A;;CCLCRPWP;;;<SID>)` to the ssh-agent service DACL and never says "already in place"; this breaks PLAN.md's "Elevated changes are idempotent" and "Running `setup` twice changes nothing the second time". No test uses an aliased SID.

2. crates/platform/src/backend/windows_setup.rs:322 — `dacl_allows_stop` counts any allow ACE for the user that grants `WP` as in place, so an ACE left by an earlier build, `(A;;LCRPWP;;;<SID>)`, satisfies it and `CC` is never added.
   breaks: on a machine that ran the earlier `setup` (the development machine, if 15-setup was run there), `setup` says "already in place", yet `stop` from outside the Interactive group still fails with "status needs administrator rights".

3. PLAN_win.md:89 and crates/cli/src/commands/command.rs:391 — PLAN_win.md says Authenticated Users can start the agent without admin, but `start_agent` reads the status first, which needs QUERY_CONFIG (`CC`), and the default descriptor gives Authenticated Users only `RP`.
   breaks: `sshepherd start` from an SSH-server or batch logon on a machine `setup` hasn't touched fails with "status needs administrator rights", contrary to what PLAN_win.md promises.
   remedies: qualify the PLAN_win.md statement to interactive sessions; or make `start` stop depending on QUERY_CONFIG.

4. crates/cli/src/commands/config_command.rs:137 — the failure path of `write` (pending file removed, user's file left as it was) and its link-following branch have no test; the two tests cover only successful writes. A read-only target makes the failure path testable.
   breaks: dropping the cleanup, or reverting to writing the target directly, passes every test, and a user whose `~/.ssh/config` cannot be replaced (read-only, locked, disk full) is left with a stray `config.sshepherd-new` or a truncated config — the outcome aug-PLAN_win_finish.md:444 exists to prevent.

5. crates/platform/src/backend/windows_backend.rs:253 — both `wait_for_pipe` tests pass `Duration::ZERO`, so a version that opens once with no retry passes them; nothing tests that the wait retries until the pipe appears.
   breaks: losing the retry (D6) brings back the race where `sshepherd start` then `ssh-add`, or `env --start` in a profile script, fails with "Error connecting to agent", and only a timing-dependent manual test (03-start-and-stop/04) could catch it.

NEEDS_DECISION:
none

UNRESOLVED_COUNT:
- 5
