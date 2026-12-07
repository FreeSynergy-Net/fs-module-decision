//! `date-poll`: those invited say yes, if needed or no per date. No AI until somebody with the right to say so does.
//!
//! Pattern: Strategy in a Registry.

use fs_interfaces::object::{ConditionSpec, Keyed, ObjectRef};

use super::{AiRule, DecisionKind};

/// A date poll.
pub struct DatePoll;

impl Keyed for DatePoll {
    fn key(&self) -> &'static str {
        "date-poll"
    }
}

impl DecisionKind for DatePoll {
    fn electorate(&self, _about: &ObjectRef) -> ConditionSpec {
        let mut spec = ConditionSpec::default();
        "survey.invited".clone_into(&mut spec.kind);
        spec
    }

    fn ai(&self) -> AiRule {
        AiRule::Never
    }

    fn procedures(&self) -> &[&str] {
        &["availability"]
    }
}
