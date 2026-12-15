//! Rights v1 (SECURITY): every command × every kind of sender, and what each of them reads.
//!
//! Pattern: Table-driven test over the rules, with owners read from the envelopes of a real database. The permit of a
//! run's profile is the receiving end's step (the door `Guarded`): [`Fx::send`] stands in for it with the
//! contract's own `Permit::lists`, so the row "run without the key" proves the order of the two locks, not a lock of ours.
//!
//! NOT tested (DS6b-T2): a sender that is not `Caller::Connection` but has a living link. `fs-interfaces` 0.5.5 has no other
//! `Caller`, so no such context can be built. The rules already refuse it (`no-connection`); the contract version that adds
//! a second `Caller` brings the row here: refused for every command, and reads nothing.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

mod common;

use common::seats::{rules, said, seats};
use common::*;
use fs_interfaces::module::{Applied, Connection, Context, HiddenReason, Refusal, RightsRules};
use fs_interfaces::object::{Budget, Permit};
use fs_module_decision::rules::{NO_CONNECTION, NO_RIGHT, NOT_A_PERSON, NOT_THE_OWNER};
use fs_module_decision::store::{Where, page};
use fs_types::contract_name::{CheckedName, CommandKey};

const UNKNOWN: &str = "urn:uuid:0190a000-0000-7000-8000-0000000000ff";
const OWNED: [&str; 4] = [
    "decision.link",
    "decision.unlink",
    "decision.delete",
    "decision.restore",
];

/// One row: the command, and the refusal of each sender (`None` = allowed).
async fn row(key: &str, want: [Option<&str>; 8]) {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let rules = rules(&fx).await;
    let on = Connection::new();
    let s = seats(&on);
    let record = (key != "decision.record").then_some(d.as_str());
    let senders = [
        &s.own,
        &s.own_run,
        &s.own_bot_run,
        &s.other,
        &s.other_run,
        &s.bot,
        &s.gone,
        &s.never,
    ];
    for (n, (who, want)) in senders.iter().zip(want).enumerate() {
        let got = said(&rules, who, key, record);
        assert_eq!(got.as_deref(), want, "{key}, sender {n}");
    }
}

const YES: Option<&str> = None;
const NP: Option<&str> = Some(NOT_A_PERSON);
const NO: Option<&str> = Some(NOT_THE_OWNER);
const NC: Option<&str> = Some(NO_CONNECTION);

// Columns: owner in person, owner's run, owner's bot run, other person, other's run, bot without run, gone, never tied.

#[tokio::test]
async fn record_is_every_persons_own_act() {
    row("decision.record", [YES, NP, NP, YES, NP, NP, NC, NC]).await;
}

#[tokio::test]
async fn link_unlink_delete_restore_are_the_owners() {
    for key in OWNED {
        row(key, [YES, YES, YES, NO, NO, NP, NC, NC]).await;
    }
}

#[tokio::test]
async fn purge_is_the_owners_in_person() {
    row("decision.purge", [YES, NP, NP, NO, NP, NP, NC, NC]).await;
}

#[tokio::test]
async fn a_foreign_record_answers_like_an_unknown_one_and_no_record() {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let rules = rules(&fx).await;
    let on = Connection::new();
    let s = seats(&on);
    for key in OWNED.into_iter().chain(["decision.purge"]) {
        for record in [Some(d.as_str()), Some(UNKNOWN), Some("nonsense"), None] {
            assert_eq!(said(&rules, &s.other, key, record).as_deref(), NO, "{key}");
        }
        assert_eq!(said(&rules, &s.own, key, Some(UNKNOWN)).as_deref(), NO);
        assert_eq!(said(&rules, &s.own, key, None).as_deref(), NO);
    }
}

#[tokio::test]
async fn a_command_without_a_right_is_refused_and_every_handled_one_has_a_right() {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let rules = rules(&fx).await;
    let on = Connection::new();
    let s = seats(&on);
    for key in ["decision.open", "decision.close", "change.revert", ""] {
        let got = said(&rules, &s.own, key, Some(&d));
        assert_eq!(got.as_deref(), Some(NO_RIGHT), "{key}");
    }
    for key in fx.all.keys() {
        assert_eq!(said(&rules, &s.own, key, Some(&d)), None, "{key}");
    }
}

#[tokio::test]
async fn only_the_owners_seat_reads() {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let rules = rules(&fx).await;
    let on = Connection::new();
    let s = seats(&on);
    let hidden = Some(HiddenReason::NoRight);
    let table = [
        (&s.own, None),
        (&s.own_run, None),
        (&s.own_bot_run, None),
        (&s.other, hidden),
        (&s.other_run, hidden),
        (&s.bot, hidden),
        (&s.gone, hidden),
        (&s.never, hidden),
    ];
    for (n, (who, want)) in table.into_iter().enumerate() {
        for field in ["kind", "text", "organization", "task.1"] {
            assert_eq!(rules.hidden(who, &d, field), want, "sender {n}, {field}");
        }
        let all = Where::default();
        let seen = page(&fx.store, who, &rules, &all, "", 0);
        let shown = usize::from(want.is_none());
        assert_eq!(seen.await.unwrap().records.len(), shown, "sender {n}");
    }
    assert_eq!(rules.hidden(&s.own, UNKNOWN, "text"), hidden);
}

impl Fx {
    /// What a receiving end does: the permit of a run, then the rules, then the handler.
    async fn send(
        &self,
        who: &Context,
        permit: &[&str],
        key: &str,
        record: Option<&str>,
        args: &[(&str, &str)],
    ) -> Result<Applied, String> {
        let keys: Vec<CommandKey> = permit
            .iter()
            .map(|k| CommandKey::parse(k).expect("a command key"))
            .collect();
        let permit = Permit::of(keys, vec![], Budget::default()).unwrap();
        if who.in_a_run() && !permit.lists(key) {
            return Err("outside-profile".into());
        }
        if let Some(why) = said(&rules(self).await, who, key, record) {
            return Err(why);
        }
        self.run_as(who.clone(), key, record, args)
            .await
            .map_err(|r: Refusal| r.detail().to_owned())
    }
}

const MINE: [(&str, &str); 4] = [
    ("kind", "poll"),
    ("text", "Mine"),
    ("procedure", "plurality"),
    ("result", "pass"),
];

#[tokio::test]
async fn a_run_needs_the_key_in_its_profile_and_a_refusal_writes_nothing() {
    let fx = Fx::new().await;
    let on = Connection::new();
    let s = seats(&on);
    let d = fx.send(&s.own, &[], "decision.record", None, &MINE).await;
    let d = d.unwrap().record;
    let at = Some(d.as_str());
    let task = [("task", TASK)];
    let link = "decision.link";
    let bot_records = fx.send(
        &s.own_bot_run,
        &["decision.record"],
        "decision.record",
        None,
        &MINE,
    );
    assert_eq!(bot_records.await.unwrap_err(), NOT_A_PERSON);
    for (who, permit, why) in [
        (&s.own_run, "decision.delete", "outside-profile"),
        (&s.other, link, NOT_THE_OWNER),
        (&s.other_run, link, NOT_THE_OWNER),
        (&s.bot, link, NOT_A_PERSON),
        (&s.never, link, NO_CONNECTION),
    ] {
        let got = fx.send(who, &[permit], link, at, &task).await;
        assert_eq!(got.unwrap_err(), why);
    }
    assert_eq!(fx.count("SELECT count(*) FROM decision_task").await, 0);
    assert_eq!(fx.count("SELECT count(*) FROM objects").await, 1);
    fx.send(&s.own_run, &[link], link, at, &task).await.unwrap();
    assert_eq!(fx.count("SELECT count(*) FROM decision_task").await, 1);
    // In the trash the record still has its owner, and only they purge it, in person.
    fx.send(&s.own, &[], "decision.delete", at, &[])
        .await
        .unwrap();
    let purge = "decision.purge";
    for (who, why) in [(&s.own_run, NOT_A_PERSON), (&s.other, NOT_THE_OWNER)] {
        let got = fx.send(who, &[purge], purge, at, &[]).await;
        assert_eq!(got.unwrap_err(), why);
    }
    assert_eq!(fx.count("SELECT count(*) FROM objects").await, 1);
    fx.send(&s.own, &[], purge, at, &[]).await.unwrap();
    assert_eq!(fx.count("SELECT count(*) FROM objects").await, 0);
}

#[tokio::test]
async fn a_page_neither_shows_nor_counts_what_somebody_else_wrote_down() {
    let fx = Fx::new().await;
    let on = Connection::new();
    let s = seats(&on);
    let record = async |who: &Context| {
        let made = fx.send(who, &[], "decision.record", None, &MINE).await;
        made.unwrap().record
    };
    let first = record(&s.own).await;
    let foreign = record(&s.other).await;
    let last = record(&s.own).await;
    let rules = rules(&fx).await;
    let all = Where::default();
    // A page of one: the foreign record fills no place and no cursor names it.
    let one = page(&fx.store, &s.own, &rules, &all, "", 1).await.unwrap();
    let two = page(&fx.store, &s.own, &rules, &all, &one.next, 1);
    let two = two.await.unwrap();
    assert_eq!(two.next, "");
    let mut seen = [one.records[0].id.clone(), two.records[0].id.clone()];
    let mut want = [first, last];
    seen.sort();
    want.sort();
    assert_eq!(seen, want);
    let theirs = page(&fx.store, &s.other, &rules, &all, "", 1)
        .await
        .unwrap();
    assert_eq!(theirs.records.len(), 1);
    assert_eq!(theirs.records[0].id, foreign);
    assert!(theirs.next.is_empty(), "no cursor says that there is more");
    assert!(theirs.total.is_none() && theirs.estimate.is_none());
}
