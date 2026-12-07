//! The kinds of decision.
//!
//! Pattern: Strategy in a Registry.

mod date_poll;
mod decision_kind;
mod poll;
mod procedures;
mod resolution;
mod standard;

pub use date_poll::DatePoll;
pub use decision_kind::{AiRule, Decided, DecisionKind, DecisionKinds, Roll};
pub use poll::Poll;
pub use resolution::Resolution;
pub use standard::standard;
