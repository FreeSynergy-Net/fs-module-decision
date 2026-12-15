//! Recording, task links and the trash against a real database, and the declaration file.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

mod common;

use std::sync::Arc;

use common::*;
use fs_module::{CommandKind, read_commands};
use fs_module_decision::command::handlers;
use fs_module_decision::kind::standard;
use fs_module_decision::rules::person_only;
use fs_module_decision::store::Where;
use fs_types::contract_name::CheckedName;

const COMMANDS: &str = include_str!("../../../catalog/commands.json");

const BASE: [(&str, &str); 3] = [
    ("kind", "poll"),
    ("text", "Which day?"),
    ("procedure", "plurality"),
];

async fn refused(fx: &Fx, args: &[(&str, &str)]) -> String {
    fx.run("decision.record", None, args)
        .await
        .unwrap_err()
        .detail()
        .to_owned()
}

#[tokio::test]
async fn a_procedure_must_be_the_kinds_and_take_its_arguments() {
    let fx = Fx::new().await;
    let with = |kind, procedure| {
        vec![
            ("kind", kind),
            ("text", "x"),
            ("procedure", procedure),
            ("result", "pass"),
        ]
    };
    assert_eq!(
        refused(&fx, &with("admission", "majority")).await,
        "kind-unknown"
    );
    for (kind, procedure) in [
        ("date-poll", "majority"),
        ("poll", "availability"),
        ("poll", "zzz"),
    ] {
        let said = refused(&fx, &with(kind, procedure)).await;
        assert_eq!(said, "procedure-not-of-this-kind");
    }
    let mut args = with("resolution", "majority");
    args.push(("argument.threshold-percent", "66"));
    assert_eq!(refused(&fx, &args).await, "procedure-arguments");
    let mut args = with("resolution", "supermajority");
    assert_eq!(refused(&fx, &args).await, "procedure-arguments");
    args.push(("argument.threshold-percent", "10"));
    assert_eq!(refused(&fx, &args).await, "procedure-arguments");
    assert_eq!(fx.count("SELECT count(*) FROM objects").await, 0);
    args.pop();
    args.push(("argument.threshold-percent", "66"));
    fx.run("decision.record", None, &args).await.unwrap();
    assert_eq!(fx.count("SELECT value FROM decision_argument").await, 66);
}

#[tokio::test]
async fn a_record_says_either_pass_or_fail_or_the_winners_and_names_nobody() {
    let fx = Fx::new().await;
    let said = |extra: &[(&'static str, &'static str)]| [&BASE[..], extra].concat();
    assert_eq!(refused(&fx, &BASE).await, "result-or-winners");
    let both = said(&[("result", "pass"), ("winner.1", "a")]);
    assert_eq!(refused(&fx, &both).await, "result-or-winners");
    assert_eq!(
        refused(&fx, &said(&[("winner.2", "a")])).await,
        "winners-malformed"
    );
    let twice = said(&[("winner.1", "a"), ("winner.2", "a")]);
    assert_eq!(refused(&fx, &twice).await, "winners-malformed");
    for name in ["creator", "voter", "survey", "roll", "effect_refused"] {
        let args = said(&[("result", "pass"), (name, "x")]);
        assert_eq!(refused(&fx, &args).await, "argument-unknown", "{name}");
    }
    assert_eq!(fx.count("SELECT count(*) FROM objects").await, 0);
    let args = said(&[("winner.1", "fri"), ("winner.2", "sat")]);
    fx.run("decision.record", None, &args).await.unwrap();
    assert_eq!(fx.count("SELECT count(*) FROM decision_winner").await, 2);
}

#[tokio::test]
async fn tasks_are_linked_once_and_pages_are_narrowed() {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let on = Some(d.as_str());
    let task = [("task", TASK)];
    fx.run("decision.link", on, &task).await.unwrap();
    fx.run("decision.link", on, &task).await.unwrap();
    assert_eq!(fx.count("SELECT count(*) FROM decision_task").await, 1);
    let seeing = Seeing("");
    let found = |w: Where| async {
        let w = w;
        fx.page(&seeing, &w).await.records.len()
    };
    let one = |f: fn(&mut Where, String), v: &str| {
        let mut w = Where::default();
        f(&mut w, v.to_owned());
        w
    };
    assert_eq!(found(one(|w, v| w.task = Some(v), TASK)).await, 1);
    assert_eq!(found(one(|w, v| w.about = Some(v), GROUP)).await, 1);
    assert_eq!(found(one(|w, v| w.kind = Some(v), "resolution")).await, 1);
    assert_eq!(found(one(|w, v| w.kind = Some(v), "poll")).await, 0);
    assert_eq!(found(one(|w, v| w.survey = Some(v), GROUP)).await, 0);
    fx.run("decision.unlink", on, &task).await.unwrap();
    assert_eq!(found(one(|w, v| w.task = Some(v), TASK)).await, 0);
}

#[tokio::test]
async fn trash_restore_purge() {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let on = Some(d.as_str());
    fx.run("decision.link", on, &[("task", TASK)])
        .await
        .unwrap();
    assert!(
        fx.run("decision.purge", on, &[]).await.is_err(),
        "not in the trash"
    );
    fx.run("decision.delete", on, &[]).await.unwrap();
    assert!(
        fx.run("decision.link", on, &[("task", TASK)])
            .await
            .is_err()
    );
    let trashed = fx.page(&Seeing(""), &Where::default()).await;
    assert_eq!(trashed.records.len(), 0);
    fx.run("decision.restore", on, &[]).await.unwrap();
    fx.run("decision.delete", on, &[]).await.unwrap();
    fx.run("decision.purge", on, &[]).await.unwrap();
    for table in ["decision_decision", "decision_task", "objects"] {
        let sql = format!("SELECT count(*) FROM {table}");
        assert_eq!(fx.count(&sql).await, 0, "{table}");
    }
}

#[test]
fn declared_is_handled_and_open_and_close_are_not_declared() {
    let declared = read_commands(COMMANDS, |_| CommandKind::Record).unwrap();
    let mut keys: Vec<&str> = declared.iter().map(|c| c.key.as_str()).collect();
    keys.sort_unstable();
    let all = handlers(Arc::new(standard().unwrap())).unwrap();
    assert_eq!(keys, all.keys().collect::<Vec<_>>());
    assert!(!keys.contains(&"decision.open") && !keys.contains(&"decision.close"));
}

#[tokio::test]
async fn record_refuses_a_command_that_names_a_record() {
    let fx = Fx::new().await;
    let d = fx.decision().await;
    let args = [&BASE[..], &[("result", "pass")]].concat();
    let got = fx.run("decision.record", Some(&d), &args).await;
    assert_eq!(got.unwrap_err().detail(), "record-not-expected");
    assert_eq!(fx.count("SELECT count(*) FROM objects").await, 1);
}

#[test]
fn the_declaration_says_human_only_for_exactly_the_persons_own_commands() {
    let mut said: Vec<&str> = COMMANDS
        .split("\"capability\": \"")
        .skip(1)
        .filter(|part| part.contains("\"human_only\": true"))
        .filter_map(|part| part.split('"').next())
        .collect();
    said.sort_unstable();
    let mut want: Vec<&str> = person_only().collect();
    want.sort_unstable();
    assert_eq!(said, want);
    assert_eq!(want, ["decision.purge", "decision.record"]);
}
