//! Save as a project folder beside the window (roadmap 3.14).
//!
//! A job of the runner writes the project as it is now into the new folder; the session stays on
//! its place of before until the folder is whole ([`Session::save_as_beside`]). Then it moves there
//! ([`Session::move_to`]).
//!
//! - What the folder of before lacks is folded into it first, as for a Save as on the window's thread.
//! - The edits made meanwhile go into the journal of the folder of before, so that a crash loses none.
//!   At the move they become lines of the journal of the new folder too, and the next fold writes them.
//! - A second job gives the manifest its name ([`NewFolder::finish_within`]) once the project may move: until then the
//!   folder is no project and no other program opens it. Of one that could not be written whole, or named within a
//!   minute, the files of the job are removed, no others, and the session stays where it was.
//! - Files another program changed in the folder of before are read first ([`Session::settle_foreign`]), so that the
//!   new folder has them.
//! - The session does not move while an edit is open, a job changes the files of its folder, or it
//!   answers other programs. What replaces or leaves the project waits ([`Session::finish_save_as`]).

mod new_folder;

use super::folding::{Folded, Folding};
use super::*;
use new_folder::NewFolder;
use openecraft_core::engine::Txn;
use openecraft_core::fsys::FileSystem;
use openecraft_jobs::Handle;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long the job tries to give the manifest its name while another program holds it (a sync client, a virus scanner)
/// or the share does not answer.
const PATIENCE: Duration = Duration::from_secs(60);
/// How long the window waits for that: once where the project stays ([`Session::finish_fold`]), and where it is left
/// ([`Session::finish_save_as`]).
pub(super) const STAYING: Duration = Duration::from_millis(500);
const LEAVING: Duration = Duration::from_secs(5);

/// The new folder of a Save as.
pub(super) struct Place {
    manifest: PathBuf,
    folder: Arc<NewFolder>,
    /// The project ID it gets.
    id: String,
    /// The last step of the history the job writes, then the last one in `steps`.
    step: u64,
    /// The steps made since, which the new folder lacks: the log of the history keeps few.
    steps: Vec<(u64, Txn)>,
    /// Some of them are missing here.
    gap: bool,
}

/// A Save as whose files are written: a job gives the manifest its name, then the project moves. Meanwhile the folder of
/// before is written as ever.
pub(super) struct Naming {
    place: Place,
    written: Arc<Project>,
    /// The revision of `written`.
    rev: u64,
    job: Handle<Result<(), String>>,
    /// The window waited for it already ([`STAYING`]).
    waited: bool,
}

impl Place {
    /// Takes the steps of `history` made since the last time.
    pub(super) fn note(&mut self, history: &History) {
        let entries = history.log().entries();
        let last = entries.last().map_or(0, |e| e.seq);
        let fresh = &entries[entries.partition_point(|e| e.seq <= self.step)..];
        // The log starts anew with a replacement.
        self.gap |= last < self.step || fresh.first().is_some_and(|e| e.seq > self.step + 1);
        self.steps.extend(fresh.iter().map(|e| (e.seq, local::step_txn(e))));
        self.step = last;
    }
}

/// A Save as asked for.
pub(super) struct Due {
    place: Place,
    /// The fold into the folder of before was started, or was not needed.
    folded: bool,
}

/// Writes `prj` into `folder`, all but the name of its manifest. After an error nothing of it is left.
fn write_new(folder: &Arc<NewFolder>, manifest: &Path, prj: &Project) -> Result<ProjectFolderStore, String> {
    let fs: Fs = folder.clone();
    let dir = manifest.parent().unwrap_or(Path::new(""));
    let free = is_free(&*fs, dir).map_err(|e| openecraft_i18n::tr_fmt!("Cannot read {}: {}", dir.display(), openecraft_i18n::io_error(&e)));
    // One that is not free is refused there.
    free.and_then(|_| ProjectFolderStore::create_in(&fs, manifest, prj)).inspect_err(|_| folder.clear())
}

/// Whether the folder `dir` is empty or missing; an error when it cannot be read.
fn is_free(fs: &dyn FileSystem, dir: &Path) -> std::io::Result<bool> {
    match fs.list(dir) {
        Ok(entries) => Ok(entries.is_empty()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e),
    }
}

impl Session {
    /// Saves the project as the project folder of the manifest `path` beside the window; the project
    /// moves there once the folder is written, and [`Session::take_saved_as`] tells what came of it.
    /// False, with nothing done, where the caller has to save itself: without a runner, for another kind of
    /// file or a place where something is already, with an edit open, for a branch, a session that
    /// follows a host, and where files of the folder have to be read or written first.
    pub fn save_as_beside(&mut self, path: &str) -> bool {
        self.take_merged();
        let manifest = PathBuf::from(path);
        let here = self.runner.is_some() && self.on_branch.is_none() && self.guest.is_none() && self.unhosted.is_none();
        let settled = !self.files_held() && !self.lost && self.foreign.is_none() && !self.has_open_ops() && !self.is_saving();
        if !here || !settled || !layout::is_manifest(&manifest) || self.stored_at.as_ref() == Some(&manifest) || !manifest.parent().is_some_and(|dir| is_free(&*self.file_system(), dir).unwrap_or(false)) {
            return false;
        }
        // A project of its own, as `Session::id_for_save` has it.
        let before = &self.prj.info.id;
        let id = if self.file_name.is_none() && !before.is_empty() { before.clone() } else { openecraft_core::uuid::v7() };
        self.saved_as = None;
        let folder = Arc::new(NewFolder::new(self.file_system(), &manifest));
        self.save_as_due = Some(Due { place: Place { manifest, folder, id, step: 0, steps: Vec::new(), gap: false }, folded: false });
        self.start_save_as();
        true
    }

    /// Starts the Save as asked for once no fold is written and no edit is open.
    pub(super) fn start_save_as(&mut self) {
        if self.folding.is_some() || self.has_open_ops() {
            return;
        }
        let Some(mut due) = self.save_as_due.take() else { return };
        self.feed_journal();
        if !due.folded {
            due.folded = true;
            if self.unfolded() && self.foreign.is_none() {
                self.save_as_due = Some(due);
                self.fold_beside();
                // Written already (a runner without threads), or not started: go on.
                if self.folding.is_none() {
                    self.start_save_as();
                }
                return;
            }
        }
        if self.foreign.is_some() {
            // Where the project may change: [`Session::serve_clients`], [`Session::finish_fold`].
            self.save_as_due = Some(due);
            return;
        }
        let mut place = due.place;
        place.step = self.history.log().entries().last().map_or(0, |e| e.seq);
        let mut prj = self.history.committed().clone();
        prj.info.id.clone_from(&place.id);
        let committed = Arc::new(prj);
        let runner = self.runner.clone().unwrap_or_else(Runner::inline);
        if let Some(drawings) = &self.drawings {
            // The job reads those of the pages not loaded from the folder of before.
            drawings.set_folding(true);
        }
        let (folder, manifest, written) = (place.folder.clone(), place.manifest.clone(), committed.clone());
        let writer = self.writer.lend();
        let lang = openecraft_i18n::lang();
        let job = runner.start("", move |_| {
            let store = openecraft_i18n::with_lang(lang, || write_new(&folder, &manifest, &written));
            let result = store.map(|store| (store, openecraft_core::store::Saved::default(), 0));
            Folded { result: result.map_err(Into::into), seq: None, writer, saved: false }
        });
        self.folding = Some(Folding::of_place(job, committed, self.history.rev, place));
        self.take_folded();
    }

    /// The Save as that waits for the files another program changed, once the fold before it kept them.
    pub(super) fn save_as_for_foreign(&mut self) -> Option<Due> {
        self.save_as_due.take_if(|due| due.folded && self.foreign.is_some())
    }

    /// The Save as `due` goes on after [`Session::settle_foreign`]; it fails when the files could not be read.
    pub(super) fn save_as_settled(&mut self, due: Due) {
        if self.foreign.is_none() || self.has_open_ops() {
            self.save_as_due = Some(due);
            return;
        }
        let why = self.foreign_unread();
        self.not_saved_as(why);
    }

    /// Why the files another program changed could not be read.
    fn foreign_unread(&self) -> String {
        let file = self.stored_at.as_deref().unwrap_or(Path::new("")).display().to_string();
        self.save_error.clone().unwrap_or_else(|| openecraft_i18n::tr_fmt!("Cannot write {}: {}", file, openecraft_i18n::tr("another program changed it")))
    }

    /// The manifest a Save as beside the window writes, until the project moved there.
    pub fn saving_to(&self) -> Option<&Path> {
        let place = self.save_as_due.as_ref().map(|due| &due.place).or_else(|| self.folding.as_ref()?.place()).or_else(|| Some(&self.naming.as_ref()?.place));
        place.map(|place| place.manifest.as_path())
    }

    /// Refuses what needs the folder of the project while it is saved to another.
    pub(super) fn not_moving(&self) -> Result<(), String> {
        if self.saving_to().is_some() { Err(openecraft_i18n::tr("The project is being saved.").into()) } else { Ok(()) }
    }

    /// Whether the project may not move to the folder of its Save as now.
    pub(super) fn stays_for_now(&self) -> bool {
        self.serving || self.has_open_ops() || self.files_held()
    }

    /// What came of [`Session::save_as_beside`], once: the file the project is in now, or why it is
    /// still where it was.
    pub fn take_saved_as(&mut self) -> Option<Result<String, String>> {
        self.saved_as.take()
    }

    /// The files of the Save as are written, or could not be: a job gives the manifest its name, or removes what a job
    /// that ended with a panic left.
    pub(super) fn placed(&mut self, place: Place, written: Arc<Project>, rev: u64, result: Result<(), String>) {
        let runner = self.runner.clone().unwrap_or_else(Runner::inline);
        let folder = place.folder.clone();
        if let Err(why) = result {
            runner.start::<_, ()>("", move |_| folder.clear());
            return self.not_saved_as(why);
        }
        // No wait in the browser, see `replace_in`.
        let patience = self.save_as_patience.unwrap_or(if self.fs.is_some() { Duration::ZERO } else { PATIENCE });
        let lang = openecraft_i18n::lang();
        let cleaner = runner.clone();
        let job = runner.start("", move |_| {
            let named = openecraft_i18n::with_lang(lang, || folder.finish_within(patience));
            if named.is_err() {
                // Nobody waits for it: a share that does not answer may take long for every file.
                cleaner.start::<_, ()>("", move |_| folder.clear());
            }
            named
        });
        self.naming = Some(Naming { place, written, rev, job, waited: false });
    }

    fn not_saved_as(&mut self, why: String) {
        self.saved_as = Some(Err(if why.is_empty() { openecraft_i18n::tr("Cancelled").into() } else { why }));
    }

    /// Notes the steps made since a Save as started ([`Place::note`]).
    pub(super) fn note_steps(&mut self) {
        let place = self.folding.as_mut().and_then(Folding::place_mut).or_else(|| Some(&mut self.naming.as_mut()?.place));
        if let Some(place) = place {
            place.note(&self.history);
        }
    }

    /// Moves the project once the manifest has its name and nothing keeps the project where it is.
    pub(super) fn take_named(&mut self) {
        if self.naming.as_ref().is_some_and(|naming| naming.job.is_over()) && self.folding.is_none() && self.foreign.is_none() && !self.stays_for_now() {
            self.move_named();
        }
    }

    fn move_named(&mut self) {
        let Some(naming) = self.naming.take() else { return };
        match naming.job.take() {
            Some(Outcome::Done(Ok(()))) if self.foreign.is_some() => {
                // The copy is a project already.
                let (copy, why) = (naming.place.manifest.display().to_string(), self.foreign_unread());
                self.not_saved_as(openecraft_i18n::tr_fmt!("{} was written without what another program changed, and the project stays where it was: {}", copy, why));
            }
            Some(Outcome::Done(Ok(()))) => {
                let (path, mark) = (naming.place.manifest.display().to_string(), self.file_system().barrier());
                self.move_to(naming.place, naming.written, naming.rev, mark);
                self.saved_as = Some(Ok(path));
            }
            Some(Outcome::Done(Err(why)) | Outcome::Failed(why)) => self.not_saved_as(why),
            Some(Outcome::Cancelled) | None => self.not_saved_as(String::new()),
        }
    }

    /// Waits up to `limit` for the manifest to get its name and moves the project then, with an edit still open committed
    /// before. False where it is not over, or there is none.
    pub(super) fn finish_naming(&mut self, limit: Duration) -> bool {
        let Some(naming) = &mut self.naming else { return false };
        if !naming.job.is_over() {
            if std::mem::replace(&mut naming.waited, true) && limit <= STAYING {
                return false;
            }
            let start = std::time::Instant::now();
            while !naming.job.is_over() {
                if start.elapsed() >= limit {
                    return false;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        if self.has_open_ops() {
            self.commit(true);
        }
        if self.naming.is_none() || self.folding.is_some() {
            return true;
        }
        if self.foreign.is_some() {
            // The new folder gets what another program changed in the folder of before.
            let naming = self.naming.take();
            self.settle_foreign();
            self.naming = naming;
        }
        self.move_named();
        true
    }

    /// Before the project is left or replaced: waits for the files of a Save as beside the window, without a limit as for
    /// a fold, and up to [`LEAVING`] for the name of its manifest. False when it has none yet. Its job goes on; leaving now, the new folder lacks the edits made since it started, which the
    /// folder of before has.
    pub fn finish_save_as(&mut self) -> bool {
        self.finish_fold();
        if self.finish_naming(LEAVING) {
            self.finish_fold();
        }
        self.naming.is_none()
    }

    /// The last Save as beside the window failed, and nobody took that yet ([`Session::take_saved_as`]).
    pub fn save_as_failed(&self) -> bool {
        matches!(self.saved_as, Some(Err(_)))
    }

    /// The project is left: it does not move any more.
    pub(super) fn leave_naming(&mut self) {
        if self.naming.take().is_some() {
            self.not_saved_as(String::new());
        }
    }

    /// The project goes on in the folder of `place`, which holds `written`: the project of the revision
    /// `rev`. The steps made since are written into its journal and folded into its files.
    fn move_to(&mut self, mut place: Place, written: Arc<Project>, rev: u64, mark: u64) {
        self.feed_journal();
        if self.unfolded_since != Some(0) && !self.journal.as_ref().is_some_and(|j| j.is_read_only()) {
            // The journal of the folder of before has every step: nothing waits for its files. One that cannot be
            // written leaves them to the fold of its host.
            self.unfolded_since = None;
        }
        // With the last steps of its guests.
        self.leave_host();
        place.note(&self.history);
        let same = self.history.rev == rev;
        self.take_project_id(place.id.clone());
        self.file_name = Some(place.manifest.display().to_string());
        self.work_on_copy();
        let mut base = Arc::unwrap_or_clone(written);
        base.go_on_as(&self.prj.working_copy());
        let from = self.drawings.take();
        // Another program may host the folder of a share by now, or do so before this one can: it gets the steps.
        let resend = place.steps.iter().filter(|(_, txn)| local::sent(txn)).map(|(step, txn)| (*step, local::named(txn.clone()))).collect();
        // An edit open since the manifest has its name kept the project here, and another program was faster.
        let touched = place.folder.is_touched();
        self.attach(from, Some(base), resend);
        // A folder this session wrote first is no older project.
        self.agree_raise();
        if touched && self.unhosted.is_none() {
            self.read_again();
        } else if same {
            // The state of the moment: the file system confirms the folder like every fold.
            self.unconfirmed = Some((self.history.state(), mark));
            self.poll_disk();
            return;
        }
        // No state of the project is in the files; the fold compares the whole project.
        self.saved = None;
        if self.guest.is_some() {
            return;
        }
        // Lines without those before them would be replayed over the files after a crash: the folder of before has them all.
        if !place.gap && !place.steps.is_empty() {
            self.record_steps(place.steps, false);
        }
        (self.unfolded_since, self.last_edit) = (Some(0), 0);
        if self.unfolded() && self.foreign.is_none() {
            self.fold_beside();
        }
    }

    /// The files of the folder the project moved to may have changes of another program: they are read before a fold, or
    /// now for a session that follows it.
    fn read_again(&mut self) {
        let (Some(base), Some(manifest)) = (self.stored.clone(), self.stored_at.clone()) else { return };
        if self.guest.is_none() {
            self.foreign = Some(Foreign { base, files: 0, unread: true });
            return;
        }
        let dir = manifest.parent().unwrap_or(Path::new(""));
        let seq = openecraft_core::store::journal::folded_seq(&*self.file_system(), dir).unwrap_or(0);
        match (self.folder(&manifest).and_then(|folder| folder.load()), &mut self.guest) {
            (Ok(loaded), Some(joined)) => joined.reload(seq, loaded.project),
            (Err(e), _) => self.refused.push(e),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
