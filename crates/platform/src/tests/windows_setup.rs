use crate::{
    backend::windows_setup::{
        canonical_account, current_account, dacl_allows_stop, full_sid, with_stop_ace,
    },
    error::Error as PlatformError,
};

use std::error::Error as StdError;

/// What a test that can fail returns.
type TestResult = Result<(), Box<dyn StdError>>;

/// The agent service's default DACL on this machine, as `sc.exe sdshow
/// ssh-agent` shows it with only the DACL part.
const DEFAULT_DACL: &str = "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)(A;;RP;;;AU)";

/// A user's SID, in the form `ConvertSidToStringSidW` writes.
const USER_SID: &str = "S-1-5-21-1-2-3-1001";

/// [`USER_SID`] in lower case.
const USER_SID_LOWER: &str = "s-1-5-21-1-2-3-1001";

/// The ACE `with_stop_ace` adds for [`USER_SID`]. Its rights must match
/// `STOP_ACE_RIGHTS` in `crates/platform/src/backend/windows_setup.rs`.
const USER_STOP_ACE: &str = "(A;;CCLCRPWP;;;S-1-5-21-1-2-3-1001)";

/// A SACL part, which follows the DACL in a full descriptor.
const SACL_PART: &str = "S:(AU;FA;GA;;;WD)";

/// The well-known SID of the local System account.
const SYSTEM_SID: &str = "S-1-5-18";

/// The SDDL alias of the local System account, as Windows writes
/// [`SYSTEM_SID`] back in a descriptor.
const SYSTEM_ALIAS: &str = "SY";

/// The SDDL alias of the built-in Administrator account, as Windows writes
/// that account's SID back in a descriptor.
const ADMINISTRATOR_ALIAS: &str = "LA";

/// The rights `sshepherd stop` needs, as codes: query config, query status
/// and stop.
const STOP_RIGHTS: &str = "CCLCWP";

/// Text that is not a SID.
const NOT_A_SID: &str = "not-a-sid";

/// A DACL holding one ACE for [`USER_SID`] with `rights`, of type `kind`.
fn dacl_with(kind: &str, rights: &str) -> String {
    format!("D:({kind};;{rights};;;{USER_SID})")
}

/// Turns no SID into another, for the tests that compare SIDs only as text.
fn no_alias(_: &str) -> Option<String> {
    None
}

/// Turns [`ADMINISTRATOR_ALIAS`] into [`USER_SID`], standing in for Windows
/// on a machine where the user is the built-in Administrator.
fn user_is_administrator(sid: &str) -> Option<String> {
    (sid == ADMINISTRATOR_ALIAS).then(|| USER_SID.to_owned())
}

#[test]
fn given_default_dacl_when_checked_then_user_cannot_stop() {
    // given
    let dacl = DEFAULT_DACL;

    // when
    let allowed = dacl_allows_stop(dacl, USER_SID, no_alias);

    // then
    assert!(!allowed);
}

#[test]
fn given_default_dacl_when_stop_ace_added_then_user_can_stop_and_ace_is_last() {
    // given
    let dacl = DEFAULT_DACL;

    // when
    let changed = with_stop_ace(dacl, USER_SID);

    // then
    assert!(dacl_allows_stop(&changed, USER_SID, no_alias));
    assert_eq!(changed, format!("{DEFAULT_DACL}{USER_STOP_ACE}"));
}

#[test]
fn given_ace_naming_user_by_alias_when_checked_then_user_can_stop() {
    // given
    let dacl = format!("D:(A;;CCLCRPWP;;;{ADMINISTRATOR_ALIAS})");

    // when
    let allowed = dacl_allows_stop(&dacl, USER_SID, user_is_administrator);

    // then
    assert!(allowed);
}

#[test]
fn given_default_dacl_naming_system_by_alias_when_checked_with_windows_then_system_can_stop() {
    // given
    // The default DACL names System as `SY`, which only Windows turns into
    // `S-1-5-18`.
    let dacl = DEFAULT_DACL;

    // when
    let allowed = dacl_allows_stop(dacl, SYSTEM_SID, full_sid);

    // then
    assert!(allowed);
}

#[test]
fn given_sddl_alias_when_given_full_sid_then_sid_it_stands_for() {
    // given
    let alias = SYSTEM_ALIAS;

    // when
    let full = full_sid(alias);

    // then
    assert_eq!(full.as_deref(), Some(SYSTEM_SID));
}

#[test]
fn given_ace_with_stop_but_not_query_config_when_checked_then_user_cannot_stop() {
    // given
    // The ACE an earlier `setup` added: `stop` reads the status first, which
    // needs `CC` as well.
    let dacl = dacl_with("A", "LCRPWP");

    // when
    let allowed = dacl_allows_stop(&dacl, USER_SID, no_alias);

    // then
    assert!(!allowed);
}

#[test]
fn given_stop_rights_split_across_two_aces_when_checked_then_user_can_stop() {
    // given
    let dacl = format!("D:(A;;WP;;;{USER_SID})(A;;CCLC;;;{USER_SID})");

    // when
    let allowed = dacl_allows_stop(&dacl, USER_SID, no_alias);

    // then
    assert!(allowed);
}

#[test]
fn given_dacl_and_sacl_when_stop_ace_added_then_ace_goes_before_sacl() {
    // given
    let descriptor = format!("{DEFAULT_DACL}{SACL_PART}");

    // when
    let changed = with_stop_ace(&descriptor, USER_SID);

    // then
    assert_eq!(changed, format!("{DEFAULT_DACL}{USER_STOP_ACE}{SACL_PART}"));
}

#[test]
fn given_ace_without_stop_right_when_checked_then_user_cannot_stop() {
    // given
    let dacl = dacl_with("A", "LCRP");

    // when
    let allowed = dacl_allows_stop(&dacl, USER_SID, no_alias);

    // then
    assert!(!allowed);
}

#[test]
fn given_hex_rights_when_checked_then_only_stop_with_queries_or_generic_all_allow_stop() {
    // given
    // 0x25 is stop, query status and query config; 0x20 is stop alone.
    let dacls = ["0x25", "0x10000000", "0x20", "0x10"].map(|rights| dacl_with("A", rights));

    // when
    let allowed = dacls.map(|dacl| dacl_allows_stop(&dacl, USER_SID, no_alias));

    // then
    assert_eq!(allowed, [true, true, false, false]);
}

#[test]
fn given_generic_all_when_checked_then_user_can_stop() {
    // given
    let dacl = dacl_with("A", "GA");

    // when
    let allowed = dacl_allows_stop(&dacl, USER_SID, no_alias);

    // then
    assert!(allowed);
}

#[test]
fn given_deny_ace_with_stop_rights_when_checked_then_user_cannot_stop() {
    // given
    let dacl = dacl_with("D", STOP_RIGHTS);

    // when
    let allowed = dacl_allows_stop(&dacl, USER_SID, no_alias);

    // then
    assert!(!allowed);
}

#[test]
fn given_sid_in_other_case_when_checked_then_still_matches() {
    // given
    let dacl = dacl_with("A", STOP_RIGHTS);

    // when
    let allowed = dacl_allows_stop(&dacl, USER_SID_LOWER, no_alias);

    // then
    assert!(allowed);
}

#[test]
fn given_codes_that_spell_wp_across_a_boundary_when_checked_then_user_cannot_stop() {
    // given
    // Split into codes, this is CC, LC, SW, PL and LO: `WP` appears only
    // across the boundary between SW and PL.
    let dacl = dacl_with("A", "CCLCSWPLLO");

    // when
    let allowed = dacl_allows_stop(&dacl, USER_SID, no_alias);

    // then
    assert!(!allowed);
}

#[test]
fn given_text_that_is_not_a_sid_when_made_canonical_then_invalid() {
    // given
    let account = NOT_A_SID;

    // when
    let canonical = canonical_account(account);

    // then
    assert!(matches!(
        canonical,
        Err(PlatformError::AccountInvalid { .. })
    ));
}

/// How every SID Windows writes as text starts.
const SID_PREFIX: &str = "S-1-";

#[test]
fn given_running_process_when_account_read_then_a_sid_windows_reads_back_unchanged() -> TestResult {
    // given
    // The test runs as some account, and its token names it.

    // when
    let account = current_account()?;

    // then
    assert!(account.starts_with(SID_PREFIX));
    assert_eq!(canonical_account(&account)?, account);
    Ok(())
}

#[test]
fn given_valid_sid_when_made_canonical_then_unchanged() -> TestResult {
    // given
    let account = SYSTEM_SID;

    // when
    let canonical = canonical_account(account)?;

    // then
    assert_eq!(canonical, SYSTEM_SID);
    Ok(())
}
