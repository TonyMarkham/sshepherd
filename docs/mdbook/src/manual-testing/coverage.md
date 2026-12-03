# Coverage

> [!PURPOSE]
>
> This page shows which of `sshepherd`'s code the manual tests reach, worked out by reading the code and the test pages.
>
> Nothing was instrumented or run, so it counts functions and branches, not lines.

> [!IMPORTANT]
>
> Audited at commit `0eeebac`, on 2026-12-02.
>
> Sections 00 to 13 count as run, each step as written and printing its expected result.
>
> Section 14 and [05. Start Warns When ssh Uses Another Agent](03-start-and-stop/05-start-warns-when-ssh-uses-another-agent.md), which its page says to skip, count as not run.
>
> A change to the code or the tests can make this page wrong: audit again after either.

> [!NOTE]
>
> A test reference such as `08/06` means feature 08, test 06.
>
> † marks code reached only by a step whose expected result is still unverified: `08/09`, `08/11`, `09/02`, `10/04` and `11/01` to `11/04`.
>
> If one of those steps did not print its expected result, the code it marks is not reached.
>
> ✅ means reached, ❌ not reached, and ~ almost certainly reached, depending on timing.

## Scope

- Only the Windows build is counted: `linux_backend.rs`, `macos_backend.rs`, `unsupported_elevation.rs` and every `cfg(unix)` or `cfg(not(windows))` branch are not compiled on Windows.
- `tests/` modules, `#[derive]` output and clap's generated code are left out.
- Your own `.ssh` folder and `~/.ssh/config` can reach code no test aims at, such as a `.pub` with no private key or an `IdentityAgent` line; only what the tests set up is counted.

## Summary

| Crate | Functions entered | Error variants reached |
| --- | --- | --- |
| `cli` | 71 / 88 (81%) | 17 / 35 `cli::Error` variants shown |
| `core` | 41 / 53 (77%) | 3 / 13 `core::Error` variants built, 1 shown |
| `platform` | 43 / 65 (66%) | 2 / 14 `platform::Error` constructors |
| **Total** | **155 / 206 (75%)** | |

Every command and every `keys` command is reached. Most of what is not falls into the four kinds under [Gaps By Kind](#gaps-by-kind).

## crates/cli

### main.rs: 3 / 3

- `main`: parse Ok ✅, parse Err ✅ (`02/03`, `02/04`, `10/05`, `10/06`), run Err ✅.
- `parse_failure`: errors ✅, `--help` ✅ (`02/01`), `--version` ✅ (`02/02`).
- `run`: `--attach-console` ✅ (every elevated copy), relaunch when not elevated ✅, carry on when elevated ✅ (`13/05`).

### commands/command.rs: 11 / 11

| Function | Reached | Not reached |
| --- | --- | --- |
| `status` | status line ✅, next step ✅ or none ✅ | `backend.status()` error ❌ |
| `show_agents` | no agent used ✅ (`03/02`, `04/02`, `04/04`), `ssh uses:` ✅ | `also found:` lines ❌, `warning: ssh uses …` ❌ |
| `agent_name` | the Windows service ✅ | 1Password, Bitwarden, Pageant, Git for Windows ❌ (Section 14); gpg-agent, GNOME Keyring ❌ (never found on Windows); unknown program ❌ |
| `next_step` | running ✅, disabled ✅ (`04/02`), stopped ✅ (`03/02`) | not installed ❌ |
| `start` | already running ✅ (`03/01`), disabled ✅ (`12/02`), started ✅ (`03/04`, `08/13`, `10/07`) | not installed ❌, backend error ❌ |
| `stop` | already stopped ✅ (`03/03`), stopped ✅, needs elevation ✅ (`13/01`) | other errors ❌ |
| `enable` | already enabled ✅ (`04/05`), enabled ✅ (`04/04`) | backend error, such as `enable` without `--elevate` on a disabled agent ❌ |
| `disable` | already disabled ✅ (`04/03`), disabled ✅ (`04/01`), "keeps running" note ✅ | message for a stopped agent ❌ (every setup in 00 to 13 disables before it stops), backend error ❌ |
| `autostart` | disabled ✅ (`05/05`, `12/02`), already on ✅ (`05/04`), already off ✅ (`05/02`), on ✅ (`05/03`), off ✅ (`05/01`) | backend error ❌ |
| `installed` | installed ✅ | not installed ❌ |

### commands/keys_command.rs: 17 / 17

| Function | Reached | Not reached |
| --- | --- | --- |
| `add` | agent not running ✅ (`12/01`, `12/02`), named key ✅, standard keys ✅ (`08/09`†, `08/10`) | none |
| `standard_keys` | found ✅ (`08/09`†), none found ✅ (`08/10`) | home folder unknown ❌ |
| `add_key` | already held ✅ (`08/02`, `08/09`†), held key reported before the terminal check ✅ (`08/02`), no terminal ✅ (`08/12`), added ✅, `ssh-add` failed ✅ (`08/06`), damaged `.pub` ✅ (`08/11`†) | `ssh-add` missing or not started ❌, a key with no `.pub` ❌, added key not found in the agent ❌ |
| `public_fingerprint` | `.pub` read ✅, read error ✅ (`08/11`†) | no `.pub` ❌, existence check error ❌ |
| `remove` | agent not running ✅, `--all` ✅ (`10/08`, `10/09`), by fingerprint ✅ (`10/01`), by file ✅ (`10/03`, `10/07`), damaged `.pub` ✅ (`10/04`†), key not held ✅ (`10/02`) | none |
| `make_key` | `.pub` name ✅ (`07/09`), file exists ✅ (`07/08`), no terminal ✅ (`07/10`), each `--type` ✅, empty comment ✅ (`07/04`), comment ✅ | `ssh-keygen` failing, such as Ctrl+C at its prompt ❌ |
| `add_new` | agent not running ✅, no terminal ✅ (`09/03`), made and added ✅ (`09/01`), made but not added ✅ (`09/02`†) | none |
| `lock` | agent not running ✅, no terminal ✅ (`11/05`), empty ✅ (`11/02`†), differing ✅ (`11/03`†), unsupported ✅ (`11/01`†) | locked ❌, refused ❌, other error ❌ |
| `unlock` | agent not running ✅, no terminal ✅ (`11/05`), unsupported ✅ (`11/04`†) | unlocked ❌, refused ❌, other error ❌ |
| `list` | rows ✅, damaged `.pub` ✅ (`06/02`), stopped or disabled note ✅ (`06/04`, `06/05`), may-be-locked note ✅ (`06/02`, `06/03`), no note ✅ (`06/01`) | `no keys in the SSH agent, and no public key files in …` ❌, home folder unknown ❌, key folder unreadable ❌ |
| `running_endpoint` | running ✅, disabled ✅, stopped ✅ | not installed ❌, starting or stopping ❌ |

`is_file`, `is_closed_without_reply`, `require_terminal`, `running_client` and `agent_keys` are entered too; each misses only an I/O error or a failure from a running agent.

### Other cli files

| File | Functions | Not reached |
| --- | --- | --- |
| commands/key_argument.rs | 3 / 3 | home folder unknown; key folder unreadable; a path that is a folder, not a file; other metadata error |
| commands/key_row.rs | 2 / 2 | a `.pub` with no private key beside it; an agent key of unknown type; a row with an empty comment (`07/04` makes one but never lists it) |
| commands/new_key_path.rs | 6 / 6 | no name, so the `id_ed25519` default; only the `.pub` exists; making a missing `.ssh` folder; home folder unknown; I/O errors |
| commands/passphrase.rs | 5 / 6 | terminal read error; `Debug` output |
| commands/key_type_argument.rs, autostart_state.rs | all | none |
| elevation/windows_elevation.rs | 3 / 3 | declined ✅ (`13/03`); every other launch, wait, token and console-attach error ❌; exit code over 255 ❌ |
| elevation/command_line.rs | 3 / 4 | quoting an argument with a space, a `"` or nothing in it ❌: no elevated command in the tests has one |
| error/mod.rs | 17 / 32 | see below |

Error variants never shown: `Backend`, `AgentNotInstalled`, `StartStalled`, `StopStalled`, `LockRefused`, `UnlockRefused`, `PassphraseRead`, `KeyFolderUnknown`, `KeyPathCheck`, `KeyFolderCreate`, `HomeUnknown`, `ElevationCheck`, `CurrentExe`, `CurrentDir`, `ElevationLaunch`, `ElevationNoProcess`, `ElevationWait`, `ConsoleAttach`. `NeedsElevation` is shown for `stop` only.

## crates/core

| File | Functions | Not reached |
| --- | --- | --- |
| agent/agent_state.rs | 1 / 1 | `starting`, `stopping` |
| agent/agent_status.rs | 1 / 1 | `not installed` |
| agent/detected_agent.rs, endpoint.rs, startup_type.rs | all | a Unix socket endpoint (Section 14) |
| keys/agent_key.rs | 2 / 2 | unknown type; an empty comment |
| keys/key_file_scan.rs | 2 / 2 | a missing key folder; read errors |
| keys/key_fingerprint.rs | 3 / 4 | `as_str`, which only the unit tests call |
| keys/key_type.rs | 2 / 2 | none |
| keys/public_key_file.rs | 4 / 4 | `.pub` read error; an empty or one-field `.pub` (the tests' damaged files all fail at the key data) |
| protocol/agent_client.rs | 13 / 14 | refused, unexpected, short or oversized replies; send errors; connect errors |
| protocol/wire_reader.rs | 4 / 4 | every short-data return |
| error/mod.rs | 3 / 13 | only `KeyFileMalformed` is shown |

## crates/platform

| File | Functions | Not reached |
| --- | --- | --- |
| backend/windows_backend.rs | 20 / 22 | not installed; every service manager, open, query, start, stop and configure error; stalls; starting, stopping and paused states; access denied for enable, disable and autostart (only `stop` is tested without `--elevate`) |
| backend/windows_detection.rs | 11 / 18 | every agent besides the Windows service; `SSH_AUTH_SOCK` and `IdentityAgent` values; a busy pipe |
| openssh/ssh_add.rs, ssh_keygen.rs | all | none |
| openssh/system_program.rs | 3 / 4 | `SystemRoot` unset; a missing program; a program that fails to start |
| error/mod.rs | 2 / 14 | all but access denied and a failed `ssh-add` |

`wait_while_pending` and `poll_interval` are marked ~: the first check after a start or stop almost always finds the service still pending.

## Gaps By Kind

### Section 14 reaches

- The `also found:` lines, the `warning: ssh uses …` line, and the names 1Password, Bitwarden, Pageant and Git for Windows.
- `SSH_AUTH_SOCK` and `IdentityAgent` values, Pageant's pipe, Git for Windows' socket files, and naming the program behind a pipe.
- `disable` on a stopped agent.

Even with Section 14, no test has a non-service `ssh-agent.exe` serving a pipe, an unknown program serving one, or an `IdentityAgent` that starts with `$` or `~`.

### A manual test could reach, but none does

- `keys list` with no key files and an empty agent, and with no `.ssh` folder.
- `keys list` with a key that has an empty comment, and with a `.pub` that has no private key.
- `keys add` of a key with no `.pub`, and of a folder.
- `keys generate` with no name, into a missing `.ssh` folder, and where only the `.pub` exists.
- `ssh-keygen` stopping with a failure.
- `enable`, `disable` and `autostart on` or `off` without `--elevate` when they would change something.
- `--elevate` with an argument that needs quoting.
- `SystemRoot` unset.
- The agent not installed.

### Only OS or agent failures reach

- Service manager errors, stalled starts and stops, and the starting, stopping and paused states.
- Malformed, short, oversized or refused agent replies, and send or connect errors.
- A busy pipe.
- Every elevation and console-attach error.
- Terminal and file-system I/O errors.

### The Windows agent never reaches

- `keys lock` and `keys unlock` succeeding or being refused: the Windows agent closes the connection instead of answering.

> [!NEXT]
>
> [Manual Testing](README.md)
