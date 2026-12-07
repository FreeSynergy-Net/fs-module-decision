//! The list of the commands. `decision.open` and `decision.close` are not here.
//!
//! Pattern: Registry – the only place that names them.

use std::sync::Arc;

use fs_interfaces::object::{Handler, Handlers, Refused};

use super::unit::Of;
use super::{link, record, trash};
use crate::kind::DecisionKinds;
use crate::store::Store;

/// The commands of this module over the kinds `kinds` and the procedures of fs-tally.
///
/// # Errors
/// A key is registered twice.
pub fn handlers(kinds: Arc<DecisionKinds>) -> Result<Handlers<Store>, Refused> {
    let mut all = Handlers::<Store>::new();
    let list: [Box<dyn Handler<Store>>; 6] = [
        Of::boxed(record::Record {
            kinds,
            procedures: Arc::new(fs_tally::methods()),
        }),
        Of::boxed(link::Link),
        Of::boxed(link::Unlink),
        Of::boxed(trash::Delete),
        Of::boxed(trash::Restore),
        Of::boxed(trash::Purge),
    ];
    for h in list {
        all.register(h)?;
    }
    Ok(all)
}
