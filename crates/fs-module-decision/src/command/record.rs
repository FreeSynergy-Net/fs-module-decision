//! `decision.record`: a decision taken elsewhere, written down. No survey, no effect.
//!
//! Pattern: Command; the kind and the procedure object say what fits (Strategy in a Registry).
//! Who wrote it down is the sender (envelope owner). Nobody is named as proposer or voter by an argument.

use std::collections::BTreeSet;
use std::sync::Arc;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::codec::{id_value, int, opt_int, opt_text, text};
use fs_objects::v5::{Conn, envelope, new_id};
use fs_tally::{Arguments, DecisionMethod, Registry};
use fs_types::{ObjectId, Utc};

use super::args::Args;
use super::unit::Script;
use crate::kind::DecisionKinds;
use crate::refuse::bad;
use crate::store::{ARGUMENT, DECISION, WINNER, layer};

fn known(name: &str) -> bool {
    matches!(
        name,
        "kind" | "text" | "organization" | "about" | "about_kind" | "procedure" | "result"
    ) || matches!(name, "start_date" | "end_date")
        || name.starts_with("argument.")
        || name.starts_with("winner.")
}

pub(super) struct Record {
    pub kinds: Arc<DecisionKinds>,
    pub procedures: Arc<Registry<dyn DecisionMethod>>,
}

impl Record {
    /// R3 and package point 5: the word is one of the kind's, and its object takes the arguments.
    fn procedure(
        &self,
        kind: &str,
        args: &Args<'_>,
    ) -> Result<(String, Vec<(String, i64)>), Refusal> {
        let kind = self.kinds.get(kind).ok_or_else(|| bad("kind-unknown"))?;
        let word = args
            .get("procedure")
            .ok_or_else(|| bad("procedure-missing"))?;
        if !kind.procedures().contains(&word) {
            return Err(bad("procedure-not-of-this-kind"));
        }
        let method = self
            .procedures
            .get(word)
            .ok_or_else(|| bad("procedure-unknown"))?;
        let mut given = Arguments::new();
        let mut rows = Vec::new();
        for (name, value) in args.under("argument.") {
            let value: i64 = value.parse().map_err(|_| bad("argument-not-a-number"))?;
            given = given.with(name, value);
            rows.push((name.to_owned(), value));
        }
        method
            .check_arguments(&given)
            .map_err(|_| bad("procedure-arguments"))?;
        Ok((word.to_owned(), rows))
    }
}

/// The winners in the order of their numbers 1, 2, ...; no gap, none empty or twice.
fn winners<'a>(args: &Args<'a>) -> Result<Vec<&'a str>, Refusal> {
    let given: Vec<_> = args.under("winner.").collect();
    let mut seen = BTreeSet::new();
    (1..=given.len())
        .map(|n| {
            let n = n.to_string();
            given
                .iter()
                .find(|(k, _)| *k == n)
                .map(|(_, v)| *v)
                .filter(|v| !v.trim().is_empty() && seen.insert(*v))
                .ok_or_else(|| bad("winners-malformed"))
        })
        .collect()
}

fn moment(args: &Args<'_>, name: &str) -> Result<Option<i64>, Refusal> {
    args.get(name)
        .map(|t| Utc::parse(t).map(|u| u.millis()))
        .transpose()
        .map_err(|_| bad("argument-not-a-time"))
}

impl Script for Record {
    const KEY: &'static str = "decision.record";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        if sent.command().what.record.is_some() {
            return Err(bad("record-not-expected"));
        }
        let args = Args::of(sent, known)?;
        let kind = args.get("kind").ok_or_else(|| bad("kind-missing"))?;
        let (procedure, arguments) = self.procedure(kind, &args)?;
        let motion = args
            .get("text")
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| bad("text-missing"))?;
        let winners = winners(&args)?;
        let result = args.get("result");
        if result.is_some_and(|r| r != "pass" && r != "fail") {
            return Err(bad("result-not-pass-or-fail"));
        }
        if result.is_some() != winners.is_empty() {
            return Err(bad("result-or-winners"));
        }
        let about = args.reference("about")?;
        let about_kind = args.get("about_kind").filter(|k| !k.is_empty());
        if about.is_some() != about_kind.is_some() {
            return Err(bad("about-needs-its-kind"));
        }
        let (start, end) = (moment(&args, "start_date")?, moment(&args, "end_date")?);
        if start.zip(end).is_some_and(|(s, e)| s > e) {
            return Err(bad("end-before-start"));
        }
        let organization = args.reference("organization")?;

        let now = sent.at().millis();
        let id = new_id(now).map_err(layer)?;
        envelope::insert(c, id, "Decision", motion, sent.who().person(), now)
            .await
            .map_err(layer)?;
        let row = vec![
            id_value(id),
            text(kind),
            text(motion),
            opt_text(None),
            opt_text(organization.as_deref()),
            opt_text(about_kind),
            opt_text(about.as_deref()),
            text(&procedure),
            opt_text(None),
            opt_text(None),
            opt_int(start),
            opt_int(end),
            opt_text(result),
            opt_text(None),
        ];
        c.insert(&DECISION, row).await.map_err(layer)?;
        for (name, value) in &arguments {
            let row = vec![id_value(id), text(name), int(*value)];
            c.insert(&ARGUMENT, row).await.map_err(layer)?;
        }
        for (n, winner) in (1_i64..).zip(&winners) {
            let row = vec![id_value(id), int(n), text(winner)];
            c.insert(&WINNER, row).await.map_err(layer)?;
        }
        Ok(id)
    }
}
