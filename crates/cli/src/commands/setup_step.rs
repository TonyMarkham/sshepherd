/// What `setup` does once it has listed its changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetupStep {
    /// Every change is already in place, so there is nothing to do.
    AllInPlace,
    /// `--dry-run` was given, so nothing is changed.
    DryRun,
    /// Start an elevated copy, and let it make the changes.
    Relaunch,
    /// Make each change not in place, in this process.
    MakeChanges,
}
