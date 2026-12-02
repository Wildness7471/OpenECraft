# ADR 0016: Object locks in shared sessions

| | |
| --- | --- |
| **Status** | Accepted 2026-12-02 |
| **Roadmap item** | [0.19](../roadmap/phase-0-decisions.md#0-19) |

## Context

Today the project server locks whole pages and the project-wide data (`crates/openecraft-core/src/collab.rs`): two
people cannot edit the same page at once. The target design ([collaboration.md](../architecture/collaboration.md))
lets everyone edit everything, decides conflicts per property (the later edit wins and both users are told) and keeps
hard locks only for bulk operations and released revisions. That loses work silently when two people change the same
object, and engineers expect to see that someone else is working on a device.

With [ADR 0015](0015-json-project-store.md) every operation passes through one engine that alone writes the files.
A lock can therefore belong to an object, not to a file: two people may edit different symbols of the same page while
the engine writes the page file with both changes.

## Decision

- **The writer holds the locks.** The engine that orders operations (the app, the host of a shared session, the
  server) keeps a lock table in memory: ObjectId, holder (client number), kind, start and lease. Locks are not
  written to the project files.
- **Taken when an edit starts.** Starting a drag, a grip, a text edit or a property dialog asks for a lock on the
  objects it changes; the editor starts the edit only when the lock is granted. A user can also reserve objects for
  longer work. A lock ends when the edit ends, when its holder disconnects, or when its lease runs out without a
  heartbeat (30 s).
- **What it covers.** The object itself and the children it owns (a device's functions, a cable's cores, a wire's
  definition points). Locking a page locks its own properties, not the objects on it.
- **Refused operations.** An operation that touches an object locked by another client is rejected with the holder's
  name. Others see locked objects marked in their colour of presence.
- **Bulk operations** (renumbering, a macro update, an import) take the locks of every object they touch at once or
  are refused with the list of holders. Released revisions stay write-protected.
- **Without a session** (offline edits replayed later, branches, git merges) there is nothing to lock: the rule per
  property of collaboration.md decides, and the user is told.

## Consequences

- Positive: two people never overwrite each other's edit of the same object; much finer than today's page locks;
  independent of how the files are split.
- Positive: the same lock table serves agents ([5.14](../roadmap/phase-5-co-authoring.md#5-14)) and sections held by a
  subproject.
- Negative: a lock request is a round trip to the writer before an edit starts (1 to 5 ms on a local network); the
  editor must not wait for it on the UI thread.
- Negative: an abandoned lock blocks others until its lease ends; an administrator can release locks.
- Rules out: locks through files on a share, and page locks as the unit of collaboration.

## Alternatives considered

- **Per property only, later edit wins** (the design before this ADR). No waiting, but silent loss when two people
  edit one object.
- **Page locks** (today's project server). Simple, but blocks a whole page for one symbol.
- **Locks through lock files beside the JSON files.** No engine needed, but stale after a crash and unsafe on shares.

## Links

- [collaboration.md](../architecture/collaboration.md), [ADR 0008](0008-network-share-collaboration.md), [ADR 0015](0015-json-project-store.md)
- [Roadmap 0.19](../roadmap/phase-0-decisions.md#0-19), item [5.17](../roadmap/phase-5-co-authoring.md#5-17)
