use std::io::{Cursor, Read, Result as IoResult, Write};

/// Stands in for an agent connection: reads come from a canned reply, and
/// writes are kept so a test can check what was sent.
pub(crate) struct FakeStream {
    /// What the fake agent answers with.
    reply: Cursor<Vec<u8>>,
    /// Everything written to the fake agent.
    pub(crate) sent: Vec<u8>,
}

impl FakeStream {
    /// A fake agent that answers with exactly `reply`.
    pub(crate) fn replying(reply: Vec<u8>) -> Self {
        Self {
            reply: Cursor::new(reply),
            sent: Vec::new(),
        }
    }
}

impl Read for FakeStream {
    fn read(&mut self, buffer: &mut [u8]) -> IoResult<usize> {
        self.reply.read(buffer)
    }
}

impl Write for FakeStream {
    fn write(&mut self, buffer: &[u8]) -> IoResult<usize> {
        self.sent.write(buffer)
    }

    fn flush(&mut self) -> IoResult<()> {
        Ok(())
    }
}
