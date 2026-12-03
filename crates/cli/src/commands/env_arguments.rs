use clap::Args;

/// What `env` takes.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub(crate) struct EnvArguments {
    /// The shell to write code for: bash, zsh, fish or powershell. Without
    /// it, bash in Git Bash and powershell anywhere else.
    #[arg(long)]
    pub(crate) shell: Option<String>,

    /// Start the SSH agent first, as `start` does, with everything `start`
    /// prints sent to standard error.
    #[arg(long)]
    pub(crate) start: bool,
}
