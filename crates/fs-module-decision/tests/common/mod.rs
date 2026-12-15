//! A module over a database in memory, and rules that let a test see.

#![allow(dead_code, clippy::result_large_err)]

use std::sync::Arc;

use fs_interfaces::module::{
    Actor, Allowed, Applied, Ask, Caller, Context, Denied, HiddenReason, Page, Refusal, RightsRules,
};
use fs_interfaces::object::{Command, Handlers};
use fs_kernel_decision::{Decide, Ruling};
use fs_module_decision::command::handlers;
use fs_module_decision::kind::{DecisionKinds, standard};
use fs_module_decision::store::{Store, Where, page};
use fs_objects::v5::codec::{get_int, parse_id};
use fs_types::contract_name::{CheckedName, CommandKey, KindName};
use fs_types::{BasicValue, ObjectId, PersonArt, PersonRef, Reference, Utc};

pub mod seats;

pub const TASK: &str = "https://example.org/tasks/1";
pub const GROUP: &str = "urn:uuid:0190a000-0000-7000-8000-0000000000aa";

/// Rules of a test: everything is seen, except records that carry the field named here.
pub struct Seeing(pub &'static str);

impl Decide<Ask<'_>> for Seeing {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, _ask: &Ask<'_>) -> Ruling<Allowed, Denied> {
        Ruling::Yes(Allowed::new())
    }
}

impl RightsRules for Seeing {
    fn hidden(&self, _who: &Context, _record: &str, field: &str) -> Option<HiddenReason> {
        (field == self.0).then_some(HiddenReason::NoRight)
    }
}

pub fn context() -> Context {
    let sender = PersonRef {
        id: Reference::parse("urn:uuid:0190a000-0000-7000-8000-000000000001").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    };
    let caller = Caller::Connection {
        system_id: "1".into(),
        system_name: None,
    };
    Context::from_connection(caller, Actor::Person, sender)
}

pub struct Fx {
    pub store: Store,
    pub all: Handlers<Store>,
}

impl Fx {
    pub async fn new() -> Self {
        Self::with(standard().unwrap()).await
    }

    pub async fn with(kinds: DecisionKinds) -> Self {
        Self {
            store: Store::open(":memory:", 1_000).await.unwrap(),
            all: handlers(Arc::new(kinds)).unwrap(),
        }
    }

    pub async fn run(
        &self,
        key: &str,
        record: Option<&str>,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        self.run_as(context(), key, record, args).await
    }

    pub async fn run_as(
        &self,
        who: Context,
        key: &str,
        record: Option<&str>,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        let mut command = Command::new(
            KindName::parse("Decision").expect("a kind name"),
            "Update",
            &CommandKey::parse(key).expect("a command key"),
        );
        if let Some(r) = record {
            command = command.on(r);
        }
        for (k, v) in args {
            command = command.arg(k, v);
        }
        let sent = command.stamped_by_connection(who, Utc::from_millis(2_000));
        self.all.get(key).unwrap().run(&self.store, &sent).await
    }

    /// A recorded resolution about [`GROUP`] that passed.
    pub async fn decision(&self) -> String {
        let args = [
            ("kind", "resolution"),
            ("text", "We meet on Fridays."),
            ("procedure", "majority"),
            ("result", "pass"),
            ("about", GROUP),
            ("about_kind", "Group"),
        ];
        let made = self.run("decision.record", None, &args).await;
        made.unwrap().record
    }

    pub async fn page(&self, rules: &dyn RightsRules, wanted: &Where) -> Page {
        page(&self.store, &context(), rules, wanted, "", 0)
            .await
            .unwrap()
    }

    pub async fn count(&self, sql: &str) -> i64 {
        let c = self.store.layer().begin().await.unwrap();
        let rows = c.query(sql, vec![]).await.unwrap();
        let n = get_int(&rows[0], 0).unwrap();
        c.finish(Ok(())).await.unwrap();
        n
    }
}

pub fn id(record: &str) -> ObjectId {
    parse_id(record.trim_start_matches("urn:uuid:")).unwrap()
}
