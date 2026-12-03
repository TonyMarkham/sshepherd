PASS:
- 004

BLOCKING:
none

MATERIAL:
1. crates/cli/src/commands/command.rs:250-281 — no test calls `sudo_env` or the `Command::run` arms that send `Setup`, `Config`, `Env` and `SudoEnv` to their functions and map success to exit 0. The only `NotBuiltHere` test is `#[cfg(not(windows))]`, and no gate runs it.
   breaks: if `sudo-env` starts calling the backend, exits non-zero or changes its words, or an arm calls the wrong function, `just confidence` still passes. Only the unverified manual test 18-sudo-env would catch it.

2. crates/cli/src/commands/setup_command.rs:49-77 and crates/cli/src/main.rs:70 — no test covers `setup` printing the `will change:` / `already in place:` list only when not relaunched (D9), or main setting `relaunched` from `--attach-console`.
   breaks: after a regression in either place, a user running `setup --elevate` sees the list printed twice (once by the elevated copy) or not at all before the UAC prompt, and no automated test fails.

3. PLAN.md:97-98 and PLAN_win.md's `status` section and progress overview — the `status` definition says "Admin: Not required" and PLAN_win.md marks `status` built, but on Windows `status` fails with "needs administrator rights" in a session outside the Interactive and Service groups, such as a scheduled task's.
   breaks: readers of both plans are told `status` meets its definition everywhere, when it does not in that session, against PLAN.md's rule that every difference from a definition is recorded as work in the OS plan.
   remedies: a "Gaps from the definition" part in PLAN_win.md's `status` section, with its progress row marked Partly; or a change to the definition, which PLAN_win_finish.md:604 rules out without the user's wording.

4. docs/mdbook/src/manual-testing/16-config/ — no step checks that an existing `~/.ssh/config` keeps its access list when `config` updates it, or that OpenSSH still reads the file afterwards.
   breaks: if `copy_file_access` misbehaves on a real `~/.ssh/config`, or OpenSSH rejects the replaced file, no test shows it, though this behaviour exists to stop `config` widening or breaking the file's permissions.

NEEDS_DECISION:
none

UNRESOLVED_COUNT:
- 4
