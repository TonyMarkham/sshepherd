# Finish the Windows tooling

## Objective

Build every Windows feature that [PLAN.md](PLAN.md) defines and [PLAN_win.md](PLAN_win.md) lists as not built, apart from bridge mode. Close the two gaps in `start`. Add the manual tests and the platform README that go with them.

When this plan is done, on Windows:

- `start` waits until the agent's pipe accepts connections, and says how to fix it when `ssh` won't find the agent.
- `setup`, `config`, `env` and `sudo-env` exist and meet their definitions in PLAN.md, as this plan's decisions apply them to Windows.
- The manual-testing section covers each of them, and the `start` test that was marked "Not testable yet" can be run.
- `README_win.md` exists.
- PLAN.md and PLAN_win.md say all of this.

## Approval

The user has approved this plan in full:
- every edit it lists
- every decision in its **Decisions** section, D1 to D13
- the changes Stage 5 makes to PLAN_win.md and PLAN.md

That approval is the yes AGENTS.md asks for before each edit. Make every edit this plan lists without stopping to show it or to wait for a yes. The same holds for every correction made afterwards to bring the work in line with this plan.

AGENTS.md's other rules still hold:
- read a whole file before changing it
- never use a multiple-choice question dialog
- report exactly what was checked and how, and what wasn't

## Reference docs

Read each of these in full before the first edit:

- `AGENTS.md`
- `PLAN.md`: the rules for every feature, and the definitions of `start`, `setup`, `config`, `env`, `sudo-env` and Platform READMEs
- `PLAN_win.md`
- `.claude/skills/rust-standards/SKILL.md`
- `.claude/skills/mdbook-manual-tests/SKILL.md` and `.claude/skills/mdbook-manual-tests/reference/conventions.md`, and the `SKILL.md` of each mdbook skill they name

`.claude/` is gitignored, so the run copies the repository's whole `.claude/` folder into the worktree before the work starts. Every skill named above is therefore in the worktree, at the path given.

PLAN.md's definitions are the requirement. Where this plan's **Decisions** section differs from PLAN_win.md, this plan is correct, and Stage 5 updates PLAN_win.md to match.

## Rules this plan holds to

These come from PLAN.md's "Rules for every feature" and the repository's conventions. Every item below meets them.

- Results go to standard output. Errors, warnings, notes and prompts go to standard error.
- Every message is one line, starts in lower case and has no full stop.
- Errors end with their code location, as every existing error in `crates/cli/src/error/mod.rs` does: a `#[track_caller]` constructor records it.
- Exit 0 when the requested result holds, including when nothing needed changing. Exit 1 on any error.
- Admin only where Windows demands it, and only with `--elevate`. An already elevated process does the work without `--elevate`, as `stop` does today.
- Every feature that writes a system or config file shows the change first, and offers `--dry-run`.
- Running an elevated change again changes nothing.
- Code follows the `rust-standards` skill and PLAN.md's "Conventions and development":
  - one type per file
  - `mod.rs` holds only docs, `mod` declarations and re-exports
  - `pub(crate)` by default
  - named constants with doc comments instead of bare literals
  - no `as` casts
  - Forksmith-style errors
  - no `unwrap`, `expect` or `panic`
- Tests live in each crate's `src/tests/`, named `given_<setup>_when_<action>_then_<expectation>`, with `// given`, `// when` and `// then` sections.

## Decisions

These settle what PLAN.md and PLAN_win.md leave open or get wrong for Windows.

### D1. `IdentityAgent` names the pipe with forward slashes

`ssh_config` treats a backslash as an escape, so a backslash pipe path loses its first backslash. Forward slashes survive, and the agent answers on them. Checked on this machine with OpenSSH_for_Windows_9.5p2, against a throwaway config file given with `-F`:

```text
IdentityAgent \\.\pipe\openssh-ssh-agent   ->  ssh -G prints: identityagent \.\pipe\openssh-ssh-agent
IdentityAgent //./pipe/openssh-ssh-agent   ->  ssh -G prints: identityagent //./pipe/openssh-ssh-agent
SSH_AUTH_SOCK=//./pipe/openssh-ssh-agent   ->  ssh-add -l prints: The agent has no identities.
```

So the managed block in `~/.ssh/config` names `//./pipe/openssh-ssh-agent`. `windows_detection::endpoint_for` and `same_endpoint` already treat that path as the native pipe.

### D2. `config` writes a block only when `ssh` won't find the agent

PLAN_win.md says `config` on Windows always prints "nothing to add". That's wrong whenever `SSH_AUTH_SOCK` or an `IdentityAgent` line points `ssh` somewhere else. That's exactly when `start`'s note sends the user to `sshepherd config`, so the note would lead nowhere.

`config` follows PLAN.md's general definition instead:

- When `ssh` already finds the agent, it says so and writes nothing.
- Otherwise it writes a managed block holding `IdentityAgent //./pipe/openssh-ssh-agent`.

`IdentityAgent` takes precedence over `SSH_AUTH_SOCK`, so the block fixes both causes.

### D3. The managed block goes at the top of the file, with no `Host` line

`ssh` uses the first value it finds for each setting, so a block lower down would lose to an earlier `IdentityAgent`. Lines before the first `Host` or `Match` apply to every host, so the block needs no `Host` line, and it doesn't change how the user's own lines are grouped.

The block is exactly these three lines:

```text
# sshepherd: start of managed block
IdentityAgent //./pipe/openssh-ssh-agent
# sshepherd: end of managed block
```

- **The file has no block:** add the block and one empty line before the existing contents.
- **The file has a block:** replace everything from the start marker to the end marker, markers included. Its position doesn't change.
- **Line endings:** use the file's own (`\r\n` when the file has any, otherwise `\n`). A new file uses `\n`.
- **A start marker with no end marker after it:** fail with ``the sshepherd block in {file} has no end marker; remove its start marker, then run `sshepherd config` again``. Write nothing.
- **A new file:** goes in `%USERPROFILE%\.ssh`, made if it's missing. It inherits that folder's permissions, which give only the user, SYSTEM and Administrators access. sshepherd doesn't change them.

### D4. `ssh` finds the agent when the place it looks is the native pipe

This uses the rule `windows_detection::ssh_endpoint` already implements:

1. `IdentityAgent`, as `ssh -G` prints it
2. then `SSH_AUTH_SOCK`
3. then the fixed pipe

`ssh` finds the agent when the result is `same_endpoint` as `\\.\pipe\openssh-ssh-agent`. This doesn't depend on whether the agent is running, so `config` works on a stopped agent.

### D5. `start`'s note is printed after both of its results

The note follows ``the SSH agent is already running at {endpoint}`` as well as ``started the SSH agent at {endpoint}``, because `ssh` misses a running agent either way.

A failure to work out where `ssh` looks prints no note, and doesn't fail `start`.

### D6. `start` waits for the pipe

After the service reports Running, `start` opens `\\.\pipe\openssh-ssh-agent`, as `pipe_agent` does:

- Any result other than "not found" means the pipe is served. A busy pipe counts as served.
- "Not found" is retried every 100 milliseconds for up to 5 seconds.
- If the pipe never appears, `start` fails with `ServiceStalled { operation: Start }`. The CLI already shows that as ``the SSH agent stopped making progress while starting``.

### D7. `env` sets `SSH_AUTH_SOCK` only when it points somewhere else

PLAN_win.md says `env` on Windows always prints "nothing to set". That leaves a shell whose `SSH_AUTH_SOCK` names another agent unfixable, which is what `env` is for.

- **Git Bash:** when `MSYSTEM` is set and not empty, the shell is Git Bash. Git Bash's own `ssh` can't use the pipe at all, and anything exported there changes what its `ssh` uses, so `env` prints no code there. On standard error it prints:
  - ``nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK``, only when `SSH_AUTH_SOCK` is unset, empty, or `same_endpoint` as the native pipe. When it names another agent, such as one the user started with Git's `ssh-agent`, that line would be untrue, so it's left out
  - then, always, ``note: Git Bash's own ssh can't use the Windows SSH agent``
- **Anywhere else, `SSH_AUTH_SOCK` unset, empty, or `same_endpoint` as the native pipe:** print ``nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK`` on standard error, and nothing on standard output.
- **Otherwise:** print one line of shell code that sets `SSH_AUTH_SOCK` to `\\.\pipe\openssh-ssh-agent`, and nothing else, on standard output:

  | Shell | Line |
  |---|---|
  | `powershell` | `$env:SSH_AUTH_SOCK = '\\.\pipe\openssh-ssh-agent'` |
  | `bash`, `zsh` | `export SSH_AUTH_SOCK='\\.\pipe\openssh-ssh-agent'` |
  | `fish` | `set -gx SSH_AUTH_SOCK '\\\\.\\pipe\\openssh-ssh-agent'` (fish reads `\\` inside single quotes as one backslash) |

- **The shell:** `--shell` names it. It's one of `bash`, `zsh`, `fish` or `powershell`, matched exactly. Without `--shell`, the shell is `bash` in Git Bash and `powershell` otherwise.
- **An unknown `--shell`:** fails with ``unknown shell {name}; give --shell bash, zsh, fish or powershell``. `--shell` is a plain string rather than a clap `ValueEnum`, so this message is sshepherd's own, not clap's.
- **`--start`:** starts the agent first, as `start` does, with every line `start` would print sent to standard error. If that fails, `env` exits 1 with nothing on standard output.

### D8. `setup` passes the user's SID to its elevated copy

UAC can elevate a standard user as a different administrator account, so the elevated copy's own SID may not be the user's.

1. The copy that isn't elevated reads its own user SID and lists the changes for it.
2. It relaunches with a hidden `--account <SID>` argument.
3. The elevated copy works for that SID.

The SID is checked with `ConvertStringSidToSidW`, and the ACE is built from the SID that call returns, written back as a string. A malformed `--account` can't inject SDDL.

### D9. `setup` lists its changes once

The copy that isn't elevated prints the `will change:` and `already in place:` lines, then relaunches. The elevated copy has the hidden `--attach-console` flag, so it prints only its `changed:` lines and any error.

A process that's already elevated, run without `--elevate`, lists the changes and makes them itself.

When every change is already in place, `setup` doesn't elevate, and exits 0.

### D10. `setup`'s three changes, in this order

| `{change}` | In place when | Made by |
|---|---|---|
| `enable the SSH agent` | the start type isn't Disabled | `WindowsBackend::enable` |
| `start the SSH agent at boot` | the start type is Automatic | `WindowsBackend::set_autostart(true)`. "Already in place" follows the start type read before any change, so it can say `will change` while the first change is still to come |
| `let you stop the SSH agent without administrator rights` | the service's DACL has an allow ACE for the user's SID whose rights include stop (D11) | adding the ACE `(A;;LCRPWP;;;<SID>)` to the DACL |

### D11. Reading and changing the service's DACL

**Reading:**
- Open the service with `READ_CONTROL`. Interactive users have it under the default SDDL, so listing needs no admin.
- Call `QueryServiceObjectSecurity` with `DACL_SECURITY_INFORMATION` only, so no SACL privilege is needed. Convert the result with `ConvertSecurityDescriptorToStringSecurityDescriptorW` at `SDDL_REVISION_1`.

**Whether stop is allowed:**
- Look at each top-level `(…)` ACE in the DACL part.
- It counts when its type is `A`, its SID equals the user's SID ignoring case, and its rights allow stop:
  - When the rights start with `0x`, they're a hex mask, which allows stop when `SERVICE_STOP` (`0x20`) or `GENERIC_ALL` (`0x10000000`) is set.
  - Otherwise they're split into two-letter codes. They allow stop when one code is `WP` or `GA`.
- Never use a substring search on the rights: they're split into codes first.

**Adding the ACE:**
- Insert `(A;;LCRPWP;;;<SID>)` at the end of the DACL: before a top-level `S:` if the string has one, otherwise at its end.
- Convert the result back with `ConvertStringSecurityDescriptorToSecurityDescriptorW`.
- Write it with `SetServiceObjectSecurity(DACL_SECURITY_INFORMATION)`, on a handle opened with `WRITE_DAC`.

Checked on this machine, from a terminal that wasn't elevated (Medium integrity): `sc.exe sdshow ssh-agent` read the DACL. The default descriptor with `(A;;LCRPWP;;;<this user's SID>)` appended parsed as a security descriptor with 6 ACEs, and it wrote back with the new ACE last.

`LC` and `RP` are in the ACE so that stop works for the user even outside the Interactive group. The backend opens the service with stop and query-status rights.

**Freeing:** every buffer Windows allocates (`LocalFree`) is freed through an owned wrapper, on every path.

**Access flags:** use `ServiceAccess::READ_CONTROL` and `ServiceAccess::WRITE_DAC`, which `windows-service` 0.8 defines in `src/service.rs`.

### D12. Commands not built on other platforms

`setup`, `config`, `env` and `sudo-env` exist on every platform, so `--help` is the same everywhere. Off Windows each one fails with ``{command} is not built for this operating system yet``, until the Linux and macOS plans build it. `just check-cross` must still pass.

### D13. Not in scope

- **Bridge mode.** PLAN.md calls it design B, "later and optional", and its commands, messages and exit codes are "not defined yet".
- **`status` when nothing answers where `ssh` looks.** PLAN.md gives no wording, and PLAN_win.md records that. It needs a wording from the user first.
- **The live "Progress" runs in PLAN_win.md.** They change this machine's service and keys, so a person runs them, through the manual-testing pages.
- **Continuous integration.** PLAN.md and PLAN_win.md list it, but it isn't part of the Windows tooling. Nothing here adds a workflow, and PLAN_win.md's CI row stays as it is.
- **`docs/mdbook/src/manual-testing/coverage.md`.** It's audited by hand at a stated commit, and says to audit again after a change.

## Stage 1: `crates/core`

### 1.1 Setup changes

**`crates/core/src/agent/setup_change_kind.rs`** (new):
- `#[non_exhaustive] pub enum SetupChangeKind` with `EnableAgent`, `StartAtBoot`, and `AllowStop { account: String }`.
- `account` is the account the change is for, as the OS names it: a SID string on Windows.
- Derives `Debug, Clone, PartialEq, Eq`.

**`crates/core/src/agent/setup_change.rs`** (new):
- `#[non_exhaustive] pub struct SetupChange { pub kind: SetupChangeKind, pub in_place: bool }`.
- `#[must_use] pub const fn new(kind: SetupChangeKind, in_place: bool) -> Self` builds one.

**Re-exports:** add both to `crates/core/src/agent/mod.rs` and to the `pub use` in `crates/core/src/lib.rs`.

### 1.2 The backend trait

**`crates/core/src/agent/agent_backend.rs`:** add these methods, each documented the way the existing ones are:

```rust
/// Whether `ssh`, given its configuration and environment, looks for its
/// agent where the native agent serves. True whether or not that agent is
/// running.
fn ssh_finds_agent(&self) -> Result<bool, Self::Error>;

/// The changes `setup` makes for `account`, each saying whether it is
/// already in place, in the order they are made. `None` means the account
/// running sshepherd.
fn setup_changes(&self, account: Option<&str>) -> Result<Vec<SetupChange>, Self::Error>;

/// Makes one change from `setup_changes`. Making a change that is already
/// in place changes nothing.
fn make_setup_change(&self, change: &SetupChangeKind) -> Result<(), Self::Error>;
```

Each gets an `# Errors` section.

### 1.3 The managed block in `~/.ssh/config`

**`crates/core/src/ssh_config/managed_block.rs`** (new, with a `crates/core/src/ssh_config/mod.rs` of docs, `mod` and re-export only):

- `pub struct ManagedBlock` holds the block's inner lines.
- The two marker lines are named constants, worded as in D3.
- Methods, each pure, with no file access:
  - `pub fn new(lines: Vec<String>) -> Self`
  - `pub fn lines(&self) -> impl Iterator<Item = &str>`: every line of the block, markers included, for showing it.
  - `pub fn find(&self, text: &str) -> Result<Option<Vec<String>>, CoreError>`: the block's lines in `text`, markers included, each without its line ending. `Ok(None)` when there's no start marker. `CoreError::ManagedBlockUnterminated` when there's a start marker and no end marker after it.
  - `pub fn matches(&self, found: &[String]) -> bool`: whether `found`, from `find`, holds exactly this block's lines. Line endings play no part, so a `\r\n` file whose block is current counts as current.
  - `pub fn apply_to(&self, text: &str) -> Result<String, CoreError>`: `text` with the block added or replaced as D3 says, in `text`'s line endings.
- A marker matches only as a whole line, ignoring the line ending and spaces at either end.

**`crates/core/src/error/mod.rs`:** add `ManagedBlockUnterminated { location }`, worded ``the sshepherd block has no end marker`` (the CLI adds the file and the fix), with its `#[track_caller]` constructor.

**Re-exports:** `crates/core/src/lib.rs` adds `mod ssh_config;` and re-exports `ManagedBlock`.

### 1.4 Tests

**`crates/core/src/tests/managed_block.rs`** (new, added to `crates/core/src/tests/mod.rs`). One test each:

- an empty text gets the block and nothing else, ending with a line ending
- a text with no block gets the block, one empty line, then the text unchanged
- a text whose block differs gets only the block replaced, in the same place, and the lines before and after it unchanged
- a text whose block is current is unchanged
- a `\r\n` text gets `\r\n` in the block it adds or replaces
- a start marker with no end marker gives `ManagedBlockUnterminated` from both `find` and `apply_to`
- `find` returns the block's lines when there is one, and `None` when there isn't
- `matches` is true for the current block found in a `\r\n` text, and false for a block whose `IdentityAgent` line differs

## Stage 2: `crates/platform`

### 2.1 Operations

**`crates/platform/src/operation.rs`:**
- Add `FindSshAgent`, shown as `finding where ssh looks`.
- Add `Setup`, shown as `setup`. The CLI's needs-admin message then reads ``setup needs administrator rights; run it again with --elevate``.

### 2.2 Errors

**`crates/platform/src/error/mod.rs`:** add these variants, each with a `#[cfg(windows)]` `#[track_caller]` constructor:

| Variant | Message |
|---|---|
| `AccountUnknown { source: io::Error }` | ``could not read which account is running sshepherd: {source}`` |
| `AccountInvalid { account: String }` | ``{account} is not a Windows account SID`` |
| `SecurityRead { service, source: io::Error }` | ``failed to read who may control the `{service}` service: {source}`` |
| `SecurityWrite { service, source: io::Error }` | ``failed to change who may control the `{service}` service: {source}`` |

Access denied while reading or writing the DACL gives the existing `AccessDenied { operation: Operation::Setup, .. }`.

### 2.3 Windows setup

**`crates/platform/src/backend/windows_setup.rs`** (new, `#[cfg(windows)]` in `backend/mod.rs`):

- `pub(crate) fn current_account() -> PlatformResult<String>`: the process token's user SID (`GetTokenInformation(TokenUser)`), as `ConvertSidToStringSidW` writes it.
- `pub(crate) fn canonical_account(account: &str) -> PlatformResult<String>`: the SID parsed with `ConvertStringSidToSidW` and written back with `ConvertSidToStringSidW`, or `AccountInvalid`.
- `pub(crate) fn service_dacl(service: &Service) -> PlatformResult<String>` and `pub(crate) fn set_service_dacl(service: &Service, sddl: &str) -> PlatformResult<()>`, as D11 says.
- Pure, and unit tested:
  - `pub(crate) fn dacl_allows_stop(sddl: &str, account: &str) -> bool`
  - `pub(crate) fn with_stop_ace(sddl: &str, account: &str) -> String`
- The Windows-allocated buffers are freed by an owned wrapper type in its own file: `backend/local_memory.rs`.

**`Cargo.toml` (workspace):** add `"Win32_Security_Authorization"` to the `windows-sys` features. `Cargo.lock` doesn't record features, so it doesn't change. If `cargo` rewrites it anyway, keep what `cargo` wrote.

### 2.4 The Windows backend

**`crates/platform/src/backend/windows_backend.rs`:**

- **`start`:** after `wait_while_pending` reports Running, wait for the pipe as D6 says, with named constants for the 100 ms interval and the 5 s limit.
- **`ssh_finds_agent`:** D4, using `windows_detection::ssh_endpoint`, `identity_agent` (made `pub(crate)`) and `same_endpoint`. It never returns an error on Windows.
- **`setup_changes(account)`:**
  - The account is `canonical_account(account)` when one is given, and `current_account()` otherwise.
  - Open the service with `QUERY_CONFIG | READ_CONTROL`, and read the start type and the DACL.
  - Return the three changes of D10 in order, with `in_place` set from those two readings.
  - A missing service gives `ServiceMissing`.
- **`make_setup_change`:**
  - `EnableAgent` calls `self.enable()`.
  - `StartAtBoot` calls `self.set_autostart(true)`.
  - `AllowStop { account }`:
    - opens the service with `READ_CONTROL | WRITE_DAC`, reads the DACL, and returns at once when `dacl_allows_stop` is already true
    - otherwise writes `with_stop_ace`, using the canonical SID
  - Any other kind gives `NotImplemented { operation: Setup }`, because `SetupChangeKind` is non-exhaustive.
- **`IDENTITY_AGENT_PATH`:** add `pub const IDENTITY_AGENT_PATH: &str = "//./pipe/openssh-ssh-agent";`, documented with D1's reason. Export it from `crates/platform/src/lib.rs` beside `INSTALL_HINT`.
- **`is_native_pipe`:** add `pub fn is_native_pipe(path: &Path) -> bool` in `windows_detection.rs`: whether `endpoint_for(path)` is `same_endpoint` as the native pipe. Export it from `crates/platform/src/lib.rs` beside `INSTALL_HINT`. The CLI's `env` needs this comparison, and `same_endpoint` is `pub(crate)`, so the CLI can't call it directly. `ssh_finds_agent` uses it too.

### 2.5 Linux and macOS backends

**`crates/platform/src/backend/linux_backend.rs` and `macos_backend.rs`:** the three new trait methods return `NotImplemented`:
- `FindSshAgent` for `ssh_finds_agent`
- `Setup` for `setup_changes` and `make_setup_change`

### 2.6 Tests

**`crates/platform/src/tests/windows_setup.rs`** (new, `#[cfg(windows)]` in `tests/mod.rs`). The fixture is this machine's default descriptor:

```text
D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)(A;;RP;;;AU)
```

Tests:
- the default descriptor doesn't allow stop for a user SID such as `S-1-5-21-1-2-3-1001`
- after `with_stop_ace` it does, and the ACE is the last one in the DACL
- `with_stop_ace` puts the ACE before a top-level `S:` part when there is one
- an ACE for the SID whose rights are `LCRP` doesn't allow stop
- hex rights `0x20` and `0x10000000` allow stop, and `0x10` doesn't
- `GA` allows stop
- a deny ACE (`D;`) with `WP` doesn't allow stop
- SIDs are compared ignoring case
- rights of `LCSWRPLO`, split into codes, don't allow stop
- `canonical_account` rejects `not-a-sid`, and returns a valid SID unchanged

**`crates/platform/src/tests/windows_detection.rs`:** add tests that `is_native_pipe` is true for `\\.\pipe\openssh-ssh-agent`, `//./pipe/openssh-ssh-agent` and `\\.\PIPE\OpenSSH-SSH-Agent`, and false for `\\.\pipe\pageant.x` and `C:\Users\x\agent.sock`. Test this helper rather than `ssh_finds_agent`, because that method reads this machine's environment.

## Stage 3: `crates/cli`

### 3.1 Errors

**`crates/cli/src/error/mod.rs`:** add these variants, each with its `#[track_caller]` constructor:

| Variant | Message |
|---|---|
| `ConfigRead { path, source }` | ``failed to read {file}: {reason}`` |
| `ConfigWrite { path, source }` | ``failed to write {file}: {reason}`` |
| `ConfigBlockUnterminated { path }` | ``the sshepherd block in {file} has no end marker; remove its start marker, then run `sshepherd config` again`` |
| `UnknownShell { name: String }` | ``unknown shell {name}; give --shell bash, zsh, fish or powershell`` |
| `SetupStopped { change: &'static str, reason: String }` | ``setup stopped at {change}: {reason}`` |
| `NotBuiltHere { command: &'static str }`, `#[cfg(not(windows))]` | ``{command} is not built for this operating system yet`` |

Paths print plainly, with `.display()`, as the existing path errors do. Each error, like every other, ends with its `{location}`.

`From<PlatformError>` already turns `AccessDenied` into `NeedsElevation`, which shows ``setup needs administrator rights; run it again with --elevate`` for `Operation::Setup`. Building the error by hand uses `NeedsElevation { operation: Operation::Setup }`.

### 3.2 Exit codes and elevation

- **`Command::run`** returns `CliResult<ExitCode>`. Every existing arm maps `()` to `ExitCode::SUCCESS`, and `setup` returns the elevated copy's code when it relaunches.
- **`Command::run`** takes the invocation as a second argument: `pub(crate) struct Invocation { pub(crate) elevate: bool, pub(crate) relaunched: bool }`, in its own file `commands/invocation.rs`. `relaunched` is `cli.attach_console.is_some()`.
- **`main.rs`'s `run`** relaunches before running the command only when `cli.elevate && !matches!(cli.command, Command::Setup(_)) && !is_elevated()?`. `setup` does its own relaunch (D9).
- **`relaunch_elevated`** takes `extra: &[OsString]`, appended after the user's arguments and before `--attach-console`, in both `windows_elevation.rs` and `unsupported_elevation.rs`. Every existing caller passes `&[]`.

### 3.3 `start`

**`crates/cli/src/commands/command.rs`:**
- After printing either line, print ``note: ssh won't find this agent yet; run `sshepherd config` `` on standard error when `backend.ssh_finds_agent()` is `Ok(false)` (D5). The text is a named constant.
- Move the part that starts the agent and words its line into a function that returns the line instead of printing it, so `env --start` can send it to standard error.

### 3.4 `setup`

**`crates/cli/src/commands/setup_arguments.rs`** (new):
- `--dry-run`
- the hidden `--account <SID>`

**`crates/cli/src/commands/setup_command.rs`** (new), `pub(crate) fn setup<B>(backend: &B, arguments: &SetupArguments, invocation: &Invocation) -> CliResult<ExitCode>`, on Windows. The steps:

1. Read `backend.setup_changes(arguments.account.as_deref())`. **When `invocation.relaunched`,** go straight to step 6, printing no list.
2. Print one line per change: ``will change: {change}`` or ``already in place: {change}``.
3. **Every change in place:** exit 0.
4. **`--dry-run`:** print ``nothing changed, because of --dry-run`` and exit 0, whatever `--elevate` says.
5. **Not elevated:**
   - Without `--elevate`, fail with `NeedsElevation { operation: Setup }`.
   - With it, `relaunch_elevated(&["--account", <the SID from the AllowStop change>])` and return its exit code.
6. **Elevated:** for each change not in place, in order:
   - call `make_setup_change`, then print ``changed: {change}``
   - on the first failure, stop with `SetupStopped { change, reason: <the error's message> }`

**`{change}` words:** they come from a function `setup_change_words(&SetupChangeKind) -> &'static str` in this file, using the D10 words as named constants. Any other kind gives ``an unknown change``, since `SetupChangeKind` is non-exhaustive.

**Off Windows:** `setup` fails with `NotBuiltHere { command: "setup" }`.

### 3.5 `config`

**`crates/cli/src/commands/config_command.rs`** (new), `--dry-run`, on Windows:

1. **The file:** `KeyFileScan::default_directory()` joined with `config`. No home folder gives the existing `HomeUnknown`.
2. **Read it.** A missing file reads as empty, and any other failure gives `ConfigRead`.
3. **Pick the action,** with a pure function `config_action(existing: &str, block: &ManagedBlock, ssh_finds_agent: bool) -> CliResult<ConfigAction>`. `ConfigAction` is in its own file, with the variants `UpToDate`, `NothingToAdd`, `Add` and `Update`:
   - `find` returns a block that `block.matches`: `UpToDate`
   - `find` returns a block that doesn't: `Update`
   - no block, and `ssh_finds_agent`: `NothingToAdd`
   - no block, and not `ssh_finds_agent`: `Add`
   - `ManagedBlockUnterminated`: `ConfigBlockUnterminated`

   `ssh_finds_agent` comes from `backend.ssh_finds_agent()?`.
4. **Print:**
   - **`UpToDate`:** ``the sshepherd block in {file} is already up to date``
   - **`NothingToAdd`:** ``nothing to add: ssh already finds the SSH agent``
   - **`Add` and `Update`:**
     - first ``{file} gets this block:``, then each line of the block, indented two spaces
     - with `--dry-run`, then ``nothing written, because of --dry-run``
     - otherwise, make the `.ssh` folder if it's missing (the existing `KeyFolderCreate` on failure), write `apply_to`'s result (`ConfigWrite` on failure), and print ``added the sshepherd block to {file}`` or ``updated the sshepherd block in {file}``

**The block** is `ManagedBlock::new(vec![format!("IdentityAgent {IDENTITY_AGENT_PATH}")])`.

**Off Windows:** `config` fails with `NotBuiltHere { command: "config" }`.

### 3.6 `env`

**`crates/cli/src/commands/env_arguments.rs`** (new):
- `--shell <name>`, as a `String`
- `--start`

**`crates/cli/src/commands/env_shell.rs`** (new):
- `pub(crate) enum EnvShell { Bash, Zsh, Fish, PowerShell }`
- `fn parse(name: &str) -> CliResult<Self>` gives `UnknownShell` for any other name
- `fn current(msystem: Option<&OsStr>) -> Self`
- `fn set_line(&self, value: &str) -> String`, which quotes and escapes as D7's table shows: single quotes, with `'` and `\` escaped for fish, and `'` written as `''` for PowerShell and as `'\''` for bash and zsh

**`crates/cli/src/commands/env_command.rs`** (new), on Windows, follows D7:
- **The decision:** a pure function, `env_output(shell, auth_sock: Option<&OsStr>, in_git_bash: bool) -> EnvOutput`, decides what to print. It uses `sshepherd_platform::is_native_pipe` for D7's `same_endpoint` comparison. `EnvOutput` is in its own file. `auth_sock` and `in_git_bash` are read from the environment once, by the command.
- **The order:** the shell is parsed first. Then `--start` runs, then the output is printed. Nothing reaches standard output before every check has passed.

**Off Windows:** `env` fails with `NotBuiltHere { command: "env" }`.

### 3.7 `sudo-env`

**In `command.rs`:**
- `SudoEnv { install: bool, dry_run: bool }`, with `--install` and `--dry-run`.
- **On Windows:** whatever the flags, print ``sudo-env isn't needed here: an elevated process uses the same SSH agent`` on standard output, and exit 0.
- **Off Windows:** `NotBuiltHere { command: "sudo-env" }`.

### 3.8 Commands and help

**`Command`** gains `Setup(SetupArguments)`, `Config { dry_run: bool }`, `Env(EnvArguments)` and `SudoEnv { .. }`. Each doc comment gives the command's help:

- **`setup`:** what it changes on Windows, and that `--dry-run` needs no admin.
- **`config`:** that it edits only its own block in `~/.ssh/config`.
- **`env`:** the `eval` line for bash and the `Invoke-Expression` line for PowerShell.
- **`sudo-env`:** that it isn't needed on Windows.

**`crates/cli/src/commands/mod.rs`** declares the new modules.

### 3.9 Tests

New files in `crates/cli/src/tests/`, added to `tests/mod.rs`. A test file for code compiled only on Windows (`env_command.rs`, `config_command.rs`, `setup_command.rs`) is declared `#[cfg(windows)]` there, because `just check-cross` builds the tests for Linux and macOS too (`--all-targets`):

**`env_shell.rs`:**
- each of the four names parses
- `Bash` and `PowerShell` are the defaults with and without `MSYSTEM`
- an empty `MSYSTEM` counts as unset
- `Fish` and `Ksh` are refused with `UnknownShell` (names are case-sensitive)
- each shell's `set_line` for the native pipe is exactly D7's line
- a value holding `'` is escaped correctly for each shell

**`env_command.rs`:**
- unset, empty and native-pipe `SSH_AUTH_SOCK` give nothing to set
- `//./pipe/openssh-ssh-agent` gives nothing to set
- another pipe gives the set line
- Git Bash with `SSH_AUTH_SOCK` unset gives nothing to set and the note
- Git Bash with `SSH_AUTH_SOCK` naming another agent gives only the note, and no code

**`config_command.rs`:** each of `config_action`'s five results.

**`setup_command.rs`:** each D10 kind's words.

**`error.rs` (extended):** each new message's text, and plain paths in `ConfigRead` and `ConfigWrite`.

**`command_line.rs` (extended):** the relaunch arguments with `--account` and a SID come back as the same arguments after quoting.

## Stage 4: The mdBook

Follow the `mdbook-manual-tests` skill and its conventions for every page. Every expected result written here is marked `__unverified__`. Never run a test page, a setup doc or a teardown doc.

### 4.1 Start warns when ssh uses another agent

**`docs/mdbook/src/manual-testing/03-start-and-stop/05-start-warns-when-ssh-uses-another-agent.md`:**
- Remove both "Not testable yet" cautions and the note about what sshepherd prints today.
- Its expected result becomes the `started` line, then the `note:` line, marked `__unverified__`. The conventions say captured output never gets that class back. This block wasn't captured, though: it was written without the class when the page was created, in commit `d215634`, and the test was never run because the page said to skip it. So the class may be added.
- Its Next card stays as it is.

**`03-start-and-stop/README.md`:** fix the test's row if it calls the test untestable.

**`docs/mdbook/src/manual-testing/README.md`:** fix anything that says it's skipped.

### 4.2 New features

Four features, numbered after `14-other-agents`, each with its directory, `README.md`, tests, and setup and teardown docs in `common/`:

**`15-setup`:**
1. `--dry-run` lists all three changes and changes nothing (`sc.exe qc` and `sc.exe sdshow` unchanged)
2. without `--elevate` it lists the changes, then refuses with the needs-admin message
3. `--elevate` makes each change, printing `changed:` lines in the same window
4. after setup, `stop` and `start` work without `--elevate`
5. running `setup --elevate` again prints only `already in place:` lines and shows no UAC prompt

The setup doc saves `sc.exe qc ssh-agent`'s start type and `sc.exe sdshow ssh-agent`'s descriptor to a file in `%TEMP%`. Then, elevated, it sets the start type to Manual, so the first two changes have something to do. The teardown doc restores both with `sc.exe config` and `sc.exe sdset`, elevated.

**`16-config`:**
1. with no `IdentityAgent` and `SSH_AUTH_SOCK` unset, it says nothing to add and writes nothing
2. with `SSH_AUTH_SOCK` naming a pipe nobody serves, `--dry-run` shows the block and writes nothing
3. the same without `--dry-run` adds the block at the top. `ssh -G sshepherd.invalid` then shows `identityagent //./pipe/openssh-ssh-agent`, and `status` says `ssh uses:` the Windows service
4. running it again says the block is up to date
5. after the tester changes the block's `IdentityAgent` line by hand, it updates the block in place

Setup backs up `~/.ssh/config` and teardown restores it, following `S56` and `T52` where they fit.

**`17-env`:**
1. in PowerShell with `SSH_AUTH_SOCK` unset, it says nothing to set, and standard output is empty
2. with `SSH_AUTH_SOCK` naming another pipe, it prints the PowerShell line. `sshepherd env | Invoke-Expression` then makes `ssh-add -l` reach the agent
3. `--shell fish` prints the fish line
4. `--shell ksh` is refused with the unknown-shell message
5. `--start` starts a stopped agent, with its `started` line on standard error, and standard output holding only the code or nothing
6. in Git Bash with `SSH_AUTH_SOCK` unset, it prints the nothing-to-set line and the Git Bash note

**`18-sudo-env`:**
1. `sudo-env` and `sudo-env --install` each say it isn't needed, and exit 0

**Every summary and link** these add follows the skill:
- the rows in `manual-testing/README.md`
- `src/SUMMARY.md`, with the new features after `14-other-agents` and before `common`
- the Next chain, so `14-other-agents`' last test leads to `15-setup`, and `18-sudo-env`'s last test leads where `14`'s last test led before
- the tables in `common/setup/README.md` and `common/teardown/README.md`

New setup docs are numbered from `S59`, and teardown docs from `T55`.

### 4.3 Build

Run `mdbook build docs/mdbook`. It must exit 0.

## Stage 5: The repository's own documents

### 5.1 `README_win.md`

**`README_win.md`** (new), for someone who has never used SSH, following PLAN.md's Platform READMEs definition and PLAN_win.md's list:
- installing the OpenSSH Client feature
- `enable --elevate`, `start` and `setup --elevate`
- making and adding a key: `keys add-new`
- that the Windows `ssh` finds the agent with no setup, and `config` when `SSH_AUTH_SOCK` or `IdentityAgent` points elsewhere
- why Git Bash's `ssh-add` can't see the agent, and to use `C:\Windows\System32\OpenSSH\ssh-add.exe`
- that WSL can't reach the agent until bridge mode exists

Every command and message in it must be the code's own.

### 5.2 PLAN_win.md

**`PLAN_win.md`:**
- **Progress overview:** `start`, `setup`, `config`, `env`, `sudo-env` and `README_win.md` become built, with "Verified" naming the unit tests, and "Next step" naming the manual-test feature to run.
- **The `start` section** describes the pipe wait and the note.
- **The `setup`, `config` and `env` sections** describe what was built, with D1, D2, D3, D7, D8, D9 and D11 as their reasons.
- **The `sudo-env` section** quotes its line.
- **The test counts** in the progress paragraph become the counts `cargo test --workspace` reports for each crate's library tests.
- **Order of work:** done steps are marked done.

### 5.3 PLAN.md

**`PLAN.md`:**
- **The "Every feature on every OS" table and its paragraph:** the same changes for the Windows column, and the same test counts.
- **"The backend trait":** shows the three new methods, and "Shared architecture" names `SetupChange`, `SetupChangeKind` and `ManagedBlock`.
- **The CLI's error table:** gains the new conversions.
- **"Tests that cover every OS":** gains the new tests.
- **The feature definitions don't change,** except that the `env` definition gains a sentence for Windows:

  > On Windows, `SSH_AUTH_SOCK` is needed only when it already names another agent.

## Final verification

Run these from the repository root. Each must exit 0:

```bash
just confidence
just check-cross
mdbook build docs/mdbook
git diff --check
```

`git diff --check` covers only files git already tracks. For new files, this must print nothing:

```bash
git ls-files --others --exclude-standard | xargs -r rg -n '[ \t]+$'
```

Then check by reading the diff:

- **Every message** in Stages 3 and 4 appears in the code exactly as written here.
- **No new `unwrap`, `expect`, `panic!` or primitive `as` cast** in the added lines. These two commands print nothing. The first covers changed files, and the second covers new files, which `git diff` doesn't show until they're added:

  ```bash
  git diff -U0 -- crates | rg '^\+[^+]' | rg 'unwrap\(|expect\(|panic!\(|\bas (u|i)(8|16|32|64|128|size)\b|\bas f(32|64)\b'
  git ls-files --others --exclude-standard -- crates | xargs -r rg -n 'unwrap\(|expect\(|panic!\(|\bas (u|i)(8|16|32|64|128|size)\b|\bas f(32|64)\b'
  ```
- **Off Windows**, `just check-cross` compiles the `NotBuiltHere` arms.

These can't be checked inside a worktree, and are left to the manual-testing pages: every behaviour that changes the machine, such as UAC, the service's start type and DACL, `~/.ssh/config`, and the agent's keys.
