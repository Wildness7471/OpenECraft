# Plan 3.26: Operation journal

Roadmap item [3.26](../phase-3-project-file.md#3-26) (operation journal), with the history of
[3.15](../phase-3-project-file.md#3-15). Design: [ADR 0015](../../adr/0015-json-project-store.md),
[ADR 0002](../../adr/0002-operations-write-path.md), [operations.md](../../architecture/operations.md#operations-and-history),
[storage.md](../../architecture/storage.md#backups-and-integrity). Lane C. Cited code is `arch/next` at `0f05c9ad`,
read and not run. **Assumption** marks what was not verified in code.

## Goal and done-when

Every operation is safe on disk within milliseconds, the project's files are written in the background, and a save
costs what changed, not what the project holds.

1. **Nothing lost.** A kill right after an operation loses nothing on reopening (kill test).
2. **No waiting.** The UI thread never waits for the journal or a fold (a test with a slow disk).
3. **Saves by what changed.** A fold writes only the files the folded operations touched, and its time does not grow
   with the project (benchmark at 500, 2,000 and 5,000 pages).
4. **Foreign changes.** A replay over files that git changed meanwhile is merged or asked, never applied blindly.
5. **History.** Folded operations land in `history/`, committed to git, and two branches that both edited merge
   their history without a conflict.

## Current state (`arch/next`)

- **Engine** `crates/openecraft-core/src/engine.rs`: `Engine::apply(Txn)` applies all ops of a transaction or none and
  returns its sequence number; `Log` and `Entry` (`engine/log.rs`) keep applied transactions in memory for undo and
  are `Serialize`. Nothing of the log is written to disk.
- **Operations** `engine/op.rs`: `Op::Typed(TypedOp)` addresses objects by ID; `Op::Legacy(Patch)` is the interim
  snapshot diff, counted by the `legacy_writes.txt` ratchet; `Rebase` and `ReplaceProject` mark foreign changes and
  opens. 2.3 PR 14 and 15 (#106, #107, lane A) type the last areas.
- **Saves** `store.rs`: `ProjectStore::commit(&Changeset)`, with `Changeset::between(old, new)` comparing the whole
  project (`storage::split_since`), which is why even an unchanged save grows with the project (415 to 538 ms at
  2,000 pages, [storage.md](../../architecture/storage.md#speed-of-the-storage-layer)).
- **Save journal** `storage/folder.rs` (`.oecp-save`): the files of one save are written beside the old ones, a journal
  names them, then they are renamed, so a save is all or nothing.

## Target

```text
Plant A/
  journal/                       local, not in git
    12-2026-12-03-a1b2.jsonl     the open segment: one transaction per line
    folded.json                  last folded sequence number and the hashes of the files it produced
  history/                       committed to git
    12/2026-12-03-a1b2.jsonl     folded transactions of client 12 in one editing session
```

### Journal lines

One line per transaction, JSON, appended by a writer thread and flushed per transaction:

```json
{"seq": 4711, "client": "12", "time": "2026-12-03T14:05:09.120Z", "front_end": "editor", "command": "move_symbol", "ops": [{"set": {"id": "12.88", "prop": "pos", "old": [100, 80], "new": [120, 80]}}]}
```

- **Final values:** an op holds the new value (and the old one for undo and history), never a delta, so applying a
  line twice gives the same result and a replay is idempotent.
- **Torn last line:** a line without its newline or that does not parse, at the end of a segment, is from a crash
  and is ignored; anywhere else it is an error that `check` reports.
- **Legacy patches:** while `Op::Legacy` exists the line holds its patch; the ratchet keeps them few, and the spine
  rule deletes them.

### Folding

- After an idle time (2 s, a setting), on Save and on close, the writer folds: the transactions since the last fold
  name the objects they touched, the store maps objects to files (plan [3.25](3-25-readable-files.md)), and only
  those files are written, through the save journal. `Changeset::between` is no longer needed for saves.
- The same atomic save writes `journal/folded.json`: the last folded sequence number and the hashes of the files.
- Folded lines are appended to the client's history segment for this editing session and dropped from the journal.

### Opening and replay

1. Read `folded.json`. If the files still have the hashes it names (checked through the open cache's folder
   listing), replay the journal lines after its sequence number.
2. If files changed meanwhile (a `git pull`, a branch switch, an agent's edit), replay through the engine: an op whose
   `old` value no longer matches is `Stale`. Stale ops that touch different properties are merged; the rest are shown
   per object and property and the user decides.
3. A branch switch while the project is open is the same case: the editor folds first, then follows the files.

### History

- A segment per client and editing session (`history/<client>/<date>-<session>.jsonl`), appended only by that
  session, so two branches never append to the same file and merges never conflict.
- Plain JSON lines in the working tree; git compresses them.
- Each segment starts with the hash of the segment it follows (on the same client), so a missing or changed segment
  is found; the segments of several branches form a tree, as commits do.
- Library item revisions are history entries: the op that changes an item records its new and previous hash.
- Privacy: author names and deleted content are in the history; exports without history and a clean-up command (3.15)
  remove them where a project is handed on.

### Other front ends

- **Shared session:** only the host journals ([ADR 0008](../../adr/0008-network-share-collaboration.md)); a takeover
  replays the old host's journal after the lock on `.session` is released.
- **Browser:** the same files in OPFS, written by a worker through a synchronous access handle (**assumption:** the
  handle's flush is durable enough; measured in PR 5).

## Steps (each a pull request: buildable, tested, editor, CLI/MCP and website work as before)

**PR 1 (M). Journal writer.** The line format, a writer thread fed by the engine through a channel, segments, the
torn-line rule. Tests: lines round-trip, a torn last line is ignored, the UI thread never blocks on a slow writer.

**PR 2 (M). Fold from operations.** Objects touched → files, the fold through the save journal with `folded.json`,
idle time, Save and close. Tests: a fold writes only touched files, equal files to a full save, a kill in the middle
of a fold.

**PR 3 (M). Replay.** Open with replay, the hash check, the merge of stale ops and the dialog per property. Tests: kill
after an op, replay over files changed by git, idempotent replay.

**PR 4 (M). History.** Segments per client and session, hash chain, library revisions as entries; 3.15 builds its
queries, undo across sessions and the clean-up command on it. Tests: two branches merge their history without a
conflict, a changed segment fails the chain.

**PR 5 (S). Browser and shares.** OPFS through a worker; the host-only journal of a shared session. Tests in the web
build; the takeover test of 5.11 uses it.

**PR 6 (S). Benchmark.** Save cost at 500, 2,000 and 5,000 pages before and after; results into
[storage.md](../../architecture/storage.md#speed-of-the-storage-layer). Done-when 3.

## Order and parallelism

- After the last pull request of 2.3 (the typed operations; lane A's #106 and #107 first), 3.24, 3.28 and plan 3.25
  PR 1 to 3 (the files a fold writes). PR 1 to 3 in order, PR 4 after PR 2, PR 5 and 6 last.
- 3.3 with 3.27 (pages on demand, open cache) and 3.29 (git in the editor) build on it.

## Risks

- **Flush cost on Windows and shares:** a flush per transaction may cost milliseconds. The writer batches lines that
  arrive within a few milliseconds; measured in PR 6.
- **History size in git:** every edit stays forever. JSON lines compress well in git; the clean-up command removes
  old detail where a team wants it.
- **Clock skew:** times come from each computer; order is by sequence number per client, never by time.

## Tests per step

PR 1: round trip, torn line, slow writer. PR 2: only touched files, equal to a full save, kill in a fold. PR 3: kill
after an op, replay over changed files, idempotence. PR 4: merge of two branches' history, broken chain. PR 5: web
build, host-only journal. PR 6: the benchmark. Every PR: `cargo test --workspace`, both clippy lines, glyph and
catalog tests.

## Open questions for the maintainer

1. **Durability:** flush per transaction to the operating system (survives a crash of the app) or also to the disk
   (survives a power cut, costs milliseconds)? Proposed: to the operating system per transaction, to the disk at
   every fold and at most every second.
2. **Idle time** before a fold: 2 s proposed.
3. **Segment length:** one segment per editing session, or also a new one per day of a long session? Proposed: per
   session and day.
