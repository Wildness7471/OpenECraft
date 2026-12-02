# Storage

The project folder, its SQLite database, library items as JSON files, hashes and master libraries, tables, backends, backups and the speed of the storage layer.

**In short:** a project is a folder. It holds a small project file that people open, a SQLite database with the
project data, and the project's library items and documents as ordinary files. Copying the folder copies the whole
project.

```text
Plant A/
  Plant A.oecproj            the file people open: name, format version, state, the project's ID and the master
                             libraries it uses, in order
  project.oecdb              objects, recent operations and revision snapshots (SQLite)
  library/                   the library items the project uses, one folder per standard, one JSON file per item
    general/                   function definitions and items that are the same in every standard
      function-definitions/    one folder per trade
      symbols/
      macros/
        window/  page/  3d/  pre-planning/
      plot-frames/
      plot-styles/             colour-dependent and named plot style tables
      forms/                   one folder per report kind
      title-blocks/
      reports/                 report definitions (section [Reports](queries.md#reports))
      templates/
        pages/  projects/  structures/
      properties/              property definitions, with their formats
      arrangements/            property arrangements shared by several symbols
      tables/                  replacement and lookup tables
      schemes/
        numbering/  cross-references/  checks/  reports/  filters/  structure/  settings/  item-numbers/
        comparison/  import/  export/
      views/                   view definitions: navigators, trees, filters of lists (section [Views](queries.md#views))
      scripts/                 stored command sequences (section [Stored scripts](automation.md#stored-scripts))
      rules/                   rule sets
      dictionaries/
      layers/
      parts/                   one folder per manufacturer
    iec/                       the same folders, holding only what this standard has
    nfpa/
    acme/                      a client's standard
  documents/                 embedded documents: datasheets, PDFs, pictures, DWG pages
  models/                    3D models of the parts, one folder per manufacturer
  output/                    exports made from the project: PDF, DXF, reports; can be deleted
  history/                   older operations in compressed segments: the full history of the project
  backup.oecdb               one daily backup of the database (section [Backups and integrity](#backups-and-integrity))
  .cache/                    results cache and search indexes; can always be deleted and rebuilt
  .session                   the host of a shared session (section [Collaboration on a network share](collaboration.md#collaboration-on-a-network-share))
  .lock                      who has the project open, while it is open
```

Pictures and models that belong to one library item sit in a folder of the same name beside its JSON file.

The same folder serves local projects, server projects, client copies and archives. For sending by email, a project
is packed into one archive file (`.oecz`) and unpacked again.

**The project file** ([EPLAN's link file](../eplan-reference/01-project.md), [E-01-041](../eplan-reference/01-project.md), [E-01-042](../eplan-reference/01-project.md)). Its benefits are kept here:

- It is the one item people double-click, with a file type and icon of its own, so a project looks like one file in
  the file manager and in file dialogs.
- It marks the folder as a project, so tools and searches find projects without opening databases.
- It holds what can be shown without opening the project: name, format version, state (open, read-only, archived).

It sits inside the folder, so copying the folder can never separate the project file from its data.

**One readable JSON file per item.** Every reusable item is a file of its own in the folder of its standard and
its kind, written as readable JSON. Every standard folder can hold every kind:

| Folder | One file per |
| --- | --- |
| `function-definitions/` | Function definition: category, connection points, identifying letter, default properties |
| `symbols/` | Symbol, with its graphics, connection points, variants and property arrangements |
| `macros/` | Window, page, 3D or pre-planning macro, with its value sets and representation types |
| `plot-frames/` | Plot frame |
| `plot-styles/` | Plot style table, colour-dependent or named (section [Layers and plot styles](drawing-output.md#layers-and-plot-styles)) |
| `forms/` | Report form |
| `title-blocks/` | Title block |
| `reports/` | Report definition |
| `templates/` | Page, project or structure template |
| `properties/` | Property definition, including its format for a block property |
| `arrangements/` | Property arrangement shared by several symbols |
| `tables/` | Replacement or lookup table |
| `schemes/` | Scheme: numbering, cross references, checks, reports, filters, structure, settings, item numbers, comparison, import, export |
| `views/` | View definition (navigator, tree, list filter, property overview) |
| `scripts/` | Stored script: a command sequence run as one batch |
| `rules/` | Rule set |
| `dictionaries/` | Translation dictionary |
| `layers/` | Layer definition: colour, line type, line weight, text style, plot style |
| `parts/` | Part, with its technical, commercial and mounting data |

- Every file has the same envelope: hidden ID, key (the item number, or the name of a macro), kind, standard,
  format version, displayed name, revision, hash, previous hash, changed date and content. Keys are written in a fixed order with one value per line, so a change
  shows as a small diff in git.
- Pictures and 3D models an item needs are files beside it, referred to by name and hash.
- Users can look into the folder, copy items from other projects into it, or replace items in bulk, for example
  every plot frame at once.
- The engine watches the folder. A new or changed file is validated and applied as an operation, so it is logged and
  can be undone, and the user sees a list of what changed. A file that is not valid is reported and not applied.
  File notifications are unreliable on network shares, so the engine also compares the hashes of the files when a
  project opens, every few minutes and on request.
- In a shared session only the host writes the files; the others change items through operations, which the host
  writes.
- **Master libraries.** A company keeps its standards in master libraries: folders of the same layout anywhere, on
  a share, in git or on the parts server, one folder per standard. A project's list of standards names where each
  one comes from, and the project keeps a copy of each item it uses, so it opens and works without them.
- **Updating from them is the project's choice:** per library or per item, an item can follow the master (updates
  are offered with a diff, or applied automatically), stay pinned at its revision, or be changed in the project and
  sent back to the master.
- Library JSON files are always written to a temporary file first and then renamed over the old one, so a file is
  never left half written.

**Documents and models** are ordinary files with readable names. The database refers to each by its hidden ID.

**In the browser** the project folder lives in the browser's private file system (OPFS). It is opened from and saved
to a `.oecz` archive, or, in browsers that allow it, a folder on the computer.

**Hash and date together.** The hash (BLAKE3) says whether two copies differ. The item's history and its date say
which copy is newer, so an older version is never taken over a newer one.

- Every library item, document, model and cached result records the hash of its content.
- Every library item also records its revision number, the hash of the revision it was made from (previous hash) and
  the date it was changed. The engine writes the date into the file; the file system's date is not used, because
  copying can keep it, change it or set it back.
- Comparing the project's copy with a library copy:

| Case | Result |
| --- | --- |
| Same hash | Same item; nothing to do |
| The project's hash is in the library copy's history | The library copy is newer; the update is offered with a diff |
| The library copy's hash is in the project's history | The project's copy is newer; nothing is taken, and the project's copy can be sent back to the library |
| Neither hash is in the other's history | Both were changed. The diff is shown with both dates, the newer date is proposed, and the user decides |
| No history, for example an item from outside | The newer changed date is proposed, with a warning, and the user decides |

- Hashing is fast enough to check every file on open: BLAKE3 reads several gigabytes per second, so a library of
  thousands of items takes milliseconds.
- A cached result is valid only while the hashes of its inputs match.

**Tables.** Each object kind has a table of its own: devices, functions, pages, definition points, cables and so on. Connections have no table: they are generated, and their user data sits on `definition_point` rows ([domain-model.md](domain-model.md#connections-and-definition-points)).

| Part | Design |
| --- | --- |
| Shipped properties | One typed column per single-value property that OpenECraft ships for that kind. Empty means not set, so inherited values still apply. A kind is kept below about 1,000 columns; rarely used shipped properties go to the JSON column instead |
| Custom and indexed properties | One binary JSON column per table (JSONB in SQLite and in Postgres), keyed by property ID: custom properties, and shipped properties with indexed values (`[1]` to `[n]`) |
| Multilingual values | A small JSON value per column, one entry per language |
| Large or rarely read values | A side table keyed by object ID: long texts, notes, translations beyond the displayed languages |
| Geometry and connectivity | Typed tables of their own |
| Relations | One links table |

**One JSONB column per table, not several.** SQLite reads and rewrites a whole row at a time, so splitting the
custom properties over several JSONB columns makes nothing faster: an edit still rewrites the row, and the engine
reads every row once when the project opens. What does help is keeping rows small, which is why large or rarely read
values go to a side table instead of another column.

**Every row is keyed by a hidden ID.** No user-facing value is ever a key or a reference.

- Every row in every table has a hidden ID as its primary key: objects, geometry, connectivity, links, operations,
  snapshots, library items, documents and models.
- Rows refer to each other only by these IDs. A function points to its device by the device's ID; a definition point
  points to its line, or for an unplaced connection to its two connection points, by their IDs.
- Device tags, page numbers, terminal numbers and other names are stored as properties. Renaming one changes a
  value, never a key, so no other row changes.
- Exports and interchange files keep the IDs, so an export can be imported again without breaking references.

**Backends**

- A small `ProjectStore` interface: SQLite first, Postgres later, with the same tables and columns.
- The document process assigns sequence numbers. Features that need a database (history, revisions and
  comparisons, branches, queries on large projects) are written in SQL that SQLite and Postgres both run, behind
  `ProjectStore`; the rest of the engine knows no backend.
- One test suite runs on both backends. Projects convert both ways and keep their IDs.

## Interchange

- `.oec` and the split JSON format stay as project stores beside the database, with fewer capabilities
  ([ADR 0014](../adr/0014-store-capabilities.md)): they keep git workflows, save on request through a journal, and
  lack the features built in SQL. Projects convert both ways.
- A project folder can live on a network share. Only one app ever writes its database there, the host of the
  session (section [Collaboration on a network share](collaboration.md#collaboration-on-a-network-share)), because SQLite's locking
  is unreliable when several computers write to a share.

Resolves [AG-22](coverage.md#ag-22-exchange-foreign-ids-import-mapping-external-editing-export-profiles).

Importers and exporters are plugins ([automation.md](automation.md#extension-points)); what follows is what the
engine gives them so that every format behaves alike.

**Foreign keys.** A table `foreign_key` has the rows (object ID, system, foreign ID), unique on (system, foreign ID).
A system is a name such as a PLC exchange format, an automation markup language, a spreadsheet round trip or a
customer's ERP. A foreign key is data of the project: it is set by an operation, so it is logged, undone and shared,
and an object can have one per system.

**Import.** An importer reads a file and produces **proposed operations**, never writes:

1. *Match.* Each record is matched to an existing object first by foreign key, then by the key of the **import
   scheme** for its kind (a format expression such as the device tag, as for unrelated projects in
   [queries.md](queries.md#comparison)), else it is new. Ambiguous matches are listed, not guessed.
2. *Map.* The scheme's **field assignment** maps columns or elements of the file to property IDs, with a conversion
   expression and a status per field (found, missing, ignored) ([E-16-176](../eplan-reference/16-panel-layout.md),
   [E-18-111](../eplan-reference/18-preplanning.md)). The **import rules** of the scheme say what to do with an empty
   value (keep the filled one), an object in the project and not in the file (leave, mark, delete) and which
   property is the key ([E-10-068](../eplan-reference/10-plc-bus.md), [E-16-177](../eplan-reference/16-panel-layout.md),
   [E-13-068](../eplan-reference/13-parts.md), [E-13-088](../eplan-reference/13-parts.md)).
3. *Preview.* The result is a diff of operations (added, changed, deleted, with old and new values) shown for
   acceptance; accepting applies it as one batch and one undo step, with validation in `report` mode
   ([properties.md](properties.md#validation-and-protection)). A rejected row changes nothing.
4. *Record.* New objects get their foreign key for the system.

**External editing** ([E-21-001](../eplan-reference/21-import-export.md), [E-21-011](../eplan-reference/21-import-export.md))
is an export with the object IDs as foreign keys of the system `openecraft`, followed by an import by that key: no
scheme key is needed, and a row whose object was deleted meanwhile is reported.

**Export profile.** One scheme per target (`schemes/export`): the exporter, the object set, columns or fields as
formats, the languages ([properties.md](properties.md#translation)), the characters the target accepts and which
foreign-key system to write. Profiles cover labels and signs, manufacturing and production files and the exchange
formats ([E-21-068](../eplan-reference/21-import-export.md), [E-26-057](../eplan-reference/26-manufacturing.md),
[E-26-062](../eplan-reference/26-manufacturing.md)); the exporter only takes the profile as parameters. Shipped
profiles are library items that can be copied and changed.

**Open question 7** (which exports keep the IDs) is decided as follows. OpenECraft's own formats keep the IDs. An
interchange format that has a place for a globally unique identifier ([E-10-062](../eplan-reference/10-plc-bus.md))
gets one **derived from the project ID and the object ID** (a name-based UUID), so nothing is stored and the same
object always gets the same GUID; the import maps it back by the system `openecraft`. Formats without such a place
get no ID and are matched by scheme key. `open-questions.md` item 7 can be closed with this.

Pictures, documents and master data of a format that are not project data (an archive of the data portal, a
catalog file) are read by importers into library items or parts, not into the project's objects
([E-21-080](../eplan-reference/21-import-export.md), [E-13-088](../eplan-reference/13-parts.md)).

## Settings and maintenance

Resolves [AG-24](coverage.md#ag-24-settings-levels-and-project-maintenance).

**Levels.** A setting is a property with a definition, so the override levels of
[properties.md](properties.md#property-definitions) apply: program default, company (a master library's
`schemes/settings` item), workstation, user and project. The **project's settings are properties of the project
row**, stored with the project and shared in a session; the other levels are files outside the project (the user's
and the workstation's profile, the master library), never part of it. A setting shows the level it comes from and
can be reset to the level above ([E-01-010](../eplan-reference/01-project.md)).

- **Schemes.** A settings scheme is a `schemes/settings` item holding values for a set of settings; applying one is a
  batch that sets those properties. Comparison schemes for settings ([queries.md](queries.md#comparison)) read the
  same properties.
- **Export and import of settings** write and read a scheme item for the chosen levels and areas, including the
  user-level areas that are not properties (property configuration, dialog memory, layouts of panes) as items of
  their own kinds ([E-01-016](../eplan-reference/01-project.md), [E-01-192](../eplan-reference/01-project.md)).

**Maintenance commands.** Each is a command of a built-in plugin, shown in the editor, the command line and MCP, and
is either an operation (undoable) or a job (not undoable, with a backup first, and recorded in the history as a
maintenance entry).

| Command | Kind | What it does |
| --- | --- | --- |
| Compress project | Batch of operations | Removes what a scheme names: unplaced functions and connections, unused data, completed-planning data, optionally limited by a filter of the structure ([E-01-110](../eplan-reference/01-project.md), [E-01-111](../eplan-reference/01-project.md)); previewed as a list |
| Remove unused library items | Batch | Removes items nothing refers to, found through the links table |
| Remove resolved state | Batch | Drops finding states and counters whose findings or scopes no longer exist ([queries.md](queries.md#checks)) |
| Vacuum and reorganise | Job | Rewrites the database without free pages and rebuilds the results cache; the database check runs after ([E-01-112](../eplan-reference/01-project.md)) |
| Synchronise from a master or another project | Batch | Offers layers, property definitions, arrangements, check schemes, report templates and settings from a source with the diff of the hash and date rules above; the same mechanism as updating a library ([E-01-120](../eplan-reference/01-project.md), [E-01-121](../eplan-reference/01-project.md)) |
| Collect referenced files | Batch | Copies documents and pictures referenced by path into `documents/`, so a backup or archive holds them ([E-01-132](../eplan-reference/01-project.md)) |

Compress never touches what the checks or a released revision need; it refuses and lists the objects instead.

## Backups and integrity

**Can a project be damaged?** A half-finished write cannot damage it. Every operation is one SQLite transaction, and
SQLite either finishes a transaction completely or, after a crash or power cut, rolls it back from its journal.
Library files are written to a temporary file and renamed, which is also all or nothing. What can still damage a
project is outside the software: a failing disk, a disk or network share that reports a write as done before it is,
or a project copied while it is open. Against these:

- **Integrity check on open:** a quick check of the database (`PRAGMA quick_check`) and of the hashes of the library
  files; a full check can be run by hand.
- **One daily backup:** once a day while the project is edited, `backup.oecdb` is replaced by a fresh copy of the
  database, made with SQLite's online backup while people keep working. Only this one backup is kept in the project
  folder; keeping older copies is left to the storage the project sits on (file history, snapshots of the share,
  the server's backups).
- **Before an upgrade** the backup is refreshed, and it is then not replaced for seven days, so the state before the
  upgrade stays at hand.
- **Repair:** if the database is damaged, the backup is restored and the operations made since are replayed from the
  open history segment, so at most the last moment of work is lost.
- **Copying safely:** copying or archiving a project from the app first finishes all writes; the `.lock` file warns
  when a project is copied while it is open.

## Speed of the storage layer

| Decision | Why |
| --- | --- |
| Small integer IDs (section [IDs](ids-and-names.md#ids)) | They are SQLite's own row key, the fastest lookup it has; small numbers take fewer bytes on disk |
| WAL journal, normal sync | A commit takes well under a millisecond. A crash of the app loses nothing; a power cut can lose the last moment of work but never damages the file |
| One writer thread | An operation is applied in memory first, so the screen shows it at once; the writer commits it in order within milliseconds. The UI never waits for the disk |
| Bulk operations in one transaction | Inserting a macro or renaming a thousand devices is one commit, not a thousand |
| Few indexes | Only parent, kind and both ends of a link, plus an index on a JSON value for a property that is filtered often. Every index costs time on every write |
| Small rows | An edit rewrites its row, so large and rarely read values live in side tables |
| Bulk load on open | Tables are read in ID order into memory, using memory-mapped reads; pages that are not shown are loaded on demand |
| Compact memory model | Objects sit in arrays indexed through their ID; property IDs are small integers; numbers are stored in SI units; repeated texts are stored once |
| Navigation indexes in memory | Device to functions, connection point to target, page to objects, cable to cores. Each operation updates them, so a path step is a lookup, not a search |
| Browser | SQLite compiled to WASM, on the browser's private file system (OPFS), in a worker |

**Objects with hundreds of properties.** A placed function may have 600 to 1,000 properties. It stays fast because:

- An empty column costs one byte in the row.
- Inherited values (from device, containing region, part, symbol, page or default) are resolved when read.
- Computed values live in the results cache.
- Rows are decoded once into the in-memory model, so an edit is one update in memory and one small row write.
- Children are rows, not arrays; geometry is separate; CI warns when a value exceeds its size budget.
