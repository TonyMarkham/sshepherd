use clap::Args;

/// The long name of `setup`'s hidden flag that names the account its changes
/// are for. `setup`'s relaunch passes it, so both sides use this constant.
pub(crate) const ACCOUNT_FLAG: &str = "account";

/// What `setup` takes.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub(crate) struct SetupArguments {
    /// List the changes without making any. Needs no administrator rights.
    #[arg(long)]
    pub(crate) dry_run: bool,

    /// The account the changes are for, as a Windows SID. Only `setup`'s own
    /// `--elevate` relaunch passes it, so the elevated copy works for the user
    /// who ran `setup`, even when UAC elevated them as another account.
    #[arg(long = ACCOUNT_FLAG, hide = true)]
    pub(crate) account: Option<String>,
}
