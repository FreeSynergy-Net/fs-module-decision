//! The small reads and writes of one decision, inside the unit of work of the caller. In the trash = not found.
//!
//! Pattern: Repository.

use fs_interfaces::module::Refusal;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{get_text, id_value, text};
use fs_types::ObjectId;

use super::layer;
use crate::refuse::not_found;

/// The kind word of a live decision.
pub(crate) async fn decision_kind(c: &Conn<'_>, id: ObjectId) -> Result<String, Refusal> {
    let sql = "SELECT d.kind FROM decision_decision d JOIN objects o ON o.id = d.id \
               WHERE d.id = ? AND o.deleted IS NULL";
    let rows = c.query(sql, vec![id_value(id)]).await.map_err(layer)?;
    get_text(rows.first().ok_or_else(not_found)?, 0).map_err(layer)
}

pub(crate) async fn refuse_effect(c: &Conn<'_>, id: ObjectId, code: &str) -> Result<(), Refusal> {
    let sql = "UPDATE decision_decision SET effect_refused = ? WHERE id = ?";
    c.exec(sql, vec![text(code), id_value(id)])
        .await
        .map(drop)
        .map_err(layer)
}

/// Linking twice is linking once.
pub(crate) async fn link(c: &Conn<'_>, id: ObjectId, task: &str) -> Result<(), Refusal> {
    unlink(c, id, task).await?;
    let sql = "INSERT INTO decision_task (decision, task) VALUES (?, ?)";
    c.exec(sql, vec![id_value(id), text(task)])
        .await
        .map(drop)
        .map_err(layer)
}

pub(crate) async fn unlink(c: &Conn<'_>, id: ObjectId, task: &str) -> Result<(), Refusal> {
    let sql = "DELETE FROM decision_task WHERE decision = ? AND task = ?";
    c.exec(sql, vec![id_value(id), text(task)])
        .await
        .map(drop)
        .map_err(layer)
}
