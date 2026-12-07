//! The kinds of this module.
//!
//! Pattern: Registry – the only place that names them.

use fs_interfaces::object::Refused;

use super::{DatePoll, DecisionKind, DecisionKinds, Poll, Resolution};

/// `resolution`, `poll`, `date-poll`. A caller may register further kinds in the registry it gets.
///
/// # Errors
/// A key is registered twice.
pub fn standard() -> Result<DecisionKinds, Refused> {
    let own: [Box<dyn DecisionKind>; 3] =
        [Box::new(Resolution), Box::new(Poll), Box::new(DatePoll)];
    let mut all = DecisionKinds::new();
    for kind in own {
        all.register(kind)?;
    }
    Ok(all)
}
