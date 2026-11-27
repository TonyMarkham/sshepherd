/// Which program provides an SSH agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AgentKind {
    /// The agent that comes with the operating system: OpenSSH's `ssh-agent`
    /// on Linux and macOS, or the "OpenSSH Authentication Agent" service on
    /// Windows.
    Native,
    /// The SSH agent built into GNOME Keyring.
    GnomeKeyring,
    /// `gpg-agent` with `enable-ssh-support` turned on.
    GpgAgent,
    /// The SSH agent built into 1Password.
    OnePassword,
    /// The SSH agent built into Bitwarden.
    Bitwarden,
    /// Pageant, the agent that comes with PuTTY on Windows.
    Pageant,
}
