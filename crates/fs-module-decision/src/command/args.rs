//! Reading the arguments of a command.
//!
//! Pattern: Adapter – flat named texts to typed values; an unknown or doubled name is refused.

use std::collections::BTreeMap;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::codec::parse_id;
use fs_objects::v5::{Conn, envelope};
use fs_types::{BasicValue, ObjectId, Reference, Revision};

use crate::refuse::{bad, not_found};
use crate::store::layer;

pub(super) struct Args<'a>(BTreeMap<&'a str, &'a str>);

impl<'a> Args<'a> {
    /// The arguments, all of which `known` accepts.
    pub(super) fn of(sent: &'a Stamped, known: fn(&str) -> bool) -> Result<Self, Refusal> {
        let mut out = BTreeMap::new();
        for a in &sent.command().what.args {
            if !known(&a.path) {
                return Err(bad("argument-unknown"));
            }
            if out.insert(a.path.as_str(), a.text.as_str()).is_some() {
                return Err(bad("argument-twice"));
            }
        }
        Ok(Self(out))
    }

    pub(super) fn get(&self, name: &str) -> Option<&'a str> {
        self.0.get(name).copied()
    }

    /// The reference under `name` in its canonical form, if given.
    pub(super) fn reference(&self, name: &str) -> Result<Option<String>, Refusal> {
        self.get(name).map(reference).transpose()
    }

    /// `(rest of the name, value)` of every argument that starts with `prefix`.
    pub(super) fn under(&self, prefix: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
        self.0
            .iter()
            .filter_map(move |(k, v)| Some((k.strip_prefix(prefix)?, *v)))
    }
}

pub(super) fn reference(text: &str) -> Result<String, Refusal> {
    Reference::parse(text)
        .map(|r| r.canonical())
        .map_err(|_| bad("argument-not-a-reference"))
}

/// The record of the command.
pub(super) fn record(sent: &Stamped) -> Result<ObjectId, Refusal> {
    let text = sent
        .command()
        .what
        .record
        .as_deref()
        .ok_or_else(not_found)?;
    parse_id(text.strip_prefix("urn:uuid:").unwrap_or(text)).ok_or_else(not_found)
}

/// The revision to compare with: what the caller saw, else what the row says now.
pub(super) async fn expected(
    c: &Conn<'_>,
    sent: &Stamped,
    id: ObjectId,
) -> Result<Revision, Refusal> {
    if let Some(seen) = &sent.command().what.expect {
        return seen
            .wire()
            .parse()
            .map(Revision)
            .map_err(|_| bad("expect-not-a-revision"));
    }
    let state = envelope::state(c, id).await.map_err(layer)?;
    Ok(Revision(state.ok_or_else(not_found)?.rev))
}
