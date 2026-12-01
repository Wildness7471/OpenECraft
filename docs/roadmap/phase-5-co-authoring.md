# Phase 5: Co-authoring and enterprise

Several people and agents working on one project at once, through a server or a network share.

Back to the [roadmap](README.md). Item numbers are stable: rows of the reference link to them.

| # | Item | Needs | Size | Done when |
| --- | --- | --- | --- | --- |
| <a id="5-1"></a>5.1 | Co-authoring server: one document process per open project orders and broadcasts every operation | – | XL | |
| <a id="5-2"></a>5.2 | WebSocket protocol: `Join`, `Ops`, `Ack` / `Reject`, `Broadcast`, `Presence`, `Results`, `Fetch` | – | M | |
| <a id="5-3"></a>5.3 | Presence: live cursors and selections | – | S | |
| <a id="5-4"></a>5.4 | Offline edits replayed on reconnect; hard locks only for bulk operations and released revisions | – | M | |
| <a id="5-5"></a>5.5 | Gateway with TLS and single sign-on | – | M | |
| <a id="5-6"></a>5.6 | Encrypted client copies, wiped when access is revoked | – | S | |
| <a id="5-7"></a>5.7 | Results workers for heavy jobs | – | M | |
| <a id="5-8"></a>5.8 | Sharing links and notifications on comments | – | S | |
| <a id="5-9"></a>5.9 | Postgres `ProjectStore` with failover | – | L | |
| <a id="5-10"></a>5.10 | Adapters for SAP, Teamcenter and Windchill | – | M each | |
| <a id="5-11"></a>5.11 | Collaboration on a network share: the first app hosts and is the only writer, guests join it over the local network, handover, takeover on a missed heartbeat with a session number so two hosts never write, optional permanent owner | – | L | |
| <a id="5-12"></a>5.12 | Read-only opening when the host cannot be reached; check-out of a shared project to a local working copy for one user | – | M | |
| <a id="5-13"></a>5.13 | Automatic tags, wire and page numbers given by the host; edits to deleted objects rejected with notice | – | S | |
| <a id="5-14"></a>5.14 | Agents side by side with the editor: the editor hosts a session on a local channel, agents join with their own identity and rights | – | M | |
| <a id="5-15"></a>5.15 | One version on a server and on a shared-session host; projects upgraded before opening, after a backup | – | S | |
| <a id="5-16"></a>5.16 | Mark-up through the server: a browser viewer of the latest project on computers, tablets and phones; comments, redlines, stamps and photos on a review layer tied to objects; mark-up rights; offline mark-ups sent later; worked off live in the editor | – | L | |

**Done when** five engineers edit one project at once, through a server or a network share, and see each other's edits within 200 ms.
