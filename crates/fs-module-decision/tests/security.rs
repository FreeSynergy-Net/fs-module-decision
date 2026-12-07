//! Rule R1, the rules that are not decided, what a page gives away, and the three kinds.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

mod common;

use common::*;
use fs_interfaces::module::{Ask, RightsRules};
use fs_interfaces::object::{Command, ConditionSpec, Keyed, Object, ObjectRef};
use fs_module_decision::effect::{OUTSIDE_COMMANDS, effect_of};
use fs_module_decision::kind::{AiRule, Decided, DecisionKind, standard};
use fs_module_decision::rules::{DecisionRules, NOT_DECIDED};
use fs_module_decision::store::{Where, page};
use fs_types::Utc;

/// A kind of a test whose effect is the keys given; it declares only `member.add`.
struct Acting(&'static [&'static str]);

impl Keyed for Acting {
    fn key(&self) -> &'static str {
        "acting"
    }
}

impl DecisionKind for Acting {
    fn electorate(&self, _about: &ObjectRef) -> ConditionSpec {
        ConditionSpec::default()
    }

    fn ai(&self) -> AiRule {
        AiRule::Never
    }

    fn procedures(&self) -> &[&str] {
        &["majority"]
    }

    fn commands(&self) -> &[&str] {
        &["group.member.add"]
    }

    fn effect(&self, _decided: &Decided<'_>) -> Vec<Command> {
        self.0
            .iter()
            .map(|key| Command::new("Group", "Add", key))
            .collect()
    }
}

async fn effect(keys: &'static [&'static str]) -> (Result<usize, String>, i64) {
    let mut kinds = standard().unwrap();
    kinds.register(Box::new(Acting(keys))).unwrap();
    let fx = Fx::with(kinds).await;
    let args = [
        ("kind", "acting"),
        ("text", "x"),
        ("procedure", "majority"),
        ("result", "pass"),
    ];
    let d = fx.run("decision.record", None, &args).await.unwrap().record;
    assert_eq!(
        fx.count("SELECT count(effect_refused) FROM decision_decision")
            .await,
        0,
        "recording has no effect"
    );
    let about = ObjectRef::new("Group", GROUP);
    let decided = Decided::new(&about, &[], &[]);
    let got = effect_of(&fx.store, id(&d), &Acting(keys), &decided)
        .await
        .map(|all| all.len())
        .map_err(|r| r.detail);
    let sql =
        "SELECT count(*) FROM decision_decision WHERE effect_refused = 'effect-outside-commands'";
    (got, fx.count(sql).await)
}

#[tokio::test]
async fn r1_a_declared_effect_is_handed_on() {
    assert_eq!(effect(&["group.member.add"]).await, (Ok(1), 0));
}

#[tokio::test]
async fn r1_one_command_outside_hands_nothing_on_and_the_refusal_is_recorded() {
    let said = (Err(OUTSIDE_COMMANDS.to_owned()), 1);
    assert_eq!(effect(&["group.delete"]).await, said);
    assert_eq!(effect(&["group.member.add", "group.delete"]).await, said);
}

#[tokio::test]
async fn r1_only_the_kind_of_the_record_acts() {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let about = ObjectRef::new("Group", GROUP);
    let decided = Decided::new(&about, &[], &[]);
    let got = effect_of(&fx.store, id(&d), &Acting(&["group.member.add"]), &decided).await;
    assert_eq!(got.unwrap_err().detail, "kind-is-not-the-records");
}

#[tokio::test]
async fn while_the_rights_are_not_decided_nobody_does_or_sees_anything() {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let who = context();
    for key in fx.all.keys() {
        let ask = Ask::new(&who, key, Some(&d), Utc::from_millis(2_000));
        let said = DecisionRules.may(&ask);
        assert!(!said.is_allowed(), "{key}");
        assert_eq!(said, fs_interfaces::module::Verdict::deny(NOT_DECIDED));
    }
    assert!(
        fx.page(&DecisionRules, &Where::default())
            .await
            .records
            .is_empty()
    );
}

#[tokio::test]
async fn a_page_leaves_a_hidden_record_out_and_counts_nothing_of_it() {
    let fx = Fx::new().await;
    let first = fx.decision().await;
    let second = fx.decision().await;
    let third = fx.decision().await;
    let task = [("task", TASK)];
    fx.run("decision.link", Some(&second), &task).await.unwrap();
    // The record with a task is the hidden one.
    let rules = Seeing("task.1");
    let who = context();
    let all = Where::default();
    let one = page(&fx.store, &who, &rules, &all, "", 1).await.unwrap();
    assert_eq!(one.records.len(), 1);
    assert!(one.total.is_none() && one.estimate.is_none());
    let two = page(&fx.store, &who, &rules, &all, &one.next, 1)
        .await
        .unwrap();
    assert!(two.next.is_empty(), "nothing visible is left");
    let mut seen = [one.records[0].id.clone(), two.records[0].id.clone()];
    let mut want = [first, third];
    seen.sort();
    want.sort();
    assert_eq!(seen, want);
}

#[test]
fn the_three_kinds() {
    let kinds = standard().unwrap();
    let procedures = fs_tally::methods();
    let about = ObjectRef::new("Group", GROUP);
    for (key, ai, leaf) in [
        ("resolution", AiRule::Never, "group.member"),
        ("poll", AiRule::IfSwitchedOn, "survey.invited"),
        ("date-poll", AiRule::Never, "survey.invited"),
    ] {
        let kind = kinds.get(key).unwrap();
        assert_eq!(kind.ai(), ai, "{key}");
        assert_eq!(kind.electorate(&about).kind, leaf, "{key}");
        assert!(!kind.electorate(&about).is_bound(), "{key}");
        assert!(
            kind.procedures()
                .iter()
                .all(|p| procedures.get(p).is_some())
        );
        assert!(kind.commands().is_empty() && kind.carries().is_empty());
        assert!(kind.effect(&Decided::new(&about, &[], &[])).is_empty());
        assert!(kind.roll().is_none());
    }
    let group = kinds.get("resolution").unwrap().electorate(&about);
    assert_eq!(group.args[0].text, about.id());
}
