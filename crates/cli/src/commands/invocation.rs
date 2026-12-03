/// How sshepherd was started, beyond the subcommand: what a command that
/// relaunches itself, as `setup` does, needs to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Invocation {
    /// Whether `--elevate` was given.
    pub(crate) elevate: bool,
    /// Whether this is the elevated copy an `--elevate` relaunch started,
    /// which the hidden `--attach-console` flag marks.
    pub(crate) relaunched: bool,
}
