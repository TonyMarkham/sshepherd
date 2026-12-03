/// What `config` does to `~/.ssh/config`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConfigAction {
    /// The file already holds sshepherd's block as it should be.
    UpToDate,
    /// The file has no block, and `ssh` already finds the agent without one.
    NothingToAdd,
    /// The file has no block, and `ssh` won't find the agent without one.
    Add,
    /// The file holds a block that differs from the one sshepherd writes.
    Update,
}
