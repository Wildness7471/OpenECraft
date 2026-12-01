# Operations and history

How every change is a typed operation, and how undo, history, branches and batches follow from the operation log.

**In short:** every change is a small, typed record. The log of these records gives undo, history, branches, sync and
revisions.

An operation reads like "set property 812 of object 5,231 to 16 A". It is typed, invertible (it can be undone) and
versioned.

- **Grouping:** a high-level operation, such as inserting a macro, is one transaction. A drag is one undo step.
- **Saved on every operation:** each operation is written to the database in its own transaction the moment it is
  made. There is no Save command, and a crash of the app loses nothing that was done. A drag is written once, when it
  ends.
- **Fast opening:** the current state is saved with every operation, so opening a project never replays the log. A
  long log costs disk space, not speed.
- **Snapshots** mark revisions and branch points. A snapshot stores only the rows that changed since the one before,
  so a project with many revisions stays small.
- **Branches** are forked operation streams, merged after review. Agents work on branches.
- **Batches.** A script, the command line or an MCP agent can open a batch: its operations are applied and saved as
  usual, but recomputing and redrawing wait until the batch ends, and then run once. The editor shows that a batch is
  running and stays responsive. A batch can be one undo step or many, and it ends by itself if its caller goes
  away.

**Full history.** The operation log keeps every operation for the whole life of the project, so people and AI agents
can later see exactly how the project was made. The engine never reads it in normal work; it needs only the current
state.

- Each operation records its author (the client), its time, the front end it came from (editor, command line, MCP
  agent, plugin) and the command that produced it.
- Recent operations stay in `project.oecdb`, for undo and sync. Every operation is also appended, as it is made, to
  the open segment in `history/`; a segment is closed and compressed with zstd after a month or 50 MB. Each segment
  records the hash of the one before it, so a missing or changed segment is noticed.
- Because the history is kept apart from the database, a damaged database can be rebuilt from the daily backup and
  the history (section [Backups and integrity](storage.md#backups-and-integrity)).
- The command line and MCP read it: operations by object, author, front end or time, and the project as it was at
  any moment.
