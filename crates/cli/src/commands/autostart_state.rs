use clap::ValueEnum;

/// Whether the native SSH agent starts automatically, at login or boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum AutostartState {
    /// Start the agent automatically.
    On,
    /// Do not start the agent automatically.
    Off,
}
