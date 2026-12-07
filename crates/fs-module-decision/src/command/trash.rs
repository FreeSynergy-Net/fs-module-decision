//! The function set `records.trash`: `decision.delete`, `decision.restore`, `decision.purge`.
//!
//! Pattern: Command over the trash of the envelope. A purged decision takes its rows with it.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::{Conn, envelope};
use fs_types::ObjectId;

use super::args::{Args, expected, record};
use super::unit::Script;
use crate::store::{DOMAIN, decision_kind, layer};

pub(super) struct Delete;
impl Script for Delete {
    const KEY: &'static str = "decision.delete";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        Args::of(sent, |_| false)?;
        decision_kind(c, id).await?;
        let seen = expected(c, sent, id).await?;
        envelope::trash(c, id, seen, sent.at().millis())
            .await
            .map_err(layer)?;
        Ok(id)
    }
}

pub(super) struct Restore;
impl Script for Restore {
    const KEY: &'static str = "decision.restore";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        Args::of(sent, |_| false)?;
        envelope::untrash(c, id, sent.at().millis())
            .await
            .map_err(layer)?;
        Ok(id)
    }
}

pub(super) struct Purge;
impl Script for Purge {
    const KEY: &'static str = "decision.purge";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        Args::of(sent, |_| false)?;
        envelope::delete_final(c, &DOMAIN, id)
            .await
            .map_err(layer)?;
        Ok(id)
    }
}
