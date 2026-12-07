//! Pattern: Strategy in a Registry – one kind of decision with its rules; a new kind is one object + one entry.

use fs_interfaces::module::Value;
use fs_interfaces::object::{Command, ConditionSpec, Keyed, ObjectRef, Registry};

/// Whether an AI may take part. Closed, asked in one place (when the survey of a decision is made).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiRule {
    /// No AI, and nobody can switch it on.
    Never,
    /// Only if the single decision switches it on; AI votes are their own category and never decide.
    IfSwitchedOn,
}

/// When the electorate is asked. Closed: the two answers a way in of the survey module can give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roll {
    /// At each vote: the roll is live.
    AtEachVote,
    /// When the token is issued: the roll is frozen at the invitation.
    AtInvitation,
}

/// What was decided, for the effect.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Decided<'a> {
    /// What the decision is about (the group, the question that is widened ...).
    pub about: &'a ObjectRef,
    /// What the single decision carries by the kind's own names (`candidate` of an admission).
    pub args: &'a [Value],
    /// The winning option ids, as the procedure returned them (people's votes only).
    pub winners: &'a [String],
}

impl<'a> Decided<'a> {
    /// What was decided about `about`.
    #[must_use]
    pub fn new(about: &'a ObjectRef, args: &'a [Value], winners: &'a [String]) -> Self {
        Self {
            about,
            args,
            winners,
        }
    }
}

/// Pattern: Strategy in a Registry – one kind of decision (`resolution`, `poll`, `date-poll`, later `admission`, `join`, `widen`).
pub trait DecisionKind: Keyed + Send + Sync {
    /// Who may vote, as an unbound description over the leaves of other modules (`group.member` ...). The module
    /// hands it to the survey as `admits`; it is asked about the voter at every vote, never kept as a list.
    fn electorate(&self, about: &ObjectRef) -> ConditionSpec;

    /// May an AI take part?
    fn ai(&self) -> AiRule;

    /// The words of the procedures this kind may be decided by (keys of fs-tally's registry); the single decision
    /// picks one and gives its arguments, which the procedure object checks.
    fn procedures(&self) -> &[&str];

    /// The arguments a single decision of this kind must carry (`candidate`); checked when it is opened.
    fn carries(&self) -> &[&str] {
        &[]
    }

    /// EVERY command key an effect of this kind may contain. The run profile of the kind lists exactly these.
    fn commands(&self) -> &[&str] {
        &[]
    }

    /// What the accepted result does, as commands (data, run by the workflow runner under the kind's run profile –
    /// never executed by this module, never under the seat of the one who closed the vote).
    fn effect(&self, _decided: &Decided<'_>) -> Vec<Command> {
        Vec::new()
    }

    /// The roll this kind demands of the way in; `None` = either.
    fn roll(&self) -> Option<Roll> {
        None
    }
}

/// The decision kinds of a running module.
pub type DecisionKinds = Registry<dyn DecisionKind>;
