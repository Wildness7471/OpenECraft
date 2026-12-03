# Phase 5: Co-authoring and enterprise

Several people and agents working on one project at once, through a server or a network share.

Back to the [roadmap](README.md). Item numbers are stable: rows of the reference link to them.

| # | Item | Needs | Size | Done when |
| --- | --- | --- | --- | --- |
| <a id="5-1"></a>5.1 | Co-authoring server: one document process per open project orders and broadcasts every operation | 0.9, 2.3, 3.2 | XL | Two clients on one project see each other's operations in the same order, and a test with random edits ends equal. |
| <a id="5-2"></a>5.2 | WebSocket protocol: `Join`, `Ops`, `Ack` / `Reject`, `Broadcast`, `Presence`, `Results`, `Fetch` | 5.1 | M | A client library speaks every message against the server and a protocol test covers each, including rejects. |
| <a id="5-3"></a>5.3 | Presence: live cursors and selections | 5.2 | S | A second client shows the first one's cursor and selection within 200 ms in a test. |
| <a id="5-4"></a>5.4 | Offline edits replayed on reconnect, decided per property; released revisions write-protected | 2.40, 5.2 | M | Edits made offline replay on reconnect, conflicts are decided per property with notice, and a released revision refuses edits. |
| <a id="5-5"></a>5.5 | Gateway with TLS and single sign-on | 5.1 | M | A client signs in through the identity provider over TLS and an unsigned request is refused, in an integration test. |
| <a id="5-6"></a>5.6 | Encrypted client copies, wiped when access is revoked | 5.1 | S | A local copy is unreadable without the key, and revoking access wipes it at the next contact, tested. |
| <a id="5-7"></a>5.7 | Results workers for heavy jobs | 2.5, 5.1 | M | A heavy check runs on a worker and its result reaches all clients through `Results`, with progress and cancel. |
| <a id="5-8"></a>5.8 | Sharing links and notifications on comments | 5.1 | S | A sharing link opens the object it names with the link's rights, and a comment notifies the people it mentions. |
| <a id="5-9"></a>5.9 | Not planned ([ADR 0015](../adr/0015-json-project-store.md)): a database `ProjectStore` with failover, only if a measured need appears | 3.2, 5.1 | L | A measured need is recorded in decisions.md first; then the `ProjectStore` test suite passes on it and a killed primary fails over without losing an acknowledged operation. |
| <a id="5-10"></a>5.10 | Adapters for SAP, Teamcenter and Windchill | 3.22 | M each | Each adapter exchanges objects with a test instance through the interchange mapping and a dry-run diff. |
| <a id="5-11"></a>5.11 | Collaboration on a network share: the first app hosts and is the only writer, guests join it over the local network, handover, takeover on a missed heartbeat with a session number and a lock on `.session` enforced by the file server so two hosts never write, the host's state and every takeover recorded in `.session`, optional permanent owner | 0.15, 2.3, 3.1 | L | Three apps on a share edit one project, a killed host is replaced by a missed heartbeat, two hosts never write, and a host stalled in the middle of a save cannot change a file after the takeover (failure test). |
| <a id="5-12"></a>5.12 | Read-only opening when the host cannot be reached; check-out of a shared project to a local working copy for one user | 5.11 | M | An unreachable host opens the project read-only, and a checked-out copy merges back as operations. |
| <a id="5-13"></a>5.13 | Automatic tags, wire and page numbers given by the host; edits to deleted objects rejected with notice | 2.31, 5.11 | S | Two guests placing devices get distinct tags from the host, and an edit to a deleted object is rejected with a notice. |
| <a id="5-14"></a>5.14 | Agents side by side with the editor: the editor hosts a session on a local channel, agents join with their own identity and rights | 2.44, 5.11 | M | An agent joins the editor's session with its own identity, its edits show live, and an operation outside its rights is refused. |
| <a id="5-15"></a>5.15 | One version on a server and on a shared-session host; projects upgraded before opening, after a backup | 2.10, 3.1, 5.1 | S | A project of an older version is backed up and upgraded before it opens, and a client of another version is refused. |
| <a id="5-16"></a>5.16 | Mark-up through the server: a browser viewer of the latest project on computers, tablets and phones; comments, redlines, stamps and photos on a review layer tied to objects; mark-up rights; offline mark-ups sent later; worked off live in the editor | 2.41, 5.1 | L | A reviewer marks up on a phone, the editor shows the mark-ups on their objects, and working them off closes them. |
| <a id="5-17"></a>5.17 | Object locks ([ADR 0016](../adr/0016-object-locks.md)): the writer's lock table by ObjectId, taken when an edit starts and released when it ends, on disconnect or after a 30 s lease; locked objects marked for others; bulk operations lock all they touch or are refused; an administrator can release locks | 5.2, 5.11 | M | Two clients editing different symbols of one page both succeed, an edit of an object locked by another is refused with the holder's name, and a lease of a dropped client runs out, in tests. |

**Done when** five engineers edit one project at once, through a server or a network share, and see each other's edits within 200 ms.
