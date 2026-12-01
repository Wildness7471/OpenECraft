//! Operations. `Legacy` is the interim one: what snapshot comparison finds.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::Project;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Legacy(Box<Patch>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum EngineError {
    /// Names a project field the engine does not know.
    UnknownField(String),
    /// The field is not what the op expects (changed by someone else).
    Stale(String),
    /// A value does not fit the field.
    BadValue(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EngineError::UnknownField(n) => write!(f, "unknown project field {n}"),
            EngineError::Stale(n) => write!(f, "project field {n} changed meanwhile"),
            EngineError::BadValue(n) => write!(f, "bad value for project field {n}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// One changed top-level field of the project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub field: String,
    pub before: Value,
    pub after: Value,
}

/// The changed top-level fields of a project, with their old and new values.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Patch {
    pub changes: Vec<Change>,
}

/// The one list of the fields of `Project` (all but `id_floor` and `symbol_cache`,
/// whose `PartialEq` is always true, as `history.rs` relies on). The destructuring
/// has no `..`, so a new model field does not compile until it is listed here.
macro_rules! project_fields {
    ($($f:ident),* $(,)?) => {
        #[cfg(test)]
        const FIELDS: &[&str] = &[$(stringify!($f)),*];

        fn changed(a: &Project, b: &Project) -> Vec<&'static str> {
            let Project { $($f: _,)* id_floor: _, symbol_cache: _ } = a;
            let mut out = Vec::new();
            $(if a.$f != b.$f { out.push(stringify!($f)); })*
            out
        }

        fn get(p: &Project, field: &str) -> Result<Value, EngineError> {
            match field {
                $(stringify!($f) => serde_json::to_value(&p.$f).map_err(|_| EngineError::BadValue(field.into())),)*
                _ => Err(EngineError::UnknownField(field.into())),
            }
        }

        fn set(p: &mut Project, field: &str, v: &Value) -> Result<(), EngineError> {
            match field {
                $(stringify!($f) => {
                    p.$f = serde_json::from_value(v.clone()).map_err(|_| EngineError::BadValue(field.into()))?;
                    Ok(())
                })*
                _ => Err(EngineError::UnknownField(field.into())),
            }
        }
    };
}

project_fields!(
    format, info, pages, sections, parts, import_sources, devices, layout, cables, wire_numbering, potentials,
    wire_defaults, wire_colors, wire_settings, strips, plugs, plc_cards, plc, revisions, harnesses, symbols, forms,
    report_blocks, configuration, template, marking, fluid, pct_loops, languages, wiring_marks, mounting_marks,
    preplanning, structures, page_templates, layers, workflow, baselines, review, inspection, electrical,
    property_db, field, subprojects, model_options, xref, check_settings, integration, next_id,
);

impl Patch {
    /// The patch from `before` to `after`; `None` exactly when the projects are equal.
    pub fn between(before: &Project, after: &Project) -> Option<Patch> {
        let changes: Vec<Change> = changed(before, after)
            .into_iter()
            .map(|f| Change { field: f.into(), before: get(before, f).unwrap_or_default(), after: get(after, f).unwrap_or_default() })
            .collect();
        (!changes.is_empty()).then_some(Patch { changes })
    }

    pub fn inverse(&self) -> Patch {
        Patch {
            changes: self
                .changes
                .iter()
                .rev()
                .map(|c| Change { field: c.field.clone(), before: c.after.clone(), after: c.before.clone() })
                .collect(),
        }
    }

    fn apply(&self, p: &mut Project) -> Result<(), EngineError> {
        for c in &self.changes {
            if get(p, &c.field)? != c.before {
                return Err(EngineError::Stale(c.field.clone()));
            }
            set(p, &c.field, &c.after)?;
        }
        Ok(())
    }
}

impl Op {
    pub fn inverse(&self) -> Op {
        match self {
            Op::Legacy(p) => Op::Legacy(Box::new(p.inverse())),
        }
    }

    pub(super) fn apply(&self, p: &mut Project) -> Result<(), EngineError> {
        match self {
            Op::Legacy(patch) => patch.apply(p),
        }
    }
}

#[cfg(test)]
mod tests;
