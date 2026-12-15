//! Who may run which command and see which record (SECURITY): what somebody wrote down is theirs (rights v1).
//!
//! Pattern: Strategy – the `RightsRules` of the kind Decision, over ONE table that says per command who may; a command the
//! table does not hold is refused. The handlers check no rights; the receiving end of a service asks this object.
//!
//! Every sender needs a living connection. A person in person (no run) records; the owner of the envelope – who wrote the
//! record down – links, unlinks, deletes, restores and reads it, themselves or through a run on their seat; only they, in
//! person, purge. Everybody else is refused with the same word as for a record that does not exist, and sees nothing.
//! WHICH commands a run may send is its profile's permit, asked by the receiving end BEFORE these rules: not checked here.
//! Nobody acts for a group: `organization` and `about` are what the recorder says, and give no right.

use std::sync::Arc;

use fs_interfaces::module::{
    Actor, Allowed, Ask, Caller, Context, Denied, HiddenReason, READ_COMMAND, RightsRules,
};
use fs_kernel_decision::{Decide, Ruling};
use fs_types::BasicValue;

/// The reason when there is no living connection behind the context.
pub const NO_CONNECTION: &str = "no-connection";
/// The reason when the command is a person's own and something else sends it (a bot, a run).
pub const NOT_A_PERSON: &str = "not-a-person";
/// The reason when the sender did not write the record down, or there is no such record.
pub const NOT_THE_OWNER: &str = "not-the-owner";
/// The reason when the table holds no right for the command.
pub const NO_RIGHT: &str = "no-right-for-command";

/// Pattern: Strategy – who wrote a record down (the owner of its envelope).
pub trait Owners: Send + Sync {
    /// The canonical person id; `None` = unknown. A record in the trash still has its owner.
    fn owner_of(&self, record: &str) -> Option<String>;
}

/// Pattern: Value Object – who may run one command.
#[derive(Clone, Copy)]
struct Right {
    /// A person themselves only: no bot, no run (`human_only` in the declaration).
    person_only: bool,
    /// Only on a record the sender wrote down.
    owner_only: bool,
}

const WRITES_DOWN: Right = Right {
    person_only: true,
    owner_only: false,
};
const OWNER: Right = Right {
    person_only: false,
    owner_only: true,
};
const OWNER_IN_PERSON: Right = Right {
    person_only: true,
    owner_only: true,
};

const RIGHTS: [(&str, Right); 7] = [
    // The word the door asks per record it shows: reading is the owner's, as `hidden` says.
    (READ_COMMAND, OWNER),
    ("decision.record", WRITES_DOWN),
    ("decision.link", OWNER),
    ("decision.unlink", OWNER),
    ("decision.delete", OWNER),
    ("decision.restore", OWNER),
    ("decision.purge", OWNER_IN_PERSON),
];

/// The commands only a person in person may send; the declaration says `human_only` for exactly these.
pub fn person_only() -> impl Iterator<Item = &'static str> {
    RIGHTS
        .iter()
        .filter(|(_, right)| right.person_only)
        .map(|(key, _)| *key)
}

/// Why this seat may not send at all, whatever the record; `None` = it may. A run is let on only where `runs` says so.
fn seat(who: &Context, runs: bool) -> Option<&'static str> {
    if !matches!(who.caller(), Caller::Connection { .. }) || !who.link().living() {
        return Some(NO_CONNECTION);
    }
    // The actors are named: one added later is refused until somebody decides about it.
    let in_run = who.in_a_run() && matches!(who.actor(), Actor::Person | Actor::Bot);
    (!(who.in_person() || (runs && in_run))).then_some(NOT_A_PERSON)
}

/// The rules of the decision module.
#[derive(Clone)]
pub struct DecisionRules {
    owners: Arc<dyn Owners>,
}

impl DecisionRules {
    /// The rules over `owners`.
    #[must_use]
    pub fn new(owners: Arc<dyn Owners>) -> Self {
        Self { owners }
    }

    fn owns(&self, who: &Context, record: Option<&str>) -> bool {
        record
            .and_then(|r| self.owners.owner_of(r))
            .is_some_and(|owner| owner == who.person().id.canonical())
    }
}

impl Decide<Ask<'_>> for DecisionRules {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Ruling<Allowed, Denied> {
        let Some((_, right)) = RIGHTS.iter().find(|(key, _)| *key == ask.command) else {
            return Ruling::No(Denied::fixed(NO_RIGHT));
        };
        if let Some(why) = seat(ask.who, !right.person_only) {
            return Ruling::No(Denied::fixed(why));
        }
        if right.owner_only && !self.owns(ask.who, ask.record) {
            return Ruling::No(Denied::fixed(NOT_THE_OWNER));
        }
        Ruling::Yes(Allowed::new())
    }
}

impl RightsRules for DecisionRules {
    fn hidden(&self, who: &Context, record: &str, _field: &str) -> Option<HiddenReason> {
        (seat(who, true).is_some() || !self.owns(who, Some(record)))
            .then_some(HiddenReason::NoRight)
    }
}
