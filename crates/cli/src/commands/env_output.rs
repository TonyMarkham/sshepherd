/// What `env` prints: shell code on standard output, which the user's shell
/// runs, and messages for the user on standard error, which it doesn't.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct EnvOutput {
    /// The lines for standard output, in order.
    pub(crate) code: Vec<String>,
    /// The lines for standard error, in order.
    pub(crate) messages: Vec<String>,
}

impl EnvOutput {
    /// Prints every line where it belongs, the messages first, so what
    /// `--start` says comes before the code, in the order it happened.
    pub(crate) fn print(&self) {
        for line in &self.messages {
            eprintln!("{line}");
        }
        for line in &self.code {
            println!("{line}");
        }
    }
}
