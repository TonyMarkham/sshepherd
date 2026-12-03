# Augmentation — PLAN_win_finish.md

Corrections to PLAN_win_finish.md. Where this contradicts the plan, this is correct.

## PLAN_win_finish.md:177 — the ACE `setup` adds
plan says: "adding the ACE `(A;;LCRPWP;;;<SID>)` to the DACL"
correct:   the ACE is `(A;;CCLCRPWP;;;<SID>)`. `stop` reads the status before it
           stops the agent, and `WindowsBackend::status` opens the service with
           `QUERY_STATUS | QUERY_CONFIG`, so `CC` (query config) is needed as
           well as `LC`. The rights are written in the order Windows writes
           them back, so `sc.exe sdshow ssh-agent` shows the ACE exactly so.

## PLAN_win_finish.md:193 — the ACE `with_stop_ace` inserts
plan says: "Insert `(A;;LCRPWP;;;<SID>)` at the end of the DACL"
correct:   insert `(A;;CCLCRPWP;;;<SID>)`, for the reason given for line 177.

## PLAN_win_finish.md:199 — why the ACE holds more than stop
plan says: "`LC` and `RP` are in the ACE so that stop works for the user even
           outside the Interactive group. The backend opens the service with
           stop and query-status rights."
correct:   `CC`, `LC` and `RP` are in the ACE so that stop works for the user
           even outside the Interactive group. `sshepherd stop` first reads the
           status, which opens the service with query-status and query-config
           rights (`LC`, `CC`), then stops it on a handle opened with stop and
           query-status rights (`WP`, `LC`).

## PLAN_win_finish.md:444 — how `config` writes `~/.ssh/config`
plan says: "write `apply_to`'s result (`ConfigWrite` on failure)"
correct:   write it to `config.sshepherd-new` beside the file, flush it to
           disk, then rename it over the file, so a write that fails part way
           leaves the user's file as it was. When `~/.ssh/config` is a link,
           the file it points to is replaced, and the link stays. Any failure
           gives `ConfigWrite`, and the new file is removed.

## PLAN_win_finish.md:177 — when the stop change is already in place
plan says: "the service's DACL has an allow ACE for the user's SID whose rights
           include stop (D11)"
correct:   the allow ACEs for the user's SID together grant stop, query-status
           and query-config rights (`WP`, `LC`, `CC`), or generic all. `stop`
           reads the status before it stops the service, so stop rights alone
           don't let the user stop it outside the Interactive group. An ACE of
           the user's that grants `WP` without `CC`, such as
           `(A;;LCRPWP;;;<SID>)`, leaves the change to be made.

## PLAN_win_finish.md:187 — which ACEs count, and how their SIDs are compared
plan says: "It counts when its type is `A`, its SID equals the user's SID
           ignoring case, and its rights allow stop:"
correct:   the rights of every top-level ACE whose type is `A` and whose SID
           names the user are combined, as Windows combines them, and stop is
           allowed when the combined rights hold what the line 177 entry says.
           A SID names the user when it equals the user's SID ignoring case,
           or when `ConvertStringSidToSidW` reads it as that SID. Windows
           writes some SIDs back as SDDL aliases, such as `LA` for the
           built-in Administrator account and `SY` for `S-1-5-18`, so a text
           comparison alone never matches those accounts, and `setup` would
           add the ACE again on every run.

## PLAN_win_finish.md:188 — hex rights
plan says: "a hex mask, which allows stop when `SERVICE_STOP` (`0x20`) or
           `GENERIC_ALL` (`0x10000000`) is set"
correct:   a hex mask is combined with the rights of the user's other allow
           ACEs. It allows stop when the result holds `SERVICE_STOP`,
           `SERVICE_QUERY_STATUS` and `SERVICE_QUERY_CONFIG` (`0x25`
           together), or `GENERIC_ALL`.

## PLAN_win_finish.md:189 — rights written as codes
plan says: "They allow stop when one code is `WP` or `GA`."
correct:   the codes that count are `CC` (query config), `LC` (query status),
           `WP` (stop) and `GA` (generic all). They allow stop as the line 188
           entry says for a hex mask.

## PLAN_win_finish.md:314 — the signature of `dacl_allows_stop`
plan says: "`pub(crate) fn dacl_allows_stop(sddl: &str, account: &str) -> bool`"
correct:   `pub(crate) fn dacl_allows_stop(sddl: &str, account: &str,
           full_sid: impl Fn(&str) -> Option<String>) -> bool`. `full_sid`
           gives the `S-1-…` form of an ACE's SID, so the function stays pure
           and its tests can stand in for Windows. The backend passes
           `windows_setup::full_sid`, which is `canonical_account(sid).ok()`.

## PLAN_win_finish.md:360 — the hex rights test
plan says: "hex rights `0x20` and `0x10000000` allow stop, and `0x10` doesn't"
correct:   hex rights `0x25` and `0x10000000` allow stop, and `0x20` and
           `0x10` don't. Add tests that an ACE with `LCRPWP` doesn't allow
           stop, that `WP` in one ACE and `CCLC` in another together do, that
           an ACE naming the user by an alias does, and that `full_sid` turns
           `SY` into `S-1-5-18`.

## PLAN_win_finish.md:444 — the permissions of a file `config` replaces
plan says: "write `apply_to`'s result (`ConfigWrite` on failure)"
correct:   when `~/.ssh/config` already exists, `config.sshepherd-new` is given
           its DACL before the rename (`sshepherd_platform::copy_file_access`,
           which keeps the DACL protected when it was), so the rename never
           changes who may read or change the file. A new file made in the
           folder would otherwise take the folder's inherited entries, and
           the rename would put those in place of a DACL the user narrowed.
           The owner isn't copied, because setting another account as owner
           needs a privilege the user usually doesn't hold. A failure to read
           or set the DACL gives `ConfigWrite`, and the file is left as it
           was. A file that didn't exist inherits the folder's permissions,
           as D3 says.

## PLAN_win_finish.md:507 — the CLI's tests of `setup`, `sudo-env` and `Command::run`
plan says: "**`setup_command.rs`:** each D10 kind's words."
correct:   also test what decides `setup`'s list and the exit codes:
           - `change_lines(changes, invocation)` in `setup_command.rs` gives
             one ``will change: {change}`` or ``already in place: {change}``
             line per change, in order, and none for the elevated copy a
             relaunch started. `setup` prints what it returns.
           - `Cli::invocation`, in `cli.rs`, gives the `Invocation`, with
             `relaunched` set when `--attach-console` was given. `main` passes
             `cli.invocation()` to `Command::run`. A test parses a command
             line with and without `--attach-console`.
           - On Windows, `sudo_env_line(install, dry_run)` in `command.rs`
             gives ``sudo-env isn't needed here: an elevated process uses the
             same SSH agent`` for every combination of the two flags, and
             `sudo-env` prints it.
           - On Windows, against a fake backend that fails every call it
             isn't given an answer for, `Command::run` gives exit code 0 for
             `sudo-env` and for `setup` with every change in place, and
             `UnknownShell` for `env --shell ksh`.

## PLAN_win_finish.md:546 — the `16-config` tests
plan says: "5. after the tester changes the block's `IdentityAgent` line by
           hand, it updates the block in place"
correct:   a sixth test follows: on a `~/.ssh/config` whose access list gives
           only the user and SYSTEM full control and inherits nothing from the
           `.ssh` folder, `config` adds its block, the file's access list is
           the same afterwards, and `ssh -G sshepherd.invalid` still reads the
           file. Its setup doc is the next free setup number: the steps of the
           other config tests' setup, then one that narrows the test file with
           `icacls /inheritance:r /grant:r`. Its teardown is theirs.
