//! FreeSynergy module decision: what was decided, by which kind and procedure (cut `decisions-surveys`, package DS-6).
//!
//! Pattern: Strategy in a Registry (kinds of decision), Command handlers.
//! Not here: collecting answers (`fs-module-survey`), counting (`fs-tally`), windows, group logic. `decision.open` and
//! `decision.close` are not built: they need one module to ask another under the caller's seat.
//!
//! # The words of the record
//!
//! | Our field (table, column) | Popolo |
//! |---|---|
//! | `decision_decision.text` | `Motion.text` |
//! | `decision_decision.creator` | `Motion.creator` |
//! | `decision_decision.organization` | `Motion.organization` |
//! | `kind` + `procedure` + `decision_argument` | `Motion.requirement` (theirs is free text; ours is the word) |
//! | `start_date` / `end_date` | `VoteEvent.start_date` / `end_date` |
//! | `result` (`pass` / `fail`) or `decision_winner` | `VoteEvent.result` |
//! | `decision_count` | `VoteEvent.counts` (`Count.option`, `value`, `group` = people / AI) |
//! | `decision_vote` | `VoteEvent.votes` (`Vote.voter`, `option`, `weight`) |
//!
//! Field names follow the Popolo specification (popoloproject.com), © the Popolo contributors, licensed CC BY 4.0;
//! changed: stored as ActivityStreams 2, `requirement` is a procedure word.

#![forbid(unsafe_code)]
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

pub mod command;
pub mod core;
pub mod effect;
pub mod kind;
#[cfg(feature = "maker")]
pub mod maker;
pub mod refuse;
pub mod rules;
pub mod store;

#[cfg(feature = "maker")]
pub use maker::{DecisionMaker, build, maker};
