//! The decision module behind the door `fs_rpc::Guarded`: the form `rows@1.0.0` and the six declared commands.
//!
//! Pattern: Adapter - binds the reading and changing halves of the contract to the store, the command handlers and the rules.
//! It checks no rights itself: the door asks the declaration and `DecisionRules` before a command and for every record shown.
//! Deviation: no change is recorded yet, so `changes` is empty and `command_of` names nothing (every revert is closed).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use std::sync::Arc;

use fs_interfaces::forms::parse_key;
use fs_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_interfaces::object::{Handlers, Stamped};
use fs_module::{CommandKind, declaration, read_commands};
use fs_types::Utc;

use crate::command::handlers;
use crate::kind::standard;
use crate::rules::DecisionRules;
use crate::store::{Ledger, Store, Where, page};

/// Who the module says it is: the module name and the contract.
pub const PROVIDER: &str = "decision";

/// What a page offers on the set.
const MAY_SET: [&str; 1] = ["decision.record"];
/// What a page offers on every record; the door strikes what the sender may not.
const MAY_RECORD: [&str; 3] = ["decision.link", "decision.unlink", "decision.delete"];

/// The decision module over one store.
pub struct DecisionCore {
    store: Store,
    ledger: Arc<Ledger>,
    rules: DecisionRules,
    commands: Handlers<Store>,
    declared: Declaration,
}

/// What `catalog/commands.json` declares, from the copy the crate embeds (a test holds the two equal).
fn declared() -> Result<Declaration, Refusal> {
    // `declaration` reads the key, kind, activity and the flags; record or set plays no part in it
    let text = include_str!("../data/commands.json");
    let commands = read_commands(text, |_| CommandKind::Set)
        .map_err(|e| Refusal::from_wire("bad-arguments", 400, &e.to_string(), None))?;
    declaration(&commands)
}

impl DecisionCore {
    /// The module over `store`, with the standard kinds of decision.
    ///
    /// # Errors
    /// The store is unavailable, or what is declared and what is handled differ: no module then.
    pub async fn open(store: Store) -> Result<Self, Refusal> {
        let kinds = standard().map_err(|_| Refusal::from_wire("internal", 500, "kinds", None))?;
        let commands = handlers(Arc::new(kinds))
            .map_err(|_| Refusal::from_wire("internal", 500, "commands", None))?;
        let declared = declared()?;
        declared.handled_by(commands.keys())?;
        let ledger = Arc::new(Ledger::default());
        ledger.read(&store).await?;
        let rules = DecisionRules::new(ledger.clone());
        Ok(Self {
            store,
            ledger,
            rules,
            commands,
            declared,
        })
    }
}

impl ModuleRead for DecisionCore {
    fn level(&self) -> u32 {
        1
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        &self.rules
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let form = parse_key(&q.form);
        if form.is_none_or(|(name, v)| (name, v.major, v.minor) != ("rows", 1, 0)) {
            return Err(Refusal::from_wire(
                "unknown-form",
                404,
                "only rows@1.0.0",
                None,
            ));
        }
        if !q.scope.is_empty() {
            return Err(Refusal::unknown_scope("this module has no scopes"));
        }
        let all = Where::default();
        let mut found = page(&self.store, cx, &self.rules, &all, &q.cursor, q.limit).await?;
        found.may = MAY_SET.map(str::to_owned).to_vec();
        for record in &mut found.records {
            record.may = MAY_RECORD.map(str::to_owned).to_vec();
        }
        Ok(found)
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(Refusal::from_wire(
            "unsupported",
            501,
            "no file field",
            None,
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // No change feed yet: the answer of a command tells the record.
    }
}

impl ModuleCore for DecisionCore {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let key = &sent.command().what.command;
        let handler = self
            .commands
            .get(key)
            .ok_or_else(|| Refusal::from_wire("unknown-command", 404, "no such command", None))?;
        let done = handler.run(&self.store, sent).await?;
        // The change is committed; if the ledger cannot read, a new record has no owner until the next read (closed).
        let _ = self.ledger.read(&self.store).await;
        Ok(done)
    }

    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(Refusal::from_wire(
            "not-revertible",
            422,
            "no change is recorded",
            None,
        ))
    }

    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
