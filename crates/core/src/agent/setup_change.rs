use crate::SetupChangeKind;

/// One change `setup` makes, and whether it is already in place.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SetupChange {
    /// What the change is.
    pub kind: SetupChangeKind,
    /// Whether the machine already has it, so `setup` leaves it alone.
    pub in_place: bool,
}

impl SetupChange {
    /// Describes the change `kind`, which `in_place` says the machine already
    /// has or not.
    #[must_use]
    pub const fn new(kind: SetupChangeKind, in_place: bool) -> Self {
        Self { kind, in_place }
    }
}
