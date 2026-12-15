//! The senders of the rights tables, and the rules over the owners the envelopes name.
//!
//! Pattern: Object Mother (the seats) + Adapter (`Envelopes` behind the port `Owners`).

use std::collections::BTreeMap;
use std::sync::Arc;

use fs_interfaces::module::{Actor, Ask, Caller, Connection, Context};
use fs_interfaces::object::ProfileRef;
use fs_kernel_decision::Why;
use fs_kernel_decision::{Decide, Ruling};
use fs_module_decision::rules::{DecisionRules, Owners};
use fs_objects::v5::codec::{get_id, get_text, id_text};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference, Utc};

use super::Fx;

pub const OWNER: u8 = 1;
pub const OTHER: u8 = 2;

fn person(n: u8) -> PersonRef {
    let id = format!("urn:uuid:0190a000-0000-7000-8000-00000000000{n}");
    PersonRef {
        id: Reference::parse(&id).unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

pub fn untied(n: u8, actor: Actor) -> Context {
    let caller = Caller::Connection {
        system_id: "1".into(),
        system_name: None,
    };
    Context::from_connection(caller, actor, person(n))
}

/// The senders of the table over the one living connection `on`.
pub struct Seats {
    pub own: Context,
    pub own_run: Context,
    pub own_bot_run: Context,
    pub other: Context,
    pub other_run: Context,
    pub bot: Context,
    pub gone: Context,
    pub never: Context,
}

pub fn seats(on: &Connection) -> Seats {
    let live = |n, actor| untied(n, actor).over(on);
    let run = |c: Context| c.in_run(ProfileRef::named("helper").unwrap());
    let dropped = Connection::new();
    Seats {
        own: live(OWNER, Actor::Person),
        own_run: run(live(OWNER, Actor::Person)),
        own_bot_run: run(live(OWNER, Actor::Bot)),
        other: live(OTHER, Actor::Person),
        other_run: run(live(OTHER, Actor::Person)),
        // The worst bot: it acts for the owner, but in no run.
        bot: live(OWNER, Actor::Bot),
        gone: untied(OWNER, Actor::Person).over(&dropped),
        never: untied(OWNER, Actor::Person),
    }
}

/// The owners as the envelopes say them, the trash included.
struct Envelopes(BTreeMap<String, String>);

impl Owners for Envelopes {
    fn owner_of(&self, record: &str) -> Option<String> {
        self.0.get(record).cloned()
    }
}

pub async fn rules(fx: &Fx) -> DecisionRules {
    let c = fx.store.layer().begin().await.unwrap();
    let sql =
        "SELECT d.id, o.attributed_to_id FROM decision_decision d JOIN objects o ON o.id = d.id";
    let mut all = BTreeMap::new();
    for r in &c.query(sql, vec![]).await.unwrap() {
        let id = id_text(get_id(r, 0).unwrap());
        all.insert(format!("urn:uuid:{id}"), get_text(r, 1).unwrap());
    }
    c.finish(Ok(())).await.unwrap();
    DecisionRules::new(Arc::new(Envelopes(all)))
}

pub fn said(
    rules: &DecisionRules,
    who: &Context,
    key: &str,
    record: Option<&str>,
) -> Option<String> {
    match rules.decide(&Ask::new(who, key, record, Utc::from_millis(2_000))) {
        Ruling::Yes(_) => None,
        Ruling::No(denied) => Some(denied.code().to_string()),
        other => panic!("{other:?}"),
    }
}
