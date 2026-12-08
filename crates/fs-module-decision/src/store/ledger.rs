//! Who wrote which decision down, as the envelopes say it (SECURITY).
//!
//! Pattern: Cache behind the port `Owners` - the rules are asked without waiting, the database answers only with waiting.
//! The envelope stays the source: the ledger is filled from it at the start and asks it again about every record a command
//! touched. A record it does not know has no owner, so nobody may anything on it (the closed side).

use std::collections::BTreeMap;
use std::sync::{PoisonError, RwLock};

use fs_interfaces::module::Refusal;
use fs_objects::v5::codec::{get_id, get_text, id_text};

use super::{Store, layer};
use crate::rules::Owners;

/// The owners of the records of one store.
#[derive(Debug, Default)]
pub struct Ledger(RwLock<BTreeMap<String, String>>);

/// `(record, owner)` of every decision, the trash included.
async fn envelopes(store: &Store) -> Result<BTreeMap<String, String>, Refusal> {
    let c = store.layer().begin().await.map_err(layer)?;
    let sql =
        "SELECT d.id, o.attributed_to_id FROM decision_decision d JOIN objects o ON o.id = d.id";
    let rows = c.query(sql, vec![]).await;
    c.finish(Ok(())).await.map_err(layer)?;
    rows.map_err(layer)?
        .iter()
        .map(|r| {
            let id = id_text(get_id(r, 0).map_err(layer)?);
            Ok((format!("urn:uuid:{id}"), get_text(r, 1).map_err(layer)?))
        })
        .collect()
}

impl Ledger {
    /// Read the envelopes of `store` again; what is gone from there is forgotten here.
    ///
    /// # Errors
    /// The store is unavailable; the ledger then keeps what it knew.
    pub async fn read(&self, store: &Store) -> Result<(), Refusal> {
        let now = envelopes(store).await?;
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = now;
        Ok(())
    }
}

impl Owners for Ledger {
    fn owner_of(&self, record: &str) -> Option<String> {
        let all = self.0.read().unwrap_or_else(PoisonError::into_inner);
        all.get(record).cloned()
    }
}
