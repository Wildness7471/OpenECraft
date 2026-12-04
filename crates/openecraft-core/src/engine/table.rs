//! The typed operation over the side tables and settings of a project that are no objects
//! with a hidden id of their own: the page sections, the cross reference settings and the
//! structure definitions. A table is replaced as a whole and carries what it was (the
//! op's inverse and the check against a change that came in between). The variants of
//! [`Table`] are serialised by name and must never be renamed; a new table is a new variant.

use serde::{Deserialize, Serialize};

use crate::model::*;

use super::object::TypedOp;
use super::op::{EngineError, FieldValue, Patch};

macro_rules! tables {
    ($($V:ident($T:ty) => $f:ident),* $(,)?) => {
        /// The value of one table of the project.
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Table {
            $($V($T)),*
        }

        impl Table {
            /// The name of the project field (the area of a change set).
            pub fn name(&self) -> &'static str {
                match self { $(Table::$V(_) => stringify!($f)),* }
            }

            /// The same table of `p` now.
            fn current(&self, p: &Project) -> Table {
                match self { $(Table::$V(_) => Table::$V(p.$f.clone())),* }
            }

            fn put(&self, p: &mut Project) {
                match self { $(Table::$V(v) => p.$f = v.clone()),* }
            }

            /// The table of a changed field; `None` for a field without a table.
            fn of_field(v: &FieldValue) -> Option<Table> {
                match v {
                    $(FieldValue::$f(v) => Some(Table::$V(v.clone())),)*
                    _ => None,
                }
            }
        }
    };
}

tables!(
    Sections(Vec<Section>) => sections,
    CrossRefs(CrossRefs) => xref,
    Structures(structure::Structures) => structures,
    // The counter of hidden ids: what creates an object takes the next one (undo gives it back, as the history always did).
    NextId(u64) => next_id,
);

/// The table ops that make `patch` (changes of project fields); `None` when a field of it
/// has no table.
pub fn table_ops(patch: &Patch) -> Option<Vec<TypedOp>> {
    patch.changes.iter().map(|c| Some(TypedOp::SetTable { before: Table::of_field(&c.before)?, after: Table::of_field(&c.after)? })).collect()
}

/// Puts `after` in place of `before`, which must be what the project holds.
pub(super) fn apply(p: &mut Project, before: &Table, after: &Table) -> Result<(), EngineError> {
    if before.name() != after.name() {
        return Err(EngineError::Invalid("a table op must keep its table".into()));
    }
    if before.current(p) != *before {
        return Err(EngineError::Stale(before.name().into()));
    }
    after.put(p);
    Ok(())
}
