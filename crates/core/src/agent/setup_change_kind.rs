/// One change `setup` makes, so that day-to-day commands need no
/// administrator rights. Each operating system's backend says which it makes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SetupChangeKind {
    /// Let the agent start when asked, as `enable` does.
    EnableAgent,
    /// Make the agent start by itself at boot, as `autostart on` does.
    StartAtBoot,
    /// Let `account` stop the agent without administrator rights.
    AllowStop {
        /// The account the change is for, as the operating system names it:
        /// a SID string, such as `S-1-5-21-…-1001`, on Windows.
        account: String,
    },
}
