//! The maker, and the door it makes: who records, who reads.
//!
//! Pattern: Scenario test over the Abstract Factory `fs_rpc::Maker`.

use capnp::capability::FromClientHook as _;
use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::module::Actor;
use fs_module_decision::{DecisionMaker, build, maker};
use fs_rpc::{AllBots, Caller, FixedActor, Maker as _, PerConnection as _, Start};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference};
use tokio::task::LocalSet;

fn owner() -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:0190a000-0000-7000-8000-000000000001").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

fn current_thread() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

async fn record(c: &form_source::Client) -> bool {
    let mut req = c.invoke_request();
    req.get().set_command("decision.record");
    let args = [
        ("kind", "resolution"),
        ("text", "We meet on Fridays."),
        ("procedure", "majority"),
        ("result", "pass"),
    ];
    let mut out = req.get().init_args(4);
    for (i, (path, text)) in (0..).zip(args) {
        let mut one = out.reborrow().get(i);
        one.set_path(path);
        one.set_text(text);
    }
    // The door refuses with a failed call or with a problem in the answer: both are a no.
    let answer = req.send().promise.await;
    answer.is_ok_and(|a| !a.get().unwrap().get_failed())
}

/// How many records the sender is shown; a refused page shows none.
async fn shown(c: &form_source::Client) -> u32 {
    let mut req = c.page_request();
    req.get().set_form("rows@1.0.0");
    let Ok(answer) = req.send().promise.await else {
        return 0;
    };
    let page = answer.get().unwrap().get_page().unwrap();
    page.get_records().unwrap().len()
}

#[test]
fn the_entry_point_makes_the_module_decision_which_needs_person() {
    assert_eq!(maker().key(), "decision");
    assert_eq!(maker().needs(), ["person"]);
}

/// The compiled catalog is `catalog/` byte for byte, and its version fields are well formed.
#[test]
fn the_catalog_of_the_maker_is_the_installed_one() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog");
    let installed = std::fs::read_dir(&folder).unwrap().count();
    assert_eq!(DecisionMaker.catalog().len(), installed);
    for file in DecisionMaker.catalog() {
        let on_disk = std::fs::read(folder.join(file.name)).unwrap();
        assert!(on_disk == file.bytes, "{} differs", file.name);
    }
    let text = std::fs::read(folder.join("commands.json")).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&text).unwrap();
    assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(json["contract_version"], "0.1.0");
}

#[test]
fn without_an_owner_nothing_is_made_or_written() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    LocalSet::new().block_on(&current_thread(), async {
        let why = build(&Start::new(&data, AllBots)).await.err();
        assert_eq!(why.unwrap().kind(), std::io::ErrorKind::NotFound);
    });
    assert!(!data.exists());
}

/// Through the door: a person records and reads it, also after a new start; a bot records and reads nothing.
#[test]
fn a_person_records_and_reads_and_a_bot_does_neither() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let caller = Caller::new("in-process", None);
    LocalSet::new().block_on(&current_thread(), async {
        let start = || Start::new(&data, FixedActor(Actor::Person)).with_owner(owner());
        let mut door = build(&start()).await.unwrap();
        let person = form_source::Client::new(door.bootstrap(&caller).hook);
        assert!(record(&person).await);
        assert_eq!(shown(&person).await, 1);

        let mut again = build(&start()).await.unwrap();
        let person = form_source::Client::new(again.bootstrap(&caller).hook);
        assert_eq!(shown(&person).await, 1);

        let bots = Start::new(&data, AllBots).with_owner(owner());
        let mut door = build(&bots).await.unwrap();
        let bot = form_source::Client::new(door.bootstrap(&caller).hook);
        assert!(!record(&bot).await);
        assert_eq!(shown(&bot).await, 0);
    });
}
