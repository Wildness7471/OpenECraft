# Operations and history

How every change is a typed operation, and how undo, history, branches and batches follow from the operation log.

**In short:** every change is a small, typed record. The log of these records gives undo, history, branches, sync and
revisions.

An operation reads like "set property 812 of object 5,231 to 16 A". It is typed, invertible (it can be undone) and
versioned.

- **Grouping:** a high-level operation, such as inserting a macro, is one transaction. A drag is one undo step.
- **Journalled on every operation:** each operation is appended to the operation journal the moment it is made, so
  a crash of the app loses nothing that was done. A drag is written once, when it ends. The project's files follow
  in batches, after 2 s without an edit, at most every 10 s, and at once on Save, close, a branch switch, before a
  git command of the editor and when the pre-commit hook asks ([ADR 0015](../adr/0015-json-project-store.md)).
- **Fast opening:** the files hold the current state, so opening a project replays at most the few operations of the
  journal not yet folded into them. A long history costs disk space, not speed.
- **Snapshots** mark revisions and branch points. A snapshot is the list of file hashes at that moment and keeps only
  the files that changed, once each, so a project with many revisions stays small.
- **Branches** are forked operation streams, merged after review. Agents work on branches.
- **Batches.** A script, the command line or an MCP agent can open a batch: its operations are applied and saved as
  usual, but recomputing and redrawing wait until the batch ends, and then run once. The editor shows that a batch is
  running and stays responsive. A batch can be one undo step or many, and it ends by itself if its caller goes
  away.

**Full history.** The operation log keeps every operation for the whole life of the project, so people and AI agents
can later see exactly how the project was made. The engine never reads it in normal work; it needs only the current
state.

- Each operation records its author (the client), its time, the front end it came from (editor, command line, MCP
  agent, plugin) and the command that produced it. Each transaction also carries the writer's sequence number, which
  never restarts (not on open, not on a replacement of the project), and the ID of the editing session, so the order
  of the operations of all clients can be rebuilt from the history, and the version of the operation format, so old
  lines are upgraded when read ([versions.md](versions.md)).
- Every operation is appended, as it is made, to the operation journal (`journal/`), which also serves undo and
  sync; once its operations are folded into the project's files, they move to `history/`, which is part of the
  project and committed to git: plain JSON lines (git compresses them), one segment per client, editing session and day
  (`history/<client>/<date>-<session>.jsonl`, the date in UTC), so two branches never append to the same file. Each
  segment records the hash of the segment it follows, so a missing or changed segment is noticed. The runs of the
  command line and MCP of one client append to one segment per day, not one per run.
- Revisions of library items are history entries too: the operation that changes an item records its new hash and
  the hash it was made from. A library folder shared by several projects keeps a `history/` of its own.
- Because the history is kept beside the project's data files, a damaged file can be rebuilt from the daily backup
  and the history (section [Backups and integrity](storage.md#backups-and-integrity)).
- The command line and MCP read it: operations by object, author, front end or time, and the project as it was at
  any moment.

## Undo in shared sessions

Resolves [AG-23](coverage.md#ag-23-undo-in-shared-sessions).

Each client has its own undo stack of its own operation groups (a transaction, a drag, a batch counted as one if it
asked for that). Undo never rewinds the log; it is a new operation by the same client.

1. The client asks the host to undo group *g* (the top of its stack). In a solo session the host is the local engine,
   so one code path serves all modes.
2. The host keeps, in memory, the sequence number of the last operation that wrote each (object, property) and each
   structural fact (existence, parent, link). *g* can be undone when every one of those still carries the sequence
   number of *g*'s own write. A later write of the same client is above *g* in its stack and is undone first, so it
   cannot be the reason.
3. If so, the host applies the inverse of *g* as a new group, marked `undo of g` in the log and the history, and
   broadcasts it like any operation. Redo works the same way.
4. If not, the host **refuses the whole group** and tells the author which objects and properties were changed
   since, and by whom ([E-20-007](../eplan-reference/20-collaboration.md)). The stack is unchanged. The user may
   choose *undo the rest*, which applies the inverse of the unchanged part as a new group.
5. Inverses of structural operations: undoing a creation is refused when other operations have since edited the
   object or attached children to it; undoing a deletion recreates the object under its old ID, which is always free,
   and a name that now clashes is merged by the rules of [object-model.md](object-model.md#object-model); undoing an
   allocation releases the number (section [Allocation](#allocation)).

Rights are those of the inverse operations; an agent undoes its own work like a person. The check runs where
operations are ordered, so two undo requests at once are decided in sequence and cannot both succeed on the same
property.

## Allocation

Resolves [AG-13](coverage.md#ag-13-numbering-and-allocation).

A number or name that follows a pattern, such as a device tag, a page number, a terminal number, a cable tag or a PLC
address, is **allocated**, not typed. The pattern is a **numbering scheme** (library `schemes/numbering`), and the
state of its counters is project data.

| Part | Content |
| --- | --- |
| Group | One per kind of target (device, terminal, cable, page, connection, PLC address, fluid tag), selected by object kind and function definition patterns with wildcards; groups are ordered and the first that matches wins ([E-25-010](../eplan-reference/25-numbering.md)) |
| Format | A format expression of the result: the fixed parts, the identifier letters from the standard's table (`schemes/item-numbers`, [E-25-039](../eplan-reference/25-numbering.md)) and `counter` |
| Scope | A format expression that gives the **scope key** the counter is kept per, such as the structure identifier plus the identifier letters, the page, or empty for the whole project |
| Counter | Start, step, width, and for addresses a unit (bit, byte) with the address functions of [properties.md](properties.md#address-functions) |
| Reuse | `never`, or `fill gaps`: a freed value is taken again |
| Order | For offline runs, a sort expression over the targets |

**Counter state.** The numbering area of the project (`data/numbering.json`) has one entry per (group, scope key):
`next` and `lowest_free`. It changes only through operations, so it is undone, synchronised and logged like data.

**Allocating.** An operation that needs a value carries a placeholder (`auto`, group). The host, which puts
operations in order ([collaboration.md](collaboration.md)), replaces it in the same transaction: it takes
`lowest_free` (with *fill gaps*) or `next`, and **checks the value against the name index** of the scope; a value in
use, because someone typed it, is skipped. The counter is therefore never trusted alone, and a clash cannot occur.
Two people inserting at once get consecutive values. Allocation is a lookup in the name index: O(log n). Offline
edits that need a value are resolved when they are replayed on reconnect.

**Freeing.** Deleting an object or renaming it away lowers `lowest_free` of its scope when the value fits the
scheme's format; no pool of values is stored, because the free values are the gaps in the name index.

**Online numbering** ([E-25-031](../eplan-reference/25-numbering.md)) is the placeholder in every insert, paste and
macro insert. **Pasted copies** choose per paste *keep* or *allocate*; allocate runs the group of each copied object.
**Fluid and PLC** numbering use the same groups ([E-17-015](../eplan-reference/17-fluid-process.md),
[E-10-086](../eplan-reference/10-plc-bus.md), [E-10-087](../eplan-reference/10-plc-bus.md)); a placed point taking over
an unplaced one is an operation that moves the value, not an allocation.

**Numbering run (offline).** Renumbering a selection (an object set, as for scoped checks in
[queries.md](queries.md#checks)), by a scheme, in an order, from a start with a step, is a batch:

1. *Preview.* The run computes the final assignment of all targets and lists (object, old, new), marking what
   changes ([E-25-028](../eplan-reference/25-numbering.md)). No operation is made.
2. *Apply.* The assignment is applied as one transaction and one undo step. Uniqueness is checked on the final state,
   so two objects may swap values; a run whose result would clash is refused whole, with the list.
3. Page renumbering, terminals, cables and devices use the same run with their groups
   ([E-25-054](../eplan-reference/25-numbering.md), [E-25-066](../eplan-reference/25-numbering.md),
   [E-08-085](../eplan-reference/08-terminals-plugs.md), [E-09-031](../eplan-reference/09-cables.md)).

**Connections.** A numbering run writes the number on the definition point of a connection, placing one where there is none
([Connections and definition points](domain-model.md#connections-and-definition-points), [AG-02](../roadmap/decisions.md#d-ag02)).

## Revisions

Resolves [AG-07](coverage.md#ag-07-revision-data-project-comparison-and-verification-of-an-incoming-project).
Comparison is in [queries.md](queries.md#comparison).

A revision is a record, not only a snapshot.

| Record kind | Fields |
| --- | --- |
| `revision` | ID, index (text with a sort key), name, comment, date, author (client), snapshot ID, state (`draft`, `released`), reference flag |
| `revision_page` | Revision, page ID, index, description, reason, user, date; one record per modified page or layout space |

- **Release** ([E-19-026](../eplan-reference/19-revisions.md)) is one operation: it makes the snapshot, sets the state
  and, with the reference flag, the project's reference copy. Pages changed afterwards are drafts of the next
  revision by comparison with that snapshot.
- **Records of `revision_page` are filled** from the comparison with the previous snapshot, so a page needs no manual
  marking; the user edits only index, description and reason
  ([E-19-053](../eplan-reference/19-revisions.md), [E-19-054](../eplan-reference/19-revisions.md)). A project property
  gives the highest index ([E-19-028](../eplan-reference/19-revisions.md)).
- **Revision overview and page revision data** are reports (report blocks, [queries.md](queries.md#report-blocks))
  over these two kinds, so they update and can be frozen like any report
  ([E-19-055](../eplan-reference/19-revisions.md)).
- Reference projects are read-only archives of a revision, with creator and date in their project record.
