# OpenECraft architecture roadmap

| | |
| --- | --- |
| **Status** | Draft for discussion |
| **Basis** | `master` at bc21060 (28 November 2026) |
| **Related** | [eplan-gap-analysis.md](eplan-gap-analysis.md) · [architecture.md](architecture.md) · [ux-workplan.md](ux-workplan.md) |

Sizes are relative effort (S, M, L, XL), not time. Phases are ordered by dependency, not by date.

## Summary

OpenECraft already covers most of the EPLAN Platform and exceeds it in calculations, automation and the browser
build. Its limits are now architectural: devices are identified by tag strings, every frame compares the whole
project, analysis runs on the UI thread, the schema is fixed in code, and collaboration relies on page locks.

This roadmap proposes a **local-first data platform**, built without a rewrite:

1. **Stable object IDs** with editable unique and display names.
2. **Typed operations** as the only write path, giving undo, history, sync and branches.
3. **Incremental computation** off the UI thread: only what an edit affects is recomputed.
4. **Self-contained SQLite project files** (`.oecdb`) with flexible JSONB properties; Postgres optional on servers.
5. **Server co-authoring**, specified now and built later on the same engine and file format.

Local speed comes first, because most projects run on one computer.

## 1. Current state

About 520 commits, 283,000 lines of Rust and 20 crates in five weeks. The gap analysis rates 18 of 21 EPLAN areas
"good" or better.

| Area | State |
| --- | --- |
| Schematic, devices, terminals, plugs, cables, PLC, reports, checks | Good |
| Panel layout 3D, routing, NC, climate; revisions and review | Very good |
| Calculations, CLI, MCP server, plugins | Beyond EPLAN |
| Symbols and parts | Software good, content thin (330 IEC symbols, 23 catalogs) |
| Multi-user server | Works, but page locks plus one lock for all other data |
| EPLAN project import | Open: needs legally obtained sample exports |

**Keep:** the headless core with enforced layers (`CORE_RULES`), one registry for checks, reports, exports and
commands, the split format with record-level merge, per-page net scans, and the quality gates.

## 2. Principles

| Principle | Meaning |
| --- | --- |
| Local-first | Everything works on one computer, offline; a server adds sharing, not speed |
| One engine | The same Rust engine runs natively, in the browser and on the server |
| Everything is an operation | Every change, from any front end, is a typed, versioned operation |
| IDs, not strings | Objects have hidden, permanent IDs; names are editable values |
| Compute only what changed | Every derived value is an incremental, cached query |
| The UI thread only draws | Analysis, routing, exports and plugins run as background jobs |
| Forward only | Versions only move forward; old files are upgraded |
| Measured | Speed budgets are enforced in CI |
| Clean room | EPLAN informs concepts only (section 9) |

**Not planned:** CRDTs (a server orders edits), Postgres before an enterprise needs it, instant whole-project
studies (they run as background jobs), and remote locks on local installations.

## 3. Target architecture

```text
 Front ends   editor (desktop / web) · CLI · MCP agents · plugins · server clients
                     │ operations                           ▲ results
                     ▼                                      │
 Engine       operation log ──► object store (IDs, immutable snapshots)
                                     │ changed objects and properties
                                     ▼
              incremental queries ──► jobs (local threads or server workers)
                                     │
 Storage      ProjectStore: .oecdb (SQLite) · Postgres (optional) · results cache · blobs
```

### 3.1 Object model

Every named object (device, function, page, cable, strip, PLC card, symbol, form, part, property, layer …) has:

| Part | Rules |
| --- | --- |
| ID | Hidden and permanent; all references point to it. A client ID plus a counter, so it never collides offline |
| Unique name | Unique within its scope (tag per project, terminal per strip); editable; duplicates are flagged, not blocked |
| Display name | Descriptive; duplicates allowed; translatable |

A rename changes one value and everything follows. Views decide whether to show `=A1+CAB1-K1`, `-K1` or the display
name.

**Custom properties** replace property formats: any object kind can have any number of them. A definition holds an
ID, names, type, unit, default, optional formula, applicable kinds and category. How a property appears on a symbol
or report is a view: a list of property IDs with placement and style.

**Property paths** let computed properties navigate the model, for example
`self.representation(multi_line).connection_point(2).connection.target.unique_name`. Relations (device → functions →
representations → connection points → connections → targets, part usage → part, page → structure) are defined in
the schema registry. Paths support filters and aggregates, are validated with autocomplete, resolve through
in-memory indexes, and update only when something on the path changes. They drive property blocks, report columns,
filters, checks, labels and exports alike.

**Property catalog:** every property is documented in the registry and published as a reference page. Mapping to
EPLAN property identifiers, where import needs it, is a separate table built only from public sources.

### 3.2 Operations and history

Every change is a typed, invertible, versioned operation ("set property 812 of object 5,231 to 16 A"). The log
provides undo, history, branches, sync and revisions.

- High-level operations (insert a macro) are one transaction; a drag is one undo step.
- The current state is stored with each operation, so opening never replays the log. A long log costs disk space,
  not speed.
- Snapshots mark revisions and branch points; compaction merges repeated changes and condenses old history.
- Branches are forked operation streams, merged after review; agents work on branches.

### 3.3 Storage

A project is one SQLite file (`.oecdb`): current objects, operation log, revision snapshots and the library items it
uses. The same format serves local projects, server projects, client copies and archives.

- **Tables:** one narrow objects table (`id, kind, parent, schema_version, props`), with properties as JSONB keyed by
  property ID, so new properties need no `ALTER TABLE`. Geometry and connectivity have typed tables; relations have a
  links table; large files are content-addressed blobs.
- **Backends:** a small `ProjectStore` interface with SQLite first and Postgres later. The document process assigns
  sequence numbers, the engine uses no backend-specific features, and one test suite runs on both. Projects convert
  both ways with their IDs.
- **Interchange:** `.oec` and the split JSON format remain for export and git. Project files are not written on
  network shares, where SQLite locking is unreliable; teams use a server.

**Objects with hundreds of properties.** A placed function may have 600 to 1,000 properties, but its row stores only
the values set on it, usually 5 to 50. Inherited values (from device, part, symbol, page or default) are resolved
when read; computed values live in the results cache. Rows are decoded once into in-memory maps, so an edit is one
map update and one small row write. To keep JSONB small: children are rows, not arrays; geometry is separate; keys
are short IDs; CI warns above a size budget per value.

**Libraries.** Symbols, forms, plot frames, macros, templates, schemes and rule sets share one item format (ID, kind,
version, hash, content). Libraries are folders of item files, shared by copying or git, with an optional SQLite pack
for large sets. Projects embed only the items they use and pin their versions like a lockfile; updates are offered
per item, with a diff. Items enter a project only through the engine, so they are validated and undoable.

### 3.4 Computation and extensibility

- **Incremental queries** (in the style of `salsa`) cover nets, cross references, checks, reports, routing and
  computed properties. They depend on individual properties; libraries are marked durable so page edits skip them.
- **Immutable snapshots** let workers, plugins and servers read without copying or locking.
- **Jobs** are cancellable, report progress and partial results, and run locally or on a server through one API.
- **A results cache** (`.oecdb-cache`) is keyed by revision, input fingerprint and engine version, can always be
  rebuilt, and is filled in the background; the visible page is always computed locally first.
- **Determinism:** shared results match on native, WASM and server.
- **Analyses and plugins** are incremental queries in Rust or sandboxed WASM; units are part of the schema; new
  properties appear in tables, reports, filters and MCP without code.

| Future capability | Relies on |
| --- | --- |
| Circuit and control-logic simulation (#263) | Queries, jobs, branches |
| Short-circuit and arc-flash studies across variants | Units, determinism, branches |
| Thermal and lighting calculation (#278) | Jobs, GPU compute, results cache |
| Layout and routing optimisation | Cancellable jobs with partial results |
| Cross-project analytics | Columnar export, Postgres |

### 3.5 Schema evolution and versions

- **Adding** a property or kind is a registry entry and a new version; **renaming** is a forward upgrade step;
  **removing** moves the data first. Old operations are upgraded when read, never rewritten.
- **Forward only:** files are upgraded on open; an older app opens a newer file read-only. Today's model drops
  unknown fields on save, so this also fixes silent data loss.
- **Old files always open:** upgrade steps are kept, with a standalone converter for very old formats, because
  machine documentation must stay readable for years.
- **Support window:** each release is supported for a fixed period. Servers enforce a minimum client version; local
  installations are warned, not locked. Usage counts are anonymous and opt-in.
- **Self-describing:** a project carries its schema definitions; names are namespaced (`core.*`, `company.*`,
  `plugin.*`).

## 4. Performance

| Finding in the code | Remedy |
| --- | --- |
| The whole project is compared every frame (`app.rs:1338` → `history.track()`), about 15 ms at 1,000 pages | Tracked changes, then operations |
| Pages are redrawn from scratch every frame (`editor.rs:1366`) | Retained GPU scene |
| Analysis runs on the UI thread, about 1.3 s per commit at 5,000 pages | Incremental queries on workers |
| The browser build is single-threaded; long jobs cannot be cancelled | WASM threads; cancellable jobs |

| Budget (CI benchmark at 1,000 and 5,000 pages) | Target |
| --- | --- |
| Frame while panning or dragging; own edit visible | < 16 ms |
| Visible page and open reports up to date | < 100 ms |
| Open a project / switch page | < 1 s / < 50 ms |
| Page with 100,000 entities / 3D enclosure with 2,000 parts | 60 fps |
| Hit test or snap | < 1 ms |

**CAD-grade editing** (a clean-room goal for responsiveness, not a copy of any product): a retained GPU scene with
instanced symbols and a glyph atlas; an R-tree per page for selection and object snaps (endpoint, midpoint,
intersection, perpendicular, tangent, centre); window and crossing selection, grips and dynamic input; a
keyboard-first command line with aliases beside the ribbon; in 3D, BVH picking, culling, level of detail, instancing,
section views and mates.

## 5. Collaboration (specified now, built later)

| Mode | Runs | Storage |
| --- | --- | --- |
| Solo | Engine in-process | `.oecdb` |
| Team server | One binary on a LAN machine | `.oecdb` per project |
| Enterprise | Several nodes, workers for heavy jobs | `.oecdb` or Postgres |

The target is co-authoring as in Microsoft 365 or Google Docs, using Figma's model: one server process per open
project orders every operation and broadcasts it; clients apply their own edits at once and roll back the rare
rejected one.

- **Conflicts only per property:** different objects or properties never conflict; for the same property the later
  edit wins and both users are notified.
- **Own edits are instant;** others' edits arrive after the network delay (1–5 ms LAN, 20–50 ms regional cloud).
- **Presence, offline and locks:** live cursors and selections; offline edits replay on reconnect; hard locks remain
  only for bulk operations and released revisions.
- **Server:** a gateway (TLS, accounts, AD/LDAP, rights per operation), a document process per project, durable
  storage with continuous backup, a results worker, and a sync service with priority lanes. Client copies are
  encrypted and wiped when access is revoked.
- **Protocol:** versioned WebSocket messages `Join`, `Ops`, `Ack`/`Reject`, `Broadcast`, `Presence`, `Results` and
  `Fetch`. Today's page-lock server keeps working until co-authoring ships.

## 6. AI and product capabilities

| Item | Description |
| --- | --- |
| Dry run and agent branches | MCP commands preview their operations as a diff; agents work on branches that people merge |
| Query language | Read-only queries over the project graph for search, rules, reports and agents |
| Design intent and datasheets | Generate pages from a specification; turn public datasheets into part drafts |
| Explain checks; plugin events and panes | Explanations and proposed fixes per message; events and UI for plugins |
| Cross-probing (#266) | Selection synchronised across schematic, 3D, BOM and PLC. Multi-monitor panes (#268) are done (#302) |
| Simulation (#263), ECAD/MCAD (#264), rules as data (#265) | Control-logic simulation, FreeCAD/KiCad round trip, live rule sets |
| Mounting planes (#297, #294), building market (#277, #278) | Panel layout depth; installation plans, `.epr` import, lighting |
| Digital twin, content network, procurement | As-built handover, community and manufacturer libraries, live prices |
| EPLAN project import | Once clean-room sample exports exist |

## 7. Delivery plan

| Phase | Deliverables | Exit criteria |
| --- | --- | --- |
| 0 Align | Roadmap agreed, ADRs, benchmark design | Maintainer sign-off |
| 1 Local speed | Benchmark in CI; tracked changes; analysis on workers; retained GPU scene with snaps; WASM threads; split of the project-wide lock | 60 fps at 5,000 pages; own edit < 16 ms |
| 2 Local foundation | ObjectIds with names (format 3); operations; incremental queries; jobs; schema registry with custom properties, paths and units; forward-only versions; results cache | Visible results < 100 ms; reopen < 1 s |
| 3 Durable format | `.oecdb` with log, snapshots, compaction and blobs; `ProjectStore`; library items with sync | Crash-safe saves; pages loaded on demand |
| 4 Co-authoring | Section 5 | Five engineers on one project; others' edits < 200 ms |
| 5 Product and enterprise | Section 6; Postgres, single sign-on, failover when needed | Per item |

**ADRs for phase 0:** (1) ObjectIds and names, (2) operations as the only write path, (3) `.oecdb` and
`ProjectStore`, (4) incremental analysis off the UI thread, (5) the schema registry. **Parallel tracks:** platform,
collaboration, AI and automation, domain features, content.

## 8. Risks

| Risk | Mitigation |
| --- | --- |
| Platform work collides with the maintainer's pace | ADRs first, thin slices, agreed ownership |
| Operation granularity wrong | Prototype on two areas before rolling out |
| Rendering performance unmeasured | Benchmark drawing from phase 1 |
| Backend-specific shortcuts | One test suite on SQLite and Postgres |
| Whole-project studies cannot be incremental | Background jobs with progress |
| Old archives and unsupported versions | Converter for old formats; server-enforced minimum versions |

## 9. Ways of working and open questions

Large work goes issue → ADR → small pull requests, through the existing quality gates. Under the clean-room rule of
CONTRIBUTING.md, EPLAN is a reference for concepts only: vendor documentation, symbols, texts, property databases and
tool output are never copied, including through AI tools.

**Open questions for the maintainer**

1. Is a file-format change for ObjectIds (format 3) acceptable now?
2. How long is the support window, and which minimum version do servers enforce?
3. Browser storage: SQLite over OPFS, or IndexedDB?
4. Is the server-authoritative model acceptable for teams, with local files as the default?
5. What priority do residential and building projects (#277, #278) get?
6. How are content contributions governed?

## Appendix A. Findings from the code

| # | Finding | Location |
| --- | --- | --- |
| F1 | A device's identity is its tag string; symbols link to it by `tag` | `model.rs` |
| F2 | Locks exist only per page and for the whole project | `collab.rs` |
| F3 | Undo compares the whole project every frame and clones it on each commit | `history.rs` |
| F4 | Analysis runs on the UI thread, about 1.3 s per commit at 5,000 pages | gap analysis §7 |
| F5 | The schema is fixed in Rust; the parts database is one JSON document | `model.rs`, `parts.rs` |
| F6 | The model has no catch-all for unknown fields, so older versions drop newer data | `model.rs` |

## Appendix B. Architecture checklist

1. Readers use immutable snapshots.
2. IDs never collide, also offline.
3. Operations are transactions; gestures are one undo step.
4. Operations and schemas are versioned and move forward only.
5. The current state is stored with each operation; the log is history.
6. Large files are blobs outside the log.
7. Cached results are deterministic across platforms.
8. The engine uses no backend-specific database features.
9. Heavy work is a cancellable job; nothing blocks the UI thread.
10. Speed budgets are enforced in CI.

## Appendix C. Glossary

| Term | Meaning |
| --- | --- |
| ADR | Architecture decision record: one decision, its options and consequences |
| CRDT | A data structure that merges concurrent edits without a server |
| Incremental query | A cached computation that reruns only when its inputs change |
| JSONB | JSON stored in binary form in a database column, readable and indexable by the database |
| `.oecdb` | The proposed SQLite project file |
| `ProjectStore` | The storage interface, with SQLite and Postgres implementations |
| Property path | A formula that navigates related objects to compute a property |
