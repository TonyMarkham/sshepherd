use windows_sys::Win32::Foundation::{HLOCAL, LocalFree};

/// Memory that Windows allocated with `LocalAlloc` and handed to sshepherd to
/// free, such as the strings `ConvertSidToStringSidW` writes. It is freed with
/// `LocalFree` when this is dropped, on every path.
#[derive(Debug)]
pub(crate) struct LocalMemory(HLOCAL);

impl LocalMemory {
    /// Takes ownership of `pointer`.
    ///
    /// # Safety
    ///
    /// `pointer` must be null, or memory that Windows allocated with
    /// `LocalAlloc` for the caller to free, which nothing else frees.
    pub(crate) const unsafe fn from_raw(pointer: HLOCAL) -> Self {
        Self(pointer)
    }

    /// The memory's address, valid until this is dropped.
    pub(crate) const fn as_ptr(&self) -> HLOCAL {
        self.0
    }
}

impl Drop for LocalMemory {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `from_raw`'s caller promised that this is `LocalAlloc`
            // memory nothing else frees, and it is freed only here, once.
            // `LocalFree` reports a failure only for a pointer it did not
            // allocate, which that promise rules out, and a destructor has
            // nowhere to report one, so its result is not checked.
            unsafe {
                LocalFree(self.0);
            }
        }
    }
}
