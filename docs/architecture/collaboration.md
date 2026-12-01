# Collaboration

How several people work on one project: the four modes, co-authoring, a host on a network share and mark-up through the server.

| Mode | Runs | Storage |
| --- | --- | --- |
| Solo | Engine in the app | Project folder |
| Shared folder | The app of the first user to open the project hosts it for the others | Project folder on a network share |
| Team server | One server program on a machine in the network | A project folder per project |
| Enterprise | Several nodes, workers for heavy jobs | Project folders or Postgres |

Co-authoring works as in Microsoft 365 or Google Docs: one server process per open project puts every operation in
order and sends it to everyone; each client applies its own edits at once and rolls back the rare one the server
rejects.

- **Conflicts only per property:** different objects or properties never conflict. For the same property the later
  edit wins and both users are told.
- **Deleted objects:** an edit to an object someone else has deleted is rejected, and its author is told.
- **Automatic names are given by the host.** An operation that needs the next free device tag, wire number or page
  number asks for it, and the host fills it in when it puts the operation in order. Two people inserting a contactor
  at the same moment therefore get `-K5` and `-K6`, not two `-K5` that would be merged into one device.
- **Presence, offline and locks:** live cursors and selections; offline edits are replayed on reconnect; hard locks
  remain only for bulk operations and released revisions.
- **Client numbers:** each user, device, agent or branch that joins gets one (section [IDs](ids-and-names.md#ids)), so offline edits
  never collide.
- **Protocol:** versioned WebSocket messages `Join`, `Ops`, `Ack` / `Reject`, `Broadcast`, `Presence`, `Results` and
  `Fetch`. Today's page-lock server keeps working until co-authoring ships.

## Collaboration on a network share

Several people can work on one project folder on a network share without a server. The app of one of them hosts the
session, as the team server would; the others join it.

1. **Host.** The first user to open the project becomes the host. Their app writes a session file into the project
   folder with its address, port, a session key, the fingerprint of its certificate and a heartbeat time it renews
   every few seconds.
2. **Guests.** Whoever opens the project next reads the session file and connects directly to the host over the
   local network, with the protocol of the team server. Each guest gets its own client number.
3. **One writer.** Only the host writes the database on the share, in exclusive mode, which also lets SQLite's fast
   WAL journal work there. Guests never write it.
4. **Editing.** Guests see their own edits at once; the host puts every edit in order and sends it to all.
   Conflicts are handled per property, as on the server. Others' edits arrive within 1 to 5 ms on a local network.
5. **Handing over.** When the host closes the project, it hands the role to a connected guest, which already holds
   the current state and takes over writing.
6. **Host crash.** When the heartbeat stops, a guest takes over after a few seconds: the database recovers from its
   journal, and guests resend the edits the old host had not confirmed.
   - Every takeover raises a session number in the session file. A host that finds a higher number than its own,
     for example after its network came back, stops writing at once and rejoins as a guest, so two hosts never
     write at the same time.
7. **Permanent owner.** A project can name one machine that hosts whenever it runs, such as the lead engineer's
   computer or an always-on workstation. Others then join it.

**Safety.** Only people who can read the share can read the session key and join. The connection is encrypted, and
guests check the host's certificate against the fingerprint in the session file, so no other machine can pose as
the host.

**When guests cannot reach the host,** for example behind a firewall, they open the project read-only and are told
why. A user who works alone can also check the project out: the project is locked for others, edited in a local
working copy at local speed, and written back to the share as one complete replacement on closing.

## Working sections and subprojects

Resolves [AG-21](../roadmap/decisions.md#d-ag21). As in EPLAN, a project is divided into working sections by filter schemes ([E-01-140](../eplan-reference/01-project.md)); a subproject is the part of a project one person works on ([E-01-131](../eplan-reference/01-project.md)).

- **Working section.** A saved filter: a view definition with a root kind and a filter, stored in the project ([views](queries.md#views)). It holds no list of members; the filter is evaluated on the objects. Any structure identifier or property can be a criterion (trade included), and a section with an empty filter is allowed. The section table shows, per section, whether it overlaps another, its editors and who holds it ([E-01-143](../eplan-reference/01-project.md)); overlap is a query over two filters.
- **Edit rights.** A grant is (operation kind, section) for a user or role. The host checks an operation against it when it puts the operation in order: an operation is allowed if every object it touches is in a section the grant names. The check reads the object's state before and after the operation, so an edit cannot move an object out of the section's reach unseen. A refused operation is rejected with the reason, as other rejections.
- **Export scope.** An export, a report or a backup may be limited to a section; the same filter selects the objects.
- **Subproject.** A branch limited to a section ([branches](operations.md#operations-and-history)): the objects the filter selects at the time of the branch, written to a file and handed to one person. Only those objects are editable in it; objects outside are read-only context. It merges back like any branch; the merge refuses an operation that touches an object outside the section and reports it. While the subproject is out, the section is marked as held by it (locked by, [E-01-143](../eplan-reference/01-project.md)) and the host rejects edits to its objects from the main project, unless the project administrator releases it.

## Mark-up and review

People who do not edit the project, on the shop floor, at the customer or on site, mark up the drawings of the
latest project rather than a printout:

- **On the server.** A team server, or the project server today, serves a viewer of the latest state of each project
  in the browser, on a computer, a tablet or a phone. It shows pages, the 3D view and reports, and every change is
  visible as soon as it is made.
- **Mark-ups** are comments, redlines, text, highlights, stamps and photos, placed on a page, on an object or in 3D.
  They are objects of their own on a review layer: they are saved as operations, with their author and time, but
  never change the engineering data.
- **Tied to objects.** A mark-up on a device or a wire stays with it when the page is rearranged, and shows the
  revision it was made on.
- **Worked off in the editor:** engineers see the mark-ups live, answer them, accept them as a change, or reject
  them; the state of each one is kept and listed in the review overview.
- **Rights:** viewers can be given the right to mark up only, per project, without the right to edit.
- **Offline:** a tablet can take a project with it and make mark-ups without a connection; they are sent when it is
  back online.
