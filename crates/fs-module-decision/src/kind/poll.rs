//! `poll`: those invited; an AI only if the single decision switches it on, as its own category.
//!
//! Pattern: Strategy in a Registry.

use fs_interfaces::object::{ConditionSpec, Keyed, ObjectRef};

use super::procedures::CHOOSING;
use super::{AiRule, DecisionKind};

/// A poll.
pub struct Poll;

impl Keyed for Poll {
    fn key(&self) -> &'static str {
        "poll"
    }
}

impl DecisionKind for Poll {
    fn electorate(&self, _about: &ObjectRef) -> ConditionSpec {
        let mut spec = ConditionSpec::default();
        "survey.invited".clone_into(&mut spec.kind);
        spec
    }

    fn ai(&self) -> AiRule {
        AiRule::IfSwitchedOn
    }

    fn procedures(&self) -> &[&str] {
        &CHOOSING
    }
}
