//! `decision.link`, `decision.unlink`: a task. The task stays in its own module; only its reference is kept here.
//!
//! Pattern: Command.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::{Conn, envelope};
use fs_types::ObjectId;

use super::args::{Args, expected, record};
use super::unit::Script;
use crate::refuse::bad;
use crate::store::{decision_kind, layer, link, unlink};

/// The live decision and the task of the command; the revision is bumped (compare-and-set).
async fn task(c: &Conn<'_>, sent: &Stamped) -> Result<(ObjectId, String), Refusal> {
    let id = record(sent)?;
    let args = Args::of(sent, |n| n == "task")?;
    let task = args.reference("task")?.ok_or_else(|| bad("task-missing"))?;
    decision_kind(c, id).await?;
    let seen = expected(c, sent, id).await?;
    envelope::bump(c, id, seen, None, sent.at().millis())
        .await
        .map_err(layer)?;
    Ok((id, task))
}

pub(super) struct Link;
impl Script for Link {
    const KEY: &'static str = "decision.link";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let (id, task) = task(c, sent).await?;
        link(c, id, &task).await?;
        Ok(id)
    }
}

pub(super) struct Unlink;
impl Script for Unlink {
    const KEY: &'static str = "decision.unlink";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let (id, task) = task(c, sent).await?;
        unlink(c, id, &task).await?;
        Ok(id)
    }
}
