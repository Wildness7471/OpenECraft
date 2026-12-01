//! The log of applied transactions (undo and redo are entries too).

use serde::{Deserialize, Serialize};

use super::txn::Txn;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub seq: u64,
    pub txn: Txn,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Log {
    entries: Vec<Entry>,
}

impl Log {
    // shortcut: unbounded in memory, until the log is persisted and trimmed
    pub(super) fn push(&mut self, txn: Txn) -> u64 {
        let seq = self.entries.len() as u64 + 1;
        self.entries.push(Entry { seq, txn });
        seq
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests;
