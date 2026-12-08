//! The module's database: typed tables over `fs_objects::v5`, one transaction per command.
//!
//! Pattern: Repository + Unit of Work.

mod db;
mod error;
mod ledger;
mod page;
mod rows;
mod tables;

pub use db::Store;
pub(crate) use error::layer;
pub use ledger::Ledger;
pub use page::{Where, page};
pub(crate) use rows::{decision_kind, link, refuse_effect, unlink};
pub use tables::DOMAIN;
pub(crate) use tables::{ARGUMENT, DECISION, WINNER};
