/// The size of a `uint32` on the wire.
const U32_SIZE: usize = size_of::<u32>();

/// Reads the SSH wire encoding from a byte slice: big-endian `uint32`s and
/// `string`s, which are a `uint32` length followed by that many bytes. The
/// encoding is defined in section 5 of RFC 4251.
///
/// Every read returns `None` instead of reading past the end, so a short or
/// malformed message can never cause a panic.
pub(crate) struct WireReader<'a> {
    /// The bytes not read yet.
    bytes: &'a [u8],
}

impl<'a> WireReader<'a> {
    /// Starts reading at the beginning of `bytes`.
    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    /// Reads one byte.
    pub(crate) fn read_u8(&mut self) -> Option<u8> {
        let (first, rest) = self.bytes.split_first()?;
        self.bytes = rest;
        Some(*first)
    }

    /// Reads a big-endian `uint32`.
    pub(crate) fn read_u32(&mut self) -> Option<u32> {
        let (head, rest) = self.bytes.split_first_chunk::<U32_SIZE>()?;
        self.bytes = rest;
        Some(u32::from_be_bytes(*head))
    }

    /// Reads a `string`, returning its bytes without the length.
    pub(crate) fn read_string(&mut self) -> Option<&'a [u8]> {
        let length = usize::try_from(self.read_u32()?).ok()?;
        if self.bytes.len() < length {
            return None;
        }
        let (string, rest) = self.bytes.split_at(length);
        self.bytes = rest;
        Some(string)
    }
}
