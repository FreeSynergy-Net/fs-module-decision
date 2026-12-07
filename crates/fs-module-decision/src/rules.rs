//! Who may run which command and see which record (SECURITY): NOT DECIDED YET, so nobody.
//!
//! Pattern: Null Object – the `RightsRules` of the kind Decision until the specification says who may record a decision
//! (and for which group), link, delete and read. The handlers check no rights; a service must ask this object, and it
//! refuses everything. Replacing it is a change of this one file.

use fs_interfaces::module::{Ask, Context, HiddenReason, RightsRules, Verdict};

/// The reason of every refusal until the rights are decided.
pub const NOT_DECIDED: &str = "rights-not-decided";

/// The rules of the decision module: everything is refused and hidden.
pub struct DecisionRules;

impl RightsRules for DecisionRules {
    fn may(&self, _ask: &Ask<'_>) -> Verdict {
        Verdict::deny(NOT_DECIDED)
    }

    fn hidden(&self, _who: &Context, _record: &str, _field: &str) -> Option<HiddenReason> {
        Some(HiddenReason::NoRight)
    }
}
