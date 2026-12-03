# ADR 0008: Collaboration on network shares

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30; amended 2026-12-03 (see Review) |
| **Roadmap item** | [0.15](../roadmap/phase-0-decisions.md#0-15) |

## Context

Several people working on one project today need the project server (`openecraft-project-server`), which locks pages and
projects-wide data separately and merges locked parts on save (`crates/openecraft-core/src/collab.rs`). A small team with
a project folder on a network share has no server and would otherwise open the same files at once, which corrupts a SQLite
database over a network file system. Item [0.9](../roadmap/phase-0-decisions.md#0-9) separately decides server-ordered
co-authoring for teams.

## Decision

On a shared folder, **the app of one user hosts the session and the others join it as guests**
([collaboration.md](../architecture/collaboration.md#collaboration-on-a-network-share)).

- The first user to open the project is the host. It writes a session file into the project folder with address, port, a
  session key, its certificate fingerprint and a heartbeat it renews every few seconds.
- Guests read the session file and connect directly over the local network with the team-server protocol. Each takes its
  own client number ([ADR 0001](0001-object-ids.md)).
- Only the host writes the database, in exclusive mode (so the WAL journal works on the share). The host puts every operation
  in order ([ADR 0002](0002-operations-write-path.md)) and broadcasts it; conflicts are decided per property. *(Amended: the
  host writes the JSON files and the operation journal, and the user decides a conflict on one property; see Review.)*
- The host hands over when it closes; when the heartbeat stops a guest takes over after a few seconds, the database recovers
  from its journal, and guests resend unconfirmed edits. *(Amended: the new host replays the old host's operation journal;
  see Review.)* Every takeover raises a session number, and a host that finds a
  higher one stops writing and rejoins as a guest.
- A project can name a permanent owner machine that hosts whenever it runs.
- The connection is encrypted and guests check the host's certificate against the session file. Only people who can read
  the share can read the key.
- Guests that cannot reach the host open read-only; a lone user can check the project out and edit a local copy.

## Consequences

- Positive: team editing without a server to install; the same protocol and code as the team server, so the host can be
  a server later; local speed for the host and 1 to 5 ms for guests on a local network.
- Negative: the host's computer must stay on and reachable; firewalls leave guests read-only; takeover and fencing are
  subtle and need failure tests (kill the host, pause the network).
- Negative: relies on the share honouring file locks and exclusive access.
- Rules out: several writers on the database, and file-lock based page locking on the share.

## Alternatives considered

- **Always a server.** Simplest model, but needs a machine and an administrator for every small team.
- **Page locks through files on the share.** No host, but locks vanish with a crash and SQLite over SMB with several
  writers is unsafe.
- **Peer-to-peer CRDT.** No host, but CRDTs are ruled out for property-level rules and rights
  ([README of the architecture](../architecture/README.md)).

## Review 2026-12-02 and 2026-12-03

The decision also stands with [ADR 0015](0015-json-project-store.md) (accepted 2026-12-03): the host is still the only writer, of the project's
JSON files and operation journal instead of a database, and an atomic rename replaces SQLite's exclusive mode. A
takeover replays the old host's journal. [ADR 0016](0016-object-locks.md) adds object locks held by the host.

Decided 2026-12-03: the session number and an atomic rename alone do not stop a host that stalls after its check
from finishing a write after a takeover. The host therefore keeps `.session` open with an exclusive lock that the
file server enforces, and a takeover waits until the server has dropped the stalled host (slower takeover, never two
writers); every save also checks the session number. The host writes its state into `.session` (computer, user,
client number, session number, heartbeat, last folded operation, journal segment, save in progress, address,
version) so the next host knows where it stands, and a takeover is recorded there. 5.11 proves it with a failure
test: a host stalled in the middle of a save cannot change a file after the takeover.

Also decided 2026-12-03: a conflict on one property is decided by the user, in a replay and in live editing (the
host holds the later edit back and shows its author both values). The same host and guest rule serves two programs
on one computer (the editor and an agent, two browser tabs): the first is the host, the next joins it as a client
([collaboration.md](../architecture/collaboration.md#several-programs-on-one-computer)). Cloud-synced folders cannot
enforce the lock on `.session` and serve one user at a time.

## Links

- [collaboration.md#collaboration-on-a-network-share](../architecture/collaboration.md#collaboration-on-a-network-share), [storage.md#storage](../architecture/storage.md#storage)
- [Roadmap 0.15](../roadmap/phase-0-decisions.md#0-15), related 0.9
- Related: [ADR 0003](0003-project-folder-and-store.md)
