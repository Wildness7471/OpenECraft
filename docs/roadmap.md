# OpenECraft roadmap

Basis: `master` at bc21060d (27 November 2026). Phases are in build order: a phase starts when the phases it needs
are done. Items within a phase can be built in parallel. Sizes are relative effort: S, M, L, XL.

The design behind the platform items is in [target-architecture.md](target-architecture.md).

## Order

| Phase | Goal | Needs |
| --- | --- | --- |
| [0](#phase-0-decisions) | Decisions | – |
| [1](#phase-1-local-speed-and-quick-parity) | Local speed and quick parity | 0 |
| [2](#phase-2-object-model) | Object model | 1 |
| [3](#phase-3-project-file-and-libraries) | Project file and libraries | 2 |
| [4](#phase-4-eplan-parity-on-the-new-model) | EPLAN parity on the new model | 2, 3 |
| [5](#phase-5-co-authoring-and-enterprise) | Co-authoring and enterprise | 3 |
| [6](#phase-6-beyond-eplan) | Beyond EPLAN | 2 to 5, per item |
| [C](#content-track) | Content | Runs alongside every phase |

## Phase 0: Decisions

| # | Item | Size |
| --- | --- | --- |
| 0.1 | ADR: ObjectIds beneath the device tags and names | S |
| 0.2 | ADR: operations as the only write path | S |
| 0.3 | ADR: project folder, `.oecdb` database and `ProjectStore` | S |
| 0.4 | ADR: incremental analysis off the UI thread | S |
| 0.5 | ADR: schema registry with custom properties | S |
| 0.6 | Decide: file format 3 for ObjectIds | S |
| 0.7 | Decide: how long a release is supported | S |
| 0.8 | Decide: browser storage, SQLite over OPFS or IndexedDB | S |
| 0.9 | Decide: server-ordered co-authoring for teams, local files as the default | S |
| 0.10 | Decide: how content contributions are governed | S |
| 0.11 | Obtain EPLAN sample project exports (IEC and NFPA, with terminals, cables, PLC, macros) | S |
| 0.12 | Design the benchmark projects (1,000 and 5,000 pages) | S |
| 0.13 | ADR: standards: library items as JSON files with a hidden UUIDv7 and a key (structured item number, or name for macros), resolved through the project's ordered list of standards | S |
| 0.14 | ADR: the format language of block properties | S |
| 0.15 | ADR: collaboration on network shares, with one app hosting the session and the others as guests | S |
| 0.16 | Publish the target architecture for public comment and settle its open questions | S |

**Done when** the maintainer has signed off the ADRs and decisions.

## Phase 1: Local speed and quick parity

| # | Item | Size |
| --- | --- | --- |
| 1.1 | Benchmarks in CI with enforced speed budgets | M |
| 1.2 | Tracked changes instead of comparing the whole project every frame | M |
| 1.3 | Analysis and checks on worker threads | L |
| 1.4 | Retained GPU scene with instanced symbols and a glyph atlas | L |
| 1.5 | R-tree per page for selection and object snaps (endpoint, midpoint, intersection, perpendicular, tangent, centre) | M |
| 1.6 | WASM threads and cancellable jobs in the browser | M |
| 1.7 | Split the project-wide lock of the project server | M |
| 1.8 | Cross-probing between schematic, 3D, bill of materials and PLC (#266) | M |
| 1.9 | Native print dialog on the desktop | S |
| 1.10 | PLCnext export | S |
| 1.11 | Wire processing machine formats: Komax, Schleuniger, Rittal Wire Terminal | M |
| 1.12 | PDF/A and PDF layers | M |
| 1.13 | DXF / DWG import that turns blocks into symbols and attributes into tags | M |
| 1.14 | Section views, exploded views and hand dimensions on 3D model views | M |
| 1.15 | Start page in File › Start with recent and demo projects (#260) | S |
| 1.16 | UX improvements (#221) and arrow keys inside the ribbon | M |
| 1.17 | Keyboard command line with aliases beside the ribbon; window and crossing selection; dynamic input | M |
| 1.18 | 3D view speed: bounding volume tree for picking, culling, level of detail, instancing | M |
| 1.19 | Pages in windows of their own: drag a page tab out or onto another window; several pages and views side by side; ribbon, panes and every command in every window | L |
| 1.20 | Several projects open at once, each window marked with its project, panes following the window in front | M |
| 1.21 | Workspaces per monitor setup: places of windows, panes and dialogs kept per monitor as they are moved, automatic switch when the monitors change, one JSON file per workspace | M |
| 1.22 | Width factor for every text, drawn through the `Draw` trait on screen and in SVG, PDF and DXF | S |
| 1.23 | Layer manager: colour, line type, line weight, text style, transparency and plot style per layer; a default layer per kind of object | M |
| 1.24 | Plot style tables, colour-dependent and named, with import of AutoCAD `.ctb` and `.stb`; colour, grey or black and white per output | M |
| 1.25 | Reconnecting moved connection points with corners, or a list of warnings to review, as a project setting | M |

**Done when** pages pan and drag at 60 fps at 5,000 pages, an own edit shows in under 16 ms, and CI enforces the
budgets.

## Phase 2: Object model

| # | Item | Size |
| --- | --- | --- |
| 2.1 | ObjectIds beneath the device tags and names (counter and client number), client table, file format 3 with conversion | L |
| 2.2 | Structure identifiers stored as aspects and segments, not as text | M |
| 2.3 | Typed operations as the only write path; undo and history from the operation log | L |
| 2.4 | Incremental queries for nets, cross references, checks, reports, routing and computed properties | XL |
| 2.5 | Jobs API: cancellable, with progress and partial results, local or on a server | M |
| 2.6 | Schema registry with custom properties, property paths and units; shipped properties as typed columns, custom ones in JSONB | L |
| 2.7 | Format language for block properties: variables, nesting, `match`, set functions, separators with more control, full regular expressions, the extended functions, replacement tables at three levels, a portable math library, cost estimate and step budget; the format dialog as its visual editor; compiled once per format, recomputed through a reverse index of what each result read; names in formats bound to property IDs, so renames never break them | L |
| 2.8 | Property arrangements with every placement setting | M |
| 2.9 | Property catalog published as reference pages | S |
| 2.10 | Forward-only versions: keep unknown fields, upgrade on open, standalone converter for old formats | M |
| 2.11 | Results cache in the project folder | M |
| 2.12 | Plugin extension points: project events, symbols, plugin panes and ribbon buttons | M |
| 2.13 | Analyses and plugins as incremental queries in sandboxed WASM | M |
| 2.14 | Overrides per property: the levels at which a value or format may be changed, down to a single object | S |
| 2.15 | Manual order: sort keys for library trees, terminals, pins, cores, channels, structure identifiers, layers, columns and favourites | M |
| 2.16 | Main functions in every representation that places a function, with 3D placements as functions; check for devices whose main function is not placed | M |
| 2.17 | Devices with the same tag merged as one operation; a function definition per placed function, within the category and connection points of its symbol | M |
| 2.18 | Batches for scripts and agents: recomputing and redrawing once at the end | S |

**Done when** the visible page and open reports are up to date within 100 ms of an edit and a project reopens in
under 1 s.

## Phase 3: Project file and libraries

| # | Item | Size |
| --- | --- | --- |
| 3.1 | Project folder: `.oecproj` project file, `.oecdb` database saved on every operation, with log and snapshots; library items, documents and models as files; `.oecz` archive | L |
| 3.2 | `ProjectStore` interface with the SQLite implementation | M |
| 3.3 | Pages loaded on demand | M |
| 3.4 | One readable JSON file per library item, with a hidden UUIDv7 and a key, in a folder per standard and kind: function definitions, symbols, macros, plot frames, plot styles, forms, title blocks, reports, templates, properties, arrangements, tables, schemes, rule sets, dictionaries, layers, parts | M |
| 3.5 | Engine watches the project's library folder and applies changed item files as operations; company libraries offer updates with a diff | M |
| 3.6 | Standards: an ordered list per project, first match wins down to General, for every kind; macros found by name; pinning; a check that lists items from a standard further down the list | M |
| 3.7 | Structured item numbers: numbering schemes per kind as library items; default symbol scheme by trade, area, category, group, definition, symbol and variant; default schemes for macros, parts, plot frames and forms; the Insert center tree by segments | M |
| 3.8 | Master data synchronisation between libraries and projects | M |
| 3.9 | Macro update in every project that uses the macro | S |
| 3.10 | Parts database as one JSON file per part, with a rebuildable SQLite search index | M |
| 3.11 | System dictionary shared by all projects, missing-word list, import of EPLAN dictionaries | M |
| 3.12 | Branches with review and merge; agents work on branches | M |
| 3.13 | Content hashes (BLAKE3) with revision history and changed date per library item, so an older copy never replaces a newer one | M |
| 3.14 | Storage speed: integer row IDs, WAL, one writer thread, in-memory navigation indexes, SQLite on OPFS in the browser | M |
| 3.15 | Full history: every operation kept with author, time and front end; every operation appended to the open segment, closed segments compressed and hash-chained in `history/`; history queries on the command line and MCP; clean-up command; exports without history | M |
| 3.16 | Drag and drop of pages and objects between windows of two projects: copied with new IDs, drawn in the target's standard | M |
| 3.17 | Backups and integrity: check on open, one daily backup in the project folder, kept for seven days after an upgrade, repair from the backup and the history | S |
| 3.18 | Project IDs: save as new project, and recognition of a project folder copied by hand | S |
| 3.19 | Revision marking: changes since a revision found against its snapshot; revision styles with rules per kind of change and kind of object (colour, line type, cloud, revision marker, deleted outlines, page markers); snapshots that store only changed rows | M |
| 3.20 | Report definitions: data, filter, grouping, sums and columns as formats; a report designer; the built-in reports shipped as definitions | L |
| 3.21 | Agent skill set: context files per kind of file, validation scripts that run the engine, the steps to follow; tested in CI | M |

**Done when** saves are crash-safe and a 5,000-page project opens in under 1 s.

## Phase 4: EPLAN parity on the new model

| # | Item | Size |
| --- | --- | --- |
| 4.1 | EPLAN project import from EPLAN's XML exports, with a mapping of EPLAN symbols (needs 0.11) | L |
| 4.2 | Macros with several representation types in one macro: multi-line, single-line, panel layout, pre-planning | M |
| 4.3 | Macro projects and automatic macro generation | M |
| 4.4 | Part variants, part data per language, price lists in several currencies | M |
| 4.5 | Manufacturer schematic macros and 3D macros with mounting points and placement areas on parts | M |
| 4.6 | Document type aspect (IEC 61355) and user-defined structure aspects; customisable prefixes and sub-identifier separators checked against the parsing rules; reserved characters only in tags; white space rules and visible marks for line breaks and tabs | M |
| 4.7 | Plot frames as free drawings with path areas | M |
| 4.8 | Editable 2D panel layout pages drawn from parts | M |
| 4.9 | Several mounting planes in one enclosure, with routing between them (#297) | L |
| 4.10 | Drawn forms with several row kinds (group headers, sub-rows) and symbols | M |
| 4.11 | Rights per function and per project, checked per operation | M |
| 4.12 | Audit views of the history: who changed what, per object, page and revision (needs 3.15) | S |
| 4.13 | Translation while typing and machine translation of project texts | M |
| 4.14 | Scripting for end users inside the editor | M |
| 4.15 | 3D harness routing on the machine's MCAD geometry | L |
| 4.16 | Exporters declare the characters their targets accept, map the rest and list every changed tag | S |

**Done when** the EPLAN sample projects of 0.11 import and pass the checks, and every EPLAN area in
[eplan-gap-analysis.md](eplan-gap-analysis.md) is rated "good" or better.

## Phase 5: Co-authoring and enterprise

| # | Item | Size |
| --- | --- | --- |
| 5.1 | Co-authoring server: one document process per open project orders and broadcasts every operation | XL |
| 5.2 | WebSocket protocol: `Join`, `Ops`, `Ack` / `Reject`, `Broadcast`, `Presence`, `Results`, `Fetch` | M |
| 5.3 | Presence: live cursors and selections | S |
| 5.4 | Offline edits replayed on reconnect; hard locks only for bulk operations and released revisions | M |
| 5.5 | Gateway with TLS and single sign-on | M |
| 5.6 | Encrypted client copies, wiped when access is revoked | S |
| 5.7 | Results workers for heavy jobs | M |
| 5.8 | Sharing links and notifications on comments | S |
| 5.9 | Postgres `ProjectStore` with failover | L |
| 5.10 | Adapters for SAP, Teamcenter and Windchill | M each |
| 5.11 | Collaboration on a network share: the first app hosts and is the only writer, guests join it over the local network, handover, takeover on a missed heartbeat with a session number so two hosts never write, optional permanent owner | L |
| 5.12 | Read-only opening when the host cannot be reached; check-out of a shared project to a local working copy for one user | M |
| 5.13 | Automatic tags, wire and page numbers given by the host; edits to deleted objects rejected with notice | S |
| 5.14 | Agents side by side with the editor: the editor hosts a session on a local channel, agents join with their own identity and rights | M |
| 5.15 | One version on a server and on a shared-session host; projects upgraded before opening, after a backup | S |
| 5.16 | Mark-up through the server: a browser viewer of the latest project on computers, tablets and phones; comments, redlines, stamps and photos on a review layer tied to objects; mark-up rights; offline mark-ups sent later; worked off live in the editor | L |

**Done when** five engineers edit one project at once, through a server or a network share, and see each other's
edits within 200 ms.

## Phase 6: Beyond EPLAN

| # | Item | Needs | Size |
| --- | --- | --- | --- |
| 6.1 | Circuit and control-logic simulation (#263) | 2.4, 2.5, 3.12 | XL |
| 6.2 | KiCad and FreeCAD round trip (#264) | 2.1 | L |
| 6.3 | Rule sets as data, with grid-operator rules for enclosures (#265) | 2.6 | M |
| 6.4 | Short-circuit and arc-flash studies across variants | 2.6, 3.12 | L |
| 6.5 | Lighting calculation from floor plans (#278) | 2.5 | L |
| 6.6 | Residential installations: plan symbols with variants, `.epr` import (#277) | 3.4 | M |
| 6.7 | Query language over the project graph | 2.6 | M |
| 6.8 | MCP dry run that previews operations as a diff | 2.3 | S |
| 6.9 | Pages generated from a design specification; part drafts from public datasheets | 2.3 | L |
| 6.10 | Explanations and proposed fixes for check messages | 2.4 | M |
| 6.11 | AI assistant inside the editor, on the MCP tools | 6.8 | M |
| 6.12 | Layout and routing optimisation | 2.5 | L |
| 6.13 | Cross-project analytics | 5.9 | M |
| 6.14 | Digital twin: as-built handover | 3.1 | L |
| 6.15 | Procurement with live prices and availability | 3.10 | M |
| 6.16 | Tablet and phone app with its own touch interface, on the viewer of 5.16, once the platform is stable | 5.16 | XL |

## Content track

Runs alongside every phase.

| # | Item | Size |
| --- | --- | --- |
| C.1 | Complete IEC 60617 symbols with their variants, complete NFPA symbols, numbered by the default scheme | XL |
| C.2 | GOST symbols in ESKD proportions, older JIS symbols | L |
| C.3 | Complete ISO 1219 fluid and ISO 10628 / ISA 5.1 P&ID symbols, electronics, telecom | XL |
| C.4 | Manufacturer catalogs, and a path for manufacturers to publish their own data | XL |
| C.5 | Library of ready-made drawn forms | M |
| C.6 | User manual with pictures, tutorials and more example projects | L |
| C.7 | New texts translated into all 20 languages | Ongoing |
| C.8 | The default numbering tree: areas, categories, groups and definitions of every trade, from [eplan-reference/structure.md](eplan-reference/structure.md) | L |
| C.9 | Complete [eplan-reference/structure.md](eplan-reference/structure.md) from the sources its section 12 names | M |
