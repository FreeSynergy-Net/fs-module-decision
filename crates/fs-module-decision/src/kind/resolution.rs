//! `resolution`: binding, a group for itself; no AI.
//!
//! Pattern: Strategy in a Registry.

use fs_interfaces::module::Value;
use fs_interfaces::object::{ConditionSpec, Keyed, Object, ObjectRef};

use super::procedures::CHOOSING;
use super::{AiRule, DecisionKind};

/// A binding resolution of a group.
pub struct Resolution;

impl Keyed for Resolution {
    fn key(&self) -> &'static str {
        "resolution"
    }
}

impl DecisionKind for Resolution {
    fn electorate(&self, about: &ObjectRef) -> ConditionSpec {
        let mut spec = ConditionSpec::default();
        "group.member".clone_into(&mut spec.kind);
        spec.args.push(Value::new("group", about.id()));
        spec
    }

    fn ai(&self) -> AiRule {
        AiRule::Never
    }

    fn procedures(&self) -> &[&str] {
        &CHOOSING
    }
}
