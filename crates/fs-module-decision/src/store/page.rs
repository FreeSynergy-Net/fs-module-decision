//! Reading decisions: one page, newest first, narrowed by `survey`, `task`, `about`, `kind` (SECURITY).
//!
//! Pattern: Query Object over the Repository; what may be seen is the `RightsRules` handed in. A record with ANY hidden
//! field is left out whole, and nothing counts what was left out: no total, and the cursor is a record that was shown.

use fs_interfaces::module::{Context, Page, RecordView, Refusal, RightsRules, Value};
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{
    get_id, get_int, get_opt_int, get_opt_text, get_text, id_text, id_value, parse_id, text,
};

use super::{Store, layer};
use crate::refuse::bad;

/// What a page is narrowed by; every part that is set must match.
#[derive(Clone, Debug, Default)]
pub struct Where {
    /// The survey of the decision (IRI).
    pub survey: Option<String>,
    /// A linked task (IRI).
    pub task: Option<String>,
    /// What the decision is about (IRI).
    pub about: Option<String>,
    /// The kind word.
    pub kind: Option<String>,
}

const LIMIT: usize = 50;

/// The columns read, by the field name they are shown as; the first column is the id.
const FIELDS: [&str; 11] = [
    "kind",
    "text",
    "creator",
    "organization",
    "about_kind",
    "about",
    "procedure",
    "survey",
    "result",
    "effect_refused",
    "roll",
];

async fn list(c: &Conn<'_>, id: &str, sql: &str, field: &str) -> Result<Vec<Value>, Refusal> {
    let rows = c.query(sql, vec![text(id)]).await.map_err(layer)?;
    (1..)
        .zip(&rows)
        .map(|(n, r): (u32, _)| {
            Ok(Value::new(
                &format!("{field}.{n}"),
                &get_text(r, 0).map_err(layer)?,
            ))
        })
        .collect()
}

/// The values of one record: its columns, then dates, arguments, winners and tasks.
async fn values(c: &Conn<'_>, id: &str) -> Result<Vec<Value>, Refusal> {
    let sql = format!(
        "SELECT {}, start_date, end_date FROM decision_decision WHERE id = ?",
        FIELDS.join(", ")
    );
    let rows = c.query(&sql, vec![text(id)]).await.map_err(layer)?;
    let mut out = Vec::new();
    for r in &rows {
        for (i, field) in FIELDS.iter().enumerate() {
            if let Some(v) = get_opt_text(r, i).map_err(layer)? {
                out.push(Value::new(field, &v));
            }
        }
        for (i, field) in [(FIELDS.len(), "start_date"), (FIELDS.len() + 1, "end_date")] {
            if let Some(ms) = get_opt_int(r, i).map_err(layer)? {
                out.push(Value::new(field, &ms.to_string()));
            }
        }
    }
    let args = "SELECT name, value FROM decision_argument WHERE decision = ? ORDER BY name";
    for r in &c.query(args, vec![text(id)]).await.map_err(layer)? {
        let name = format!("argument.{}", get_text(r, 0).map_err(layer)?);
        out.push(Value::new(
            &name,
            &get_int(r, 1).map_err(layer)?.to_string(),
        ));
    }
    let winners = "SELECT choice FROM decision_winner WHERE decision = ? ORDER BY position";
    out.extend(list(c, id, winners, "winner").await?);
    let tasks = "SELECT task FROM decision_task WHERE decision = ? ORDER BY task";
    out.extend(list(c, id, tasks, "task").await?);
    Ok(out)
}

async fn read(
    c: &Conn<'_>,
    who: &Context,
    rules: &dyn RightsRules,
    wanted: &Where,
    cursor: &str,
    limit: usize,
) -> Result<Page, Refusal> {
    let mut sql = String::from(
        "SELECT d.id FROM decision_decision d JOIN objects o ON o.id = d.id WHERE o.deleted IS NULL",
    );
    let mut params = Vec::new();
    let narrow = [
        (" AND d.survey = ?", &wanted.survey),
        (" AND d.about = ?", &wanted.about),
        (" AND d.kind = ?", &wanted.kind),
        (
            " AND EXISTS (SELECT 1 FROM decision_task t WHERE t.decision = d.id AND t.task = ?)",
            &wanted.task,
        ),
    ];
    for (clause, value) in narrow {
        if let Some(v) = value {
            sql.push_str(clause);
            params.push(text(v));
        }
    }
    if !cursor.is_empty() {
        let after = parse_id(cursor).ok_or_else(|| bad("cursor-unknown"))?;
        sql.push_str(" AND d.id < ?");
        params.push(id_value(after));
    }
    sql.push_str(" ORDER BY d.id DESC");
    let mut page = Page::default();
    let mut last = String::new();
    for r in &c.query(&sql, params).await.map_err(layer)? {
        let id = id_text(get_id(r, 0).map_err(layer)?);
        let record = format!("urn:uuid:{id}");
        let values = values(c, &id).await?;
        if values
            .iter()
            .any(|v| rules.hidden(who, &record, &v.path).is_some())
        {
            continue;
        }
        if page.records.len() == limit {
            page.next = last;
            break;
        }
        let mut view = RecordView::default();
        view.id = record;
        view.values = values;
        page.records.push(view);
        last = id;
    }
    Ok(page)
}

/// One page of what `who` may see. `cursor` is empty at the start; `limit` 0 = 50.
///
/// # Errors
/// `cursor-unknown`, or the store is unavailable.
pub async fn page(
    store: &Store,
    who: &Context,
    rules: &dyn RightsRules,
    wanted: &Where,
    cursor: &str,
    limit: u32,
) -> Result<Page, Refusal> {
    let limit = match usize::try_from(limit).unwrap_or(LIMIT) {
        0 => LIMIT,
        n => n.min(LIMIT),
    };
    let c = store.layer().begin().await.map_err(layer)?;
    let out = read(&c, who, rules, wanted, cursor, limit).await;
    c.finish(Ok(())).await.map_err(layer)?;
    out
}
