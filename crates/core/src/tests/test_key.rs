use std::error::Error as StdError;

/// The result tests return, so their setup can use `?`.
pub(crate) type TestResult = Result<(), Box<dyn StdError>>;

/// The base64 key data of a throwaway Ed25519 public key, as its `.pub` file
/// holds it. The private half was deleted as soon as it was made.
pub(crate) const TEST_KEY_BASE64: &str =
    "AAAAC3NzaC1lZDI1NTE5AAAAIMBVm83fa0N0VZ28tBmm1fTKpy0Biq8U/3Hcxl9nfFRu";

/// The comment the test key was made with.
pub(crate) const TEST_KEY_COMMENT: &str = "test@sshepherd";

/// The test key's fingerprint, as `ssh-keygen -lf` printed it.
pub(crate) const TEST_KEY_FINGERPRINT: &str = "SHA256:KJMAnxj6NLTzaeLR8n0qbwRaJmZpf7xlJBC+LVVsPdA";

/// The test key's type, as its `.pub` file and its key data name it.
pub(crate) const TEST_KEY_ALGORITHM: &str = "ssh-ed25519";

/// The test key's `.pub` file line: type, key data and comment.
pub(crate) fn test_key_line() -> String {
    format!("{TEST_KEY_ALGORITHM} {TEST_KEY_BASE64} {TEST_KEY_COMMENT}")
}
