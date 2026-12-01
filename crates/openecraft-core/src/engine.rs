//! The engine owns a project and changes it only by applying transactions
//! of typed operations (`docs/roadmap/plans/2-3-operations.md`). This is the
//! skeleton: the only operation is `Op::Legacy`, a before / after patch of
//! top-level project fields. No front end uses it yet.

mod log;
mod op;
mod txn;

use std::collections::BTreeMap;

use crate::model::Project;

pub use log::{Entry, Kind, Log};
pub use op::{Change, EngineError, FieldValue, Op, Patch};
pub use txn::{ClientId, Origin, Txn};

pub struct Engine {
    prj: Project,
    log: Log,
    /// Applied transactions of each client, newest last; undo applies their inverse.
    undo: BTreeMap<ClientId, Vec<Txn>>,
    redo: BTreeMap<ClientId, Vec<Txn>>,
}

impl Engine {
    pub fn new(prj: Project) -> Engine {
        Engine { prj, log: Log::default(), undo: BTreeMap::new(), redo: BTreeMap::new() }
    }

    pub fn project(&self) -> &Project {
        &self.prj
    }

    pub fn log(&self) -> &Log {
        &self.log
    }

    /// Applies all ops or none. Returns the sequence number of the log entry, or
    /// `None` for an empty transaction (not logged, redo stays).
    pub fn apply(&mut self, txn: Txn) -> Result<Option<u64>, EngineError> {
        if txn.ops.is_empty() {
            return Ok(None);
        }
        self.run(&txn)?;
        self.redo.remove(&txn.client);
        let seq = self.log.push(Kind::Do, txn.clone());
        self.undo.entry(txn.client).or_default().push(txn);
        Ok(Some(seq))
    }

    pub fn can_undo(&self, client: ClientId) -> bool {
        self.undo.get(&client).is_some_and(|s| !s.is_empty())
    }

    pub fn can_redo(&self, client: ClientId) -> bool {
        self.redo.get(&client).is_some_and(|s| !s.is_empty())
    }

    /// Takes back the last transaction of `client`; `Ok(None)` when there is none.
    /// Fails, leaving everything as it was, when another client changed what it touched.
    /// The step then stays on top of the stack (and so blocks the older ones of this
    /// client) until the other change is undone: the barrier a later rebase may replace.
    pub fn undo(&mut self, client: ClientId, time_ms: u64) -> Result<Option<u64>, EngineError> {
        let Some(txn) = self.undo.get(&client).and_then(|s| s.last()).cloned() else { return Ok(None) };
        let mut inv = txn.inverse();
        inv.time_ms = time_ms;
        self.run(&inv)?;
        self.undo.get_mut(&client).and_then(Vec::pop);
        self.redo.entry(client).or_default().push(txn);
        Ok(Some(self.log.push(Kind::Undo, inv)))
    }

    pub fn redo(&mut self, client: ClientId, time_ms: u64) -> Result<Option<u64>, EngineError> {
        let Some(txn) = self.redo.get(&client).and_then(|s| s.last()).cloned() else { return Ok(None) };
        let mut again = txn.clone();
        again.time_ms = time_ms;
        self.run(&again)?;
        self.redo.get_mut(&client).and_then(Vec::pop);
        self.undo.entry(client).or_default().push(txn);
        Ok(Some(self.log.push(Kind::Redo, again)))
    }

    /// Applies the ops in order; when one fails, puts back the fields the earlier ones
    /// changed (only those are copied, not the whole project).
    fn run(&mut self, txn: &Txn) -> Result<(), EngineError> {
        let mut saved = Vec::new();
        for op in &txn.ops {
            saved.push(op.saved(&self.prj));
            if let Err(e) = op.apply(&mut self.prj) {
                Op::restore(saved.concat(), &mut self.prj);
                return Err(e);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
