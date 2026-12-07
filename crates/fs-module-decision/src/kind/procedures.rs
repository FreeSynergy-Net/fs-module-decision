//! The procedures that pick among choices, shared by the kinds that take any of them.
//!
//! Pattern: Value Object – a list of words of fs-tally's registry. `availability` is the date poll's own.

pub(super) const CHOOSING: [&str; 10] = [
    "approval",
    "borda",
    "consent",
    "instant-runoff",
    "majority",
    "plurality",
    "schulze",
    "score",
    "supermajority",
    "systemic-consensing",
];
