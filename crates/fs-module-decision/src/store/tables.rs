//! The `decision_` tables, in the words of Popolo (see the head of the crate).
//!
//! Pattern: Registry – the module reports its table family once; one `Create` step.

use fs_objects::v5::Step;
use fs_objects::v5::registry::Domain;
use fs_objects::v5::spec::{
    Col,
    Logical::{Enum, FreeText, Int, Ref, Text, Utc},
    Table,
};

const OF_DECISION: &str =
    "FOREIGN KEY (decision) REFERENCES decision_decision(id) ON DELETE CASCADE";

/// The decision; id, name and owner (who wrote it down) are in the envelope too.
pub(crate) const DECISION: Table = Table {
    name: "decision_decision",
    cols: &[
        Col::req("id", Ref),
        Col::req("kind", Text),
        Col::req("text", FreeText),
        Col::opt("creator", Text),
        Col::opt("organization", Text),
        Col::opt("about_kind", Text),
        Col::opt("about", Text),
        Col::req("procedure", Text),
        Col::opt("roll", Text),
        Col::opt("survey", Text),
        Col::opt("start_date", Utc),
        Col::opt("end_date", Utc),
        Col::opt("result", Enum(&["pass", "fail"])),
        Col::opt("effect_refused", Text),
    ],
    constraints: &[
        "PRIMARY KEY (id)",
        "FOREIGN KEY (id) REFERENCES objects(id) ON DELETE CASCADE",
    ],
    indexes: &[
        "CREATE INDEX IF NOT EXISTS decision_about ON decision_decision (about)",
        "CREATE INDEX IF NOT EXISTS decision_survey ON decision_decision (survey)",
    ],
};

/// One named number of the procedure.
pub(crate) const ARGUMENT: Table = Table {
    name: "decision_argument",
    cols: &[
        Col::req("decision", Ref),
        Col::req("name", Text),
        Col::req("value", Int),
    ],
    constraints: &["PRIMARY KEY (decision, name)", OF_DECISION],
    indexes: &[],
};

/// One winning option.
pub(crate) const WINNER: Table = Table {
    name: "decision_winner",
    cols: &[
        Col::req("decision", Ref),
        Col::req("position", Int),
        Col::req("choice", Text),
    ],
    constraints: &["PRIMARY KEY (decision, position)", OF_DECISION],
    indexes: &[],
};

/// One total per option and class. Written by the close of a vote only (not built).
const COUNT: Table = Table {
    name: "decision_count",
    cols: &[
        Col::req("decision", Ref),
        Col::req("choice", Text),
        Col::req("class", Enum(&["people", "ai"])),
        Col::req("value", Int),
    ],
    constraints: &["PRIMARY KEY (decision, choice, class)", OF_DECISION],
    indexes: &[],
};

/// One named vote, where the way in keeps the person. Written by the close of a vote only (not built).
const VOTE: Table = Table {
    name: "decision_vote",
    cols: &[
        Col::req("decision", Ref),
        Col::req("voter", Text),
        Col::req("choice", Text),
        Col::opt("weight", Int),
    ],
    constraints: &["PRIMARY KEY (decision, voter, choice)", OF_DECISION],
    indexes: &[],
};

/// One linked task.
const TASK: Table = Table {
    name: "decision_task",
    cols: &[Col::req("decision", Ref), Col::req("task", Text)],
    constraints: &["PRIMARY KEY (decision, task)", OF_DECISION],
    indexes: &["CREATE INDEX IF NOT EXISTS decision_task_of ON decision_task (task)"],
};

const STEP1: [Table; 6] = [DECISION, ARGUMENT, WINNER, COUNT, VOTE, TASK];

/// The domain of the module `decision`.
pub const DOMAIN: Domain = Domain::new(
    "decision",
    "decision: decisions, how they were taken and the tasks they led to",
    &STEP1,
    &[Step::Create(&STEP1)],
);
