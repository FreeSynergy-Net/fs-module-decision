//! Rule R1 (SECURITY): an effect holds only commands its kind declared; no kind can bend this.
//!
//! Pattern: Template Method as a function – ask the kind, check every command, hand on all of them or none.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Command;
use fs_types::ObjectId;

use crate::kind::{Decided, DecisionKind};
use crate::refuse::{conflict, forbidden};
use crate::store::{Store, decision_kind, layer, refuse_effect};

/// The code of R1, in the refusal and in the record.
pub const OUTSIDE_COMMANDS: &str = "effect-outside-commands";

/// The commands of the effect of the decision `id`, for the caller to hand to the runner. This function runs nothing.
///
/// # Errors
/// `effect-outside-commands`: one command has a key the kind did not declare – NOTHING is returned and the refusal is
/// written into the record. `kind-is-not-the-record's`: `kind` is not the kind of that decision. Unknown decision.
pub async fn effect_of(
    store: &Store,
    id: ObjectId,
    kind: &dyn DecisionKind,
    decided: &Decided<'_>,
) -> Result<Vec<Command>, Refusal> {
    let c = store.layer().begin().await.map_err(layer)?;
    let checked = async {
        if decision_kind(&c, id).await? != kind.key() {
            return Err(conflict("kind-is-not-the-records"));
        }
        let all = kind.effect(decided);
        let declared = kind.commands();
        if all
            .iter()
            .all(|x| declared.contains(&x.what.command.as_str()))
        {
            return Ok(Some(all));
        }
        refuse_effect(&c, id, OUTSIDE_COMMANDS).await?;
        Ok(None)
    }
    .await;
    match checked {
        Ok(all) => {
            c.finish(Ok(())).await.map_err(layer)?;
            all.ok_or_else(|| forbidden(OUTSIDE_COMMANDS))
        }
        Err(refused) => {
            let undo = fs_objects::v5::Error::Unavailable(String::new());
            let _ = c.finish::<()>(Err(undo)).await;
            Err(refused)
        }
    }
}
