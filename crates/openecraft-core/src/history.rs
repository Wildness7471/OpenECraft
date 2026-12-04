//! Undo / redo of a project edited in place: every committed change of the project
//! (from the canvas, the property panel, dialogs, ...) becomes one undo step. A thin
//! wrapper over the [`Engine`]: `track` finds what changed by comparison and applies it
//! as one `Op::Legacy` transaction (`docs/roadmap/plans/2-3-operations.md`).

use crate::engine::{ClientId, Engine, Log, Op, Origin, Patch, Txn};
use crate::model::Project;
use crate::routing3d::glands::{self, Glands};
use crate::structure_boxes;

/// What the fixups after a command did (they are part of its step).
#[derive(Debug, Default, PartialEq)]
pub struct Followed {
    /// Devices that could not follow the structure box they were moved into.
    pub kept: Vec<String>,
    pub glands: Glands,
}

const MAX_STEPS: usize = 200;

pub struct History {
    /// Owns the committed project, the steps and the log.
    engine: Engine,
    /// Ids of the states around the steps, parallel to the engine's stacks (oldest first).
    undo: Vec<u64>,
    redo: Vec<u64>,
    /// Id of the committed state: undo and redo bring back the id of the state they
    /// restore, so a state can be recognised (e.g. the saved one).
    state: u64,
    next_state: u64,
    /// Incremented on every change; used to invalidate caches.
    pub rev: u64,
    /// Recorded with the next steps in the log; the front end sets them.
    pub client: ClientId,
    pub origin: Origin,
    /// The core has no clock on wasm: the front end sets the time of the next steps.
    pub time_ms: u64,
}

impl History {
    pub fn new(prj: &Project) -> History {
        History {
            engine: Engine::new(prj.clone()).with_limit(MAX_STEPS),
            undo: Vec::new(),
            redo: Vec::new(),
            state: 1,
            next_state: 2,
            rev: 1,
            client: ClientId::default(),
            origin: Origin::default(),
            time_ms: 0,
        }
    }

    /// Call once per frame. `can_commit` is false while the user is still dragging
    /// or typing, so that a whole gesture becomes one undo step.
    /// Returns whether a change was committed.
    pub fn track(&mut self, prj: &Project, can_commit: bool) -> bool {
        self.track_as(prj, can_commit, "")
    }

    /// Like [`History::track`], naming the command that made the step in the log.
    pub fn track_as(&mut self, prj: &Project, can_commit: bool, command: &str) -> bool {
        if !can_commit {
            return false;
        }
        let Some(patch) = Patch::between(self.engine.project(), prj) else { return false };
        let txn = Txn::new(self.client, self.origin, command, self.time_ms, vec![Op::Legacy(Box::new(patch))]);
        if self.engine.apply(txn).is_err() {
            return false;
        }
        let state = self.new_state();
        self.undo.push(std::mem::replace(&mut self.state, state));
        if self.undo.len() > MAX_STEPS {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.rev += 1;
        true
    }

    /// Runs `f`, a command, as one transaction named `command`: when it fails `prj` is as it
    /// was and nothing is logged; otherwise the fixups of the structure boxes and cable glands
    /// (and, with `sync_ids`, the ids of new devices) run too, and all of it is one undo step.
    pub fn run<R>(&mut self, prj: &mut Project, origin: Origin, command: &str, sync_ids: bool, f: impl FnOnce(&mut Project) -> Result<R, String>) -> Result<(R, Followed), String> {
        let before = prj.clone();
        let result = match f(prj) {
            Ok(r) => r,
            Err(e) => {
                *prj = before;
                return Err(e);
            }
        };
        if sync_ids {
            prj.sync_device_ids();
        }
        let kept = structure_boxes::follow(prj, self.engine.project());
        let glands = glands::follow(prj, self.engine.project());
        let origin = std::mem::replace(&mut self.origin, origin);
        self.track_as(prj, true, command);
        self.origin = origin;
        Ok((result, Followed { kept, glands }))
    }

    /// Starts over with `prj` (opened or loaded again): undo must not bring back the
    /// project before. `rev` goes on, so that caches are rebuilt.
    pub fn replace(&mut self, prj: &Project, command: &str) {
        self.engine.replace(self.client, self.origin, command, self.time_ms, prj.clone());
        self.undo.clear();
        self.redo.clear();
        self.state = self.new_state();
        self.rev += 1;
    }

    fn new_state(&mut self) -> u64 {
        self.next_state += 1;
        self.next_state - 1
    }

    /// The project as last committed.
    pub fn committed(&self) -> &Project {
        self.engine.project()
    }

    /// The transactions applied so far (steps, undos, redos and rebases), oldest first.
    pub fn log(&self) -> &Log {
        self.engine.log()
    }

    /// Id of the committed state.
    pub fn state(&self) -> u64 {
        self.state
    }

    /// Applies `f` to the project and all undo / redo steps (changes of other users
    /// of a shared project, which undo must not take back).
    pub fn rebase(&mut self, prj: &mut Project, f: impl Fn(&Project) -> Project) {
        self.engine.rebase(self.client, self.origin, self.time_ms, &f);
        // Every state changes: none of them is a state seen before.
        let mut next = self.next_state;
        for id in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            *id = next;
            next += 1;
        }
        self.next_state = next;
        self.state = self.new_state();
        *prj = f(prj);
        self.rev += 1;
    }

    pub fn can_undo(&self) -> bool {
        self.engine.can_undo(self.client)
    }

    pub fn can_redo(&self) -> bool {
        self.engine.can_redo(self.client)
    }

    /// Steps that can be undone (the undo list of the quick access row).
    pub fn undo_steps(&self) -> usize {
        self.engine.undo_steps(self.client)
    }

    pub fn redo_steps(&self) -> usize {
        self.engine.redo_steps(self.client)
    }

    pub fn undo(&mut self, prj: &mut Project) {
        // Fails only when the engine's project was changed behind its back: nothing to undo then.
        if let Ok(Some(_)) = self.engine.undo(self.client, self.time_ms) {
            if let Some(id) = self.undo.pop() {
                self.redo.push(std::mem::replace(&mut self.state, id));
            }
            self.restore(prj);
        }
    }

    pub fn redo(&mut self, prj: &mut Project) {
        if let Ok(Some(_)) = self.engine.redo(self.client, self.time_ms) {
            if let Some(id) = self.redo.pop() {
                self.undo.push(std::mem::replace(&mut self.state, id));
            }
            self.restore(prj);
        }
    }

    /// Sets `prj` to the committed project, keeping the two fields that take no part in comparison.
    fn restore(&mut self, prj: &mut Project) {
        let (floor, cache) = (prj.id_floor, prj.symbol_cache.clone());
        *prj = self.engine.project().clone();
        (prj.id_floor, prj.symbol_cache) = (floor, cache);
        self.rev += 1;
    }
}

#[cfg(test)]
mod tests;
