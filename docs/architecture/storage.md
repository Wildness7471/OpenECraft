# Storage

The project folder, its JSON files, library items, hashes and master libraries, tables, backends, backups and the speed of the storage layer.

**In short:** a project is a folder of readable JSON files ([ADR 0015](../adr/0015-json-project-store.md)). It holds a
small project file that people open, the project data split into files per page and groups of records, and the
project's library items and documents as ordinary files. Copying the folder copies the whole project, and git can
diff, merge and review it.

```text
Plant A/
  Plant A.oecproj            the file people open: name, format version, state, the project's ID and the master
                             libraries it uses, in order
  project.json               the index: layout version, page order, small project-wide fields
  pages/                     per page its engineering file (`17.json`: symbols, wires, definition points, one
                             object per line) and, when the page has drawn content, its graphics file
                             (`17.graphics.json`: lines, shapes, free texts, dimensions, pictures)
  data/                      records (devices, cables, terminal strips, …) grouped 16 of a kind per file by a key
                             that follows from the ID; one file per part, in a folder per manufacturer;
                             `clients/<n>.json`, one file per client number; one file per area of the project-wide
                             data
  journal/                   the operation journal: operations not yet folded into the files (not in git)
  revisions/                 revision snapshots: the list of file hashes at each revision and the files that
                             changed, once each by hash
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
  history/                   the full history: folded operations as JSON lines, one segment per client, editing
                             session and day (UTC); committed to git, like the rest of the project
  backup.oecz                one daily backup of the project (section [Backups and integrity](#backups-and-integrity))
  .cache/                    open cache, results cache and search indexes; can always be deleted and rebuilt
  .session/                  one file per session, the highest number is the host's lease (section [Collaboration on a network share](collaboration.md#collaboration-on-a-network-share))
  .lock                      held, with an exclusive lock of the operating system, by the program that writes the
                             project on a local disk (on a share the `.session/` lease is the only guard); a second program joins it as a client (section [Several programs on one computer](collaboration.md#several-programs-on-one-computer))
  .save/                     saves staged by the host of a shared session, per session number
  .gitignore                 `journal/`, `.cache/`, `.session/`, `.save/`, `.lock`, `output/`, `backup.oecz`
  .gitattributes             no line-end conversion of any project file (`history/**` and `*.jsonl` included, so the
                             hash chain of the history holds) and the merge driver for `project.json`, `pages/`, `data/`
```

Pictures and models that belong to one library item sit in a folder of the same name beside its JSON file.

The same folder serves local projects, server projects, client copies and archives. For sending by email, a project
is packed into one archive file (`.oecz`) and unpacked again; the archive holds `history/` unless it is exported
without history (3.15).

**The project file** ([EPLAN's link file](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-041](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-042](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)). Its benefits are kept here:

- It is the one item people double-click, with a file type and icon of its own, so a project looks like one file in
  the file manager and in file dialogs.
- It marks the folder as a project, so tools and searches find projects without reading their data.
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
  format version, displayed name and content. Keys are written in a fixed order with one value per line, so a change
  shows as a small diff in git.
- No hash, revision or changed date in the item file (decided 2026-12-03): two branches that edit an item in
  parallel would always conflict on those lines, and GitHub's merge button does not run the merge driver. The hash
  is computed from the content (and kept in the open cache); the revisions, with their previous hash, date and
  author, are entries of the history of the folder that holds the item (`history/`).
- Built so far (3.4 PRs 1 and 2; `openecraft_core::storage::library`): `library/general/<kind>/<stem>.json` with the
  kinds `symbol`, `macro`, `title_block`, `plot_frame`, `report_scheme`, `property_scheme`, `function_definition`,
  `property`, `table`, `rule_set`, `page_template`, `layer`, `plot_style`, `report_form` and `dictionary_entry`, the
  order of a kind in `<kind>.order.json`. A report form is keyed by its report, a dictionary entry by its source
  text (one file per text with all its translations). The folder layout is 3 with the first kinds and 4 once a
  layer, plot style, report form or dictionary entry is a file: a build that does not know a kind refuses the folder
  instead of dropping its items. A folder written before is read from the index and the data files, and its
  first save moves the items. Left for later PRs: the IDs of a migration are minted at random (not the same twice),
  and the part files of the `.oecp` split export and of the web save carry the ID derived from the key until a
  folder save gives them a UUIDv7.
- Built in 3.6 (`openecraft_core::standards`): the items of a standard beside General are files
  `library/<standard>/<kind>/<stem>.json` (the standard a lower case name of letters, digits, `_` and `-`). In memory they
  are `Project::standards` (the list, the lists of kinds, pins and the items as the JSON of their kind, sorted by
  standard, kind and key); the index holds the small settings and `storage::library::extract` / `restore` move the
  items to and from their files, so the folder, the split export, `.oecz` and the open cache carry them alike. The
  folder layout is 5 once such a file exists: a build of layout 4 would read the project without them. The manifest's
  `standards` field is not written from the list yet. A `.json` file under `library/<standard>/<kind>/` that is no item
  envelope is not ours: it is skipped on load and kept on save. The history lines (3.13) carry the standard
  (`standard`, left out for General), so the revisions of one key in several standards are kept apart; a sync of
  items judges each standard's item by its own log.
- Built in 3.13 (`storage::library::revisions`, `store::layout::revisions`): the hash of an item is the BLAKE3 hash of its
  canonical `item` (not its ID). Every save and commit of a folder appends a line for each item whose content changed
  to `history/library/<UTC day>.jsonl` (kind, key, hash, previous hash, time, author, front end), which is committed to
  git and kept out of the item file; the full history of 3.15 will take these lines over. `ProjectFolder::sync_library`
  (command line and MCP tool `library_sync`) takes the items of another folder: a new item is added, an item in place is
  replaced only by a newer revision (the table below, with the date of the last revision when neither hash is in the
  other's history); an older copy, and an item with no history on either side, is left and reported.
  `library_item_revisions` lists every item with its hash and revisions. A renamed key starts a new line of revisions.
  Only what reached the disk is a revision (a file another program changed is skipped by a save and logged by none).
  A removed item is a line too (`removed`, empty hash, the hash it had as `previous`), so a sync does not bring it back
  from a copy with that hash in its history ("removed here"). `.gitattributes` sets `merge=union` for
  `history/**/*.jsonl` (lines of two users are both kept; the order does not matter); it is written only when the file
  is missing, so a folder made before needs the line added by hand.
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

**Documents and models** are ordinary files with readable names. The project's records refer to each by its hidden ID.

**In the browser** the project folder lives in the browser's private file system (OPFS). It is opened from and saved
to a `.oecz` archive, or, in browsers that allow it, a folder on the computer. The first tab that opens a project is
its host and writes it; a second tab joins that tab as a client, as a guest joins a shared session, and takes over
when the host tab closes.

**One file system layer.** The stores, the operation journal and the caches reach files only through a small file
system interface (read, write, rename, list with size and time, flush, lock), with one implementation per platform:
the local disk on desktops and servers, OPFS through a worker in the browser, and later the app storage and document
providers of tablets and phones, which hand out handles rather than paths. Nothing else in the engine calls the
operating system's file functions.

**Hash and date together.** The hash says whether two copies differ. Every hash of the project is BLAKE3: library
items, `journal/folded.json`, the open cache, snapshots and the tracking of the split files (BLAKE3 since plan 3.25 PR 1;
the names of record files, the names of embedded files and the IDs of library items are still derived with SHA-256 until
plans 3.25 PR 3 to 5 and 3.13 replace them). The item's history and its date say
which copy is newer, so an older version is never taken over a newer one.

- Every library item, document, model and cached result records the hash of its content.
- Every change of a library item is a history entry with the new hash, the hash of the revision it was made from
  (previous hash), the date and the author. The date comes from that entry; the file system's date is not used,
  because copying can keep it, change it or set it back.
- Comparing the project's copy with a library copy:

| Case | Result |
| --- | --- |
| Same hash | Same item; nothing to do |
| The project's hash is in the library copy's history | The library copy is newer; the update is offered with a diff |
| The library copy's hash is in the project's history | The project's copy is newer; nothing is taken, and the project's copy can be sent back to the library |
| Neither hash is in the other's history | Both were changed. The diff is shown with both dates, the newer date is proposed, and the user decides |
| No history, for example an item from outside | The date of the last git commit of the file, or else of the file, is proposed, with a warning, and the user decides |

- Hashing is fast enough to check every file on open: BLAKE3 reads several gigabytes per second, so a library of
  thousands of items takes milliseconds.
- A cached result is valid only while the hashes of its inputs match.

**Files.** The project data is split so that a change touches few files and shows as a small diff, and the files
of a project depend only on its content: saving an unchanged project changes nothing. Connections have no file: they
are generated, and their user data sits on definition points of the page ([domain-model.md](domain-model.md#connections-and-definition-points)).

| Part | Design |
| --- | --- |
| Pages | Engineering file `pages/<id>.json` (`pages/0.17.json`): the page's own properties, then its symbols, wires, definition points, structure and macro boxes, one property per line; everything a check, report or connection reads. Graphics file `pages/<id>.graphics.json`, only when the page has any: lines, shapes, free texts, dimensions, pictures |
| Records | Grouped 16 of a kind per file by default (a project setting per kind: 1, 16, 64 or 256), by kind blocks: aligned blocks of IDs reserved for the kind from the client's counter ([plan 3.25](../roadmap/plans/3-25-readable-files.md#grouping-key-open)); a file is named by its range (`data/devices/0.0-15.json`) and is a JSON object keyed by ID, one property per line. A record changes file only by the size rule (one above 64 KB gets a file of its own, named by its ID, and goes back below 48 KB) or a relayout of its kind. Parts have one file each, `data/parts/<prefix>/<rest of the number>.json`, the same file as in the parts library: the part number is written exactly in the file, and the file name is only a safe form of it |
| Project-wide data | One file per area (`data/<area>.json`): settings, numbering, forms in use |
| Properties | A JSON object per object, keyed by property ID, in a fixed order; empty means not set, so inherited values still apply |
| Multilingual values | A small JSON object per value, one entry per language |
| Large values | Long texts and notes as values of their own lines; embedded files in `documents/` by hash |
| Order | Lists keep their order in an `order.json` beside the records, so adding a record does not rewrite the others |

**Engineering and graphics of a page.** What any check, report, connection or cross reference reads is engineering
(`pages/<id>.json`, always); what is only drawn is graphics (`pages/<id>.graphics.json`, only when the page has any;
`openecraft_core::storage::page`). A folder whose pages have no graphics file (the first files of layout 2) is read as
before: the layout number stays 2. A test lists every `Page` field on one side and fails for a new field in neither.
Readers were listed in `netlist`, `analysis`, `checks`, `reports`, `references`, `functions`, `device_boxes` and the
other modules that read a page (`rg "\.(texts|shapes|dimensions|images|document)\b"`):

| Field of `Page` | Side | Read by |
| --- | --- | --- |
| `id`, `name`, `description`, `section`, `kind`, `locked`, `generated`, `condition`, `scale`, `title_block`, `frame`, `values`, `designation` | engineering | page lists, references, reports, title blocks, options |
| `assignment`, `function`, `installation`, `location`, `other`, `product`, `structure_boxes` | engineering | structure of the devices (`structure::scope`), checks |
| `symbols`, `wires`, `junctions`, `conn_defs`, `cable_defs`, `macro_boxes` | engineering | netlist, devices, cross references, every check and report |
| `moved_lines` | engineering | check "Lines left by a move", routing |
| `plan`, `model`, `report` | engineering | what an installation plan, a model view and a report page show (reports, exports) |
| `texts` of a page with a path function text | engineering | `text::path_function` (function texts of the devices in a column); all texts of the page stay together so that their order survives |
| `texts` (otherwise), `shapes`, `dimensions`, `images`, `document` | graphics | drawing, export, search and replace, layers, selection; two readers need the page whole and are named exceptions to the rule (decided 2026-12-09: the plan says a field any check or report reads is engineering; these two are accepted exceptions): the report `revision_overview` compares them with the revision (`revision::changes`), and the check "Project languages" counts the free texts that lack a translation (`translation::missing`). Both read the graphics files too once a project is open; the analysis of a project without its graphics files differs from the whole one only in those two |
| fields this version does not know (`extra`) | engineering | kept as they were read |

**One property per line, not one file per object.** Every property of a record, a page and each symbol or wire on
it is one line in a fixed key order (`id`, `name`, `tag`, then the order of the type), defaults left out (the types skip them);
a point stays inline (`{"x": 120, "y": 80}`), a list of points has one
point per line, a whole number is written without `.0`, the `id` of an object as `"client.counter"`, and length never changes the layout. Moving a symbol or renaming a device is a one-line diff and the merge
driver (`merge_project_file`) merges two branches by line and record. Splitting further, a file per symbol or per
device, would give the same diffs with hundreds of thousands of files in a large project, and git, sync tools and an open
without the cache would handle them all: a 2,000-page project with 80,000 devices is 84,000 files with one file per record and about 7,000 with
groups of 16. Files are written to a temporary file and renamed, through the save journal, so a save is all or nothing.
Plan [3.25](../roadmap/plans/3-25-readable-files.md) builds this form.

**Every object is keyed by a hidden ID.** No user-facing value is ever a key or a reference. In the files an ID is
written `"client.counter"` (`"3.17"`: object 17 of client 3); in memory it is a 64-bit number ([ADR 0001](../adr/0001-object-ids.md)).

- **Client numbers of working copies** (`openecraft_core::workcopy`, roadmap 3.28): each computer takes a random
  unused client number for a project and registers it in `data/clients/<n>.json` (`{"computer": "<ID>"}`); its
  random computer ID and, per project, the counter and the open block of each kind are kept in the settings folder,
  outside git. There is no `data/next_id.json` any more: a folder that still has one is read once (the counter of
  client 0) and the file goes with the next save. A client file of another computer under the number a copy used is a
  clash after a pull: the copy takes a new number and renumbers its unpushed objects. The project server joins with
  the lowest unused number (`Clients::join`); its own counter stays in its state file until item 5.18.
- Every object has a hidden ID: objects, geometry, connectivity, links, operations, snapshots, library items,
  documents and models. A record's file follows from its ID (its group's range, or the ID itself for a large record).
- Objects refer to each other only by these IDs. A function points to its device by the device's ID; a definition
  point points to its line, or for an unplaced connection to its two connection points, by their IDs.
- Device tags, page numbers, terminal numbers and other names are stored as properties. Renaming one changes a
  value, never a key or a file name, so no other object changes.
- Exports and interchange files keep the IDs, so an export can be imported again without breaking references.

**Backends**

- A small `ProjectStore` interface over the files: the project folder, the single `.oec` file, the `.oecz` archive
  and memory (tests, the website). They hold the same project and convert both ways, keeping their IDs.
- Features that look like a database's (history, revisions and comparisons, branches, queries on large projects)
  are built on the files, the operation journal and in-memory indexes; the rest of the engine knows no backend.
- One test suite runs on every backend. A database backend can be added behind the same interface if a measured need
  appears; none is planned. SQLite may serve only as a rebuildable index in `.cache/`.

## Interchange

- `.oec` (one file) and `.oecz` (an archive) hold the same project as the folder and convert both ways.
- A project folder can live on a network share. Only one app ever writes its files there, the host of the session
  (section [Collaboration on a network share](collaboration.md#collaboration-on-a-network-share)), because file
  locks are unreliable when several computers write to a share.
- A folder synchronised by a cloud service (OneDrive, Dropbox, Google Drive) serves one user at a time: the service
  copies files late and cannot create a session file exclusively, so two computers could each host and the service
  would make conflict copies. The editor recognises such a folder, warns, and offers the project server or git for
  a team.

Resolves [AG-22](coverage.md#ag-22-exchange-foreign-ids-import-mapping-external-editing-export-profiles).

Importers and exporters are plugins ([automation.md](automation.md#extension-points)); what follows is what the
engine gives them so that every format behaves alike.

**Foreign keys.** Records of the kind `foreign_keys` hold (object ID, system, foreign ID), unique on (system, foreign ID).
A system is a name such as a PLC exchange format, an automation markup language, a spreadsheet round trip or a
customer's ERP. A foreign key is data of the project: it is set by an operation, so it is logged, undone and shared,
and an object can have one per system.

**Import.** An importer reads a file and produces **proposed operations**, never writes:

1. *Match.* Each record is matched to an existing object first by foreign key, then by the key of the **import
   scheme** for its kind (a format expression such as the device tag, as for unrelated projects in
   [queries.md](queries.md#comparison)), else it is new. Ambiguous matches are listed, not guessed.
2. *Map.* The scheme's **field assignment** maps columns or elements of the file to property IDs, with a conversion
   expression and a status per field (found, missing, ignored) ([E-16-176](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/16-panel-layout.md),
   [E-18-111](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/18-preplanning.md)). The **import rules** of the scheme say what to do with an empty
   value (keep the filled one), an object in the project and not in the file (leave, mark, delete) and which
   property is the key ([E-10-068](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/10-plc-bus.md), [E-16-177](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/16-panel-layout.md),
   [E-13-068](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/13-parts.md), [E-13-088](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/13-parts.md)).
3. *Preview.* The result is a diff of operations (added, changed, deleted, with old and new values) shown for
   acceptance; accepting applies it as one batch and one undo step, with validation in `report` mode
   ([properties.md](properties.md#validation-and-protection)). A rejected row changes nothing.
4. *Record.* New objects get their foreign key for the system.

**External editing** ([E-21-001](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/21-import-export.md), [E-21-011](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/21-import-export.md))
is an export with the object IDs as foreign keys of the system `openecraft`, followed by an import by that key: no
scheme key is needed, and a row whose object was deleted meanwhile is reported.

**Export profile.** One scheme per target (`schemes/export`): the exporter, the object set, columns or fields as
formats, the languages ([properties.md](properties.md#translation)), the characters the target accepts and which
foreign-key system to write. Profiles cover labels and signs, manufacturing and production files and the exchange
formats ([E-21-068](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/21-import-export.md), [E-26-057](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/26-manufacturing.md),
[E-26-062](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/26-manufacturing.md)); the exporter only takes the profile as parameters. Shipped
profiles are library items that can be copied and changed.

**Open question 7** (which exports keep the IDs) is decided as follows. OpenECraft's own formats keep the IDs. An
interchange format that has a place for a globally unique identifier ([E-10-062](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/10-plc-bus.md))
gets one **derived from the project ID and the object ID** (a name-based UUID), so nothing is stored and the same
object always gets the same GUID; the import maps it back by the system `openecraft`. Formats without such a place
get no ID and are matched by scheme key. `open-questions.md` item 7 can be closed with this.

Pictures, documents and master data of a format that are not project data (an archive of the data portal, a
catalog file) are read by importers into library items or parts, not into the project's objects
([E-21-080](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/21-import-export.md), [E-13-088](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/13-parts.md)).

## Settings and maintenance

Resolves [AG-24](coverage.md#ag-24-settings-levels-and-project-maintenance).

**Levels.** A setting is a property with a definition, so the override levels of
[properties.md](properties.md#property-definitions) apply: program default, company (a master library's
`schemes/settings` item), workstation, user and project. The **project's settings are properties of the project
record**, stored with the project and shared in a session; the other levels are files outside the project (the user's
and the workstation's profile, the master library), never part of it. A setting shows the level it comes from and
can be reset to the level above ([E-01-010](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)).

- **Schemes.** A settings scheme is a `schemes/settings` item holding values for a set of settings; applying one is a
  batch that sets those properties. Comparison schemes for settings ([queries.md](queries.md#comparison)) read the
  same properties.
- **Export and import of settings** write and read a scheme item for the chosen levels and areas, including the
  user-level areas that are not properties (property configuration, dialog memory, layouts of panes) as items of
  their own kinds ([E-01-016](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-192](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)).

**Maintenance commands.** Each is a command of a built-in plugin, shown in the editor, the command line and MCP, and
is either an operation (undoable) or a job (not undoable, with a backup first, and recorded in the history as a
maintenance entry).

| Command | Kind | What it does |
| --- | --- | --- |
| Compress project | Batch of operations | Removes what a scheme names: unplaced functions and connections, unused data, completed-planning data, optionally limited by a filter of the structure ([E-01-110](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-111](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)); previewed as a list |
| Remove unused library items | Batch | Removes items nothing refers to, found through the index of links |
| Remove resolved state | Batch | Drops finding states and counters whose findings or scopes no longer exist ([queries.md](queries.md#checks)) |
| Reorganise | Job | Folds the operation journal into the files, rewrites every file in the current layout, removes files nothing refers to and rebuilds the caches; the integrity check runs after ([E-01-112](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)) |
| Synchronise from a master or another project | Batch | Offers layers, property definitions, arrangements, check schemes, report templates and settings from a source with the diff of the hash and date rules above; the same mechanism as updating a library ([E-01-120](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md), [E-01-121](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)) |
| Collect referenced files | Batch | Copies documents and pictures referenced by path into `documents/`, so a backup or archive holds them ([E-01-132](https://github.com/Wildness7471/OpenECraft/blob/docs/eplan-reference/docs/eplan-reference/01-project.md)) |

Compress never touches what the checks or a released revision need; it refuses and lists the objects instead.

## Backups and integrity

**Can a project be damaged?** A half-finished write cannot damage it. Every operation is appended to the operation
journal at once; the files are written through the save journal (changed files beside the old ones, a journal that
names them, then the renames), so after a crash or power cut the project is as it was before the save or after it,
and the operation journal replays what was not folded yet. For a power cut this needs the order of a durable fold:
the new files and the save journal are flushed to the disk before the renames, and the folder after them, before
any journal line is dropped (plan [3.26](../roadmap/plans/3-26-operation-journal.md#folding); `arch/next` flushes
nothing yet, so today only a crash of the app is covered). Library files are written to a temporary file and
renamed. What can still damage a project is outside the software: a failing disk, a share that reports a write as
done before it is, a bad text merge, or a project copied while it is open. Against these:

- **Integrity check on open:** the hashes of the files against the index, a parse of every file read, and the
  checks of `check_project_data` (IDs used twice, references to missing objects); a full check can be run by hand.
- **After a git merge** a file that git merged as text, with both versions in it, is named on open, and
  `check_project_data --repair` renumbers IDs used twice.
- **One daily backup:** once a day while the project is edited, `backup.oecz` is replaced by a fresh archive of the
  project, written from memory while people keep working. Only this one backup is kept in the project folder;
  keeping older copies is left to git or to the storage the project sits on.
- **Before an upgrade** the backup is refreshed, and it is then not replaced for seven days, so the state before the
  upgrade stays at hand.
- **Repair:** a damaged file is restored from the backup and the operations made since are replayed from the
  operation journal and `history/`, so at most the last moment of work is lost.
- **Copying safely:** copying or archiving a project from the app first folds the journal; the `.lock` file warns
  when a project is copied while it is open.
- **Write errors:** when the journal cannot be written (disk full, a lost share or USB drive), the editor keeps the
  operations in memory, turns read-only with a banner that says why, and writes them as soon as it can; a fold that
  fails, or a rename refused because another program holds the file (antivirus, search indexer, sync tools on
  Windows), is retried with backoff. Nothing confirmed is dropped.

## Speed of the storage layer

Measured on the synthetic project of `storage/folder/tests.rs` (`large_project_timings`, since replaced by `storage_benchmark_at_the_size_of_the_environment`, release, 4 cores, Linux
container on ext4), with today's split format (one file per record, single-line files). Ranges are the lowest and
highest of 2 to 3 runs on 2026-12-02 and 2026-12-03; the container's disk is noisy, so take them as orders of
magnitude, not budgets:

| Project | Files | First save | Save, one page changed | Save, one device changed | Save, nothing changed | Open split / single `.oec` | Netlist | Full analysis |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 500 pages, 20,000 devices | 22,561 | 0.7–2.5 s | 99–141 ms | 191–295 ms | 104–114 ms | 1.3–1.9 s / 0.45–0.66 s | 10–11 ms | 0.35–0.6 s |
| 2,000 pages, 80,000 devices | 84,065 | 7–28 s | 471–546 ms | 871–1,113 ms | 415–538 ms | 2.3–6.5 s / 0.64–0.72 s | 45–74 ms | 6.1–6.3 s |

- A save still compares the whole project to find what changed, so even a save with nothing changed grows with the
  project; the operation journal (3.26) and grouped files (3.25) make it depend only on what changed.
- Opening reads every file: the split files cost about 20 to 70 µs each over the single file at 2,000 pages.
- Full analysis is the steepest curve (4 times the pages, about 10 times the time, and the cache of a one-page change
  barely helps): incremental analysis (2.4) matters more for speed than anything in storage.
- Every file takes at least one 4 KB block: 80,000 device files of 95 bytes each used 315 MB on disk for 7.4 MB of
  data; the same records in 79 group files used 7.7 MB (measured 2026-12-03).
- The synthetic pages are light (57 MB of JSON at 2,000 pages against 49 MB at 500), so real projects will be slower
  to analyse and save. Plan 3.25 PR 6 repeats the measurements at 500, 2,000 and 5,000 pages.

After plan 3.25 PR 1 (`storage::canonical`, layout 2) the files are pretty printed, so a 2,000-page project has more bytes and
lines than the one-line files above; `storage_benchmark_at_the_size_of_the_environment` at its default size (20 pages, debug build,
one run) gives 484 files, 0.5 MB of data and 2.4 MB on disk for the one-file-per-record layout, and a first save, an open and a
save of one changed device within the noise of the runs before. The large sizes below were not measured again with it.

### Measured on Windows (2026-12-08, plan 3.25 PR 6)

`storage_benchmark_at_the_size_of_the_environment` in `storage/folder/tests.rs` (ignored; `OEC_PAGES`, `OEC_DEVICES` extra
synthetic devices, `OEC_GIT=0` without git; `cargo test -p openecraft-core --release storage_benchmark_at -- --ignored --nocapture`).
Reference project `sample::bench_project` (about 13 devices a page, so 500 pages have 6,378 devices and 2,000 pages 25,539;
the third row adds 20,000 devices to 500 pages). Windows 11, local disk (type and antivirus not recorded),
release build, one run each, so take the times as orders of magnitude. Not done: 5,000 pages (about 64,000 files: would take
over 30 minutes at the measured speed of 1 to 4 ms a file), a network share, Linux, and a cold open (the open comes right
after the save, so the files are in the cache of the system; the figure in brackets is a read and JSON parse of every file
without building the model). Today's first save also serializes the model; the prototype's only writes files it was given.

"Macro" is one page changed plus 10 devices added. Times in ms. "git add / status" is `git add -A` of the whole folder and
`git status --porcelain` after the macro edit.

| Project and format | Files | Bytes / on disk (4 KB blocks) | First save | Open (read + parse only) | Save, nothing changed | Save, one macro | git add / status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 500 pages, today: one file per record | 7,023 | 3.7 MB / 31.1 MB | 6,790 | 9,894 (5,332) | 94 | 157 (14 files) | 24,158 / 97 |
| prototype, groups of 1 | 7,023 | 7.5 MB / 34.8 MB | 6,295 | 8,058 | | 7 (14 files) | 22,497 / 66 |
| prototype, groups of 16 | 915 | 7.9 MB / 10.0 MB | 708 | 996 | | 6 (6 files) | 2,840 / 69 |
| prototype, groups of 64 | 609 | 7.9 MB / 9.6 MB | 448 | 693 | | 4 (5 files) | 1,930 / 69 |
| prototype, groups of 256 | 533 | 7.9 MB / 9.6 MB | 462 | 826 | | 4 (5 files) | 1,853 / 76 |
| 500 pages + 20,000 devices, today | 27,024 | 6.5 MB / 114.1 MB | 26,133 | 33,374 (19,480) | 295 | 306 (14 files) | 197,158 / 84 |
| prototype, groups of 1 | 27,024 | 13.0 MB / 119.4 MB | 22,071 | 29,524 | | 11 (14 files) | 82,106 / 84 |
| prototype, groups of 16 | 2,166 | 14.4 MB / 17.7 MB | 1,762 | 2,437 | | 8 (6 files) | 6,743 / 70 |
| prototype, groups of 64 | 923 | 14.4 MB / 17.1 MB | 781 | 1,074 | | 4 (5 files) | 3,501 / 97 |
| prototype, groups of 256 | 613 | 14.4 MB / 16.3 MB | 471 | 825 | | 6 (5 files) | 2,385 / 137 |
| 2,000 pages, today | 28,044 | 14.5 MB / 123.8 MB | 24,479 | 33,283 (21,395) | 358 | 338 (14 files) | 106,645 / 102 |
| prototype, groups of 1 | 28,044 | 28.3 MB / 137.4 MB | 23,351 | 32,677 | | 15 (14 files) | 141,543 / 99 |
| prototype, groups of 16 | 3,635 | 29.6 MB / 37.5 MB | 3,098 | 4,526 | | 4 (5 files) | 11,278 / 94 |
| prototype, groups of 64 | 2,415 | 29.6 MB / 35.9 MB | 1,980 | 3,500 | | 4 (5 files) | 8,612 / 78 |
| prototype, groups of 256 | 2,109 | 29.6 MB / 35.9 MB | 1,653 | 3,406 | | 3 (5 files) | 6,842 / 76 |

- On Windows the cost is the number of files, not the bytes: a first save and an open take about 1 ms a file, `git add` 3 to
  7 ms a file. Groups of 16 cut files by 8 to 12 times and every one of these times by about the same.
- The prototype writes only the changed files in a macro save (a group file holds the new devices: they join the open
  group of their kind), so its macro time is the time to write 5 to 6 small files; today's figure also includes the save's
  comparison of the whole project (94 to 358 ms with nothing changed), which the prototype leaves out. Do not read the
  two columns as like for like.
- Pretty printing (one property per line, points not yet kept inline) doubles the bytes (13 vs 6.5 MB); grouping removes
  the block waste, so groups of 16 take 3 to 6 times less disk than today's files.
- Groups of 64 and 256 gain little over 16 (1.2 to 1.9 times fewer files, 1.1 to 1.5 times faster) at 4 to 16 times the bytes
  rewritten per edit; the macro save was within noise at all sizes.
- The prototype is a test helper (`grouped`), not the planned writer: it parses and prints with `serde_json`, groups by
  stable place (a new record joins the open group of its kind) and leaves the ID blocks, defaults and inline points of
  the plan out. The open of the prototype is a read and parse of every file, not a model build, so compare it with the
  bracketed figure of today's format.

### Baseline with 30 properties a device (2026-12-09, plan 3.25 PR 6)

Same machine and test as above, repeated after PR 1, 3 and 4, on the split export (`storage::folder`, the `.oecp` index; "real
writer" below), not the project folder the editor saves since, with every synthetic device carrying 30 properties (a record of
about 1 KB, `PROPERTIES` in `storage/folder/tests.rs`) and no extra devices (`OEC_DEVICES=0`); `OEC_GROUP` sets the group
size of the cables and harnesses (the project setting `group_sizes`, so the writer is unchanged) and of the prototype. One run
each; the times of one row vary by 10 to 40 % between runs, so compare orders of magnitude. Times in ms: first save, open (read
and parse only, files in the cache of the system), save with nothing changed, save of one macro, and `git add` / `git status` /
`git clone` of the folder. The real writer groups only cables and harnesses (`Rule::Group`); devices are still one file each,
which is why its file count stays near the device count whatever the group size.

| Pages (devices) | Format | Files | Bytes / on disk | First save | Open (parse only) | Save, nothing changed | Save, one macro | git add / status / clone |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 500 (6,378) | real writer, group 16 | 6,911 | 4.9 MB / 31.3 MB | 8,199 | 12,407 (6,150) | 908 | 821 | 31,548 / 76 / 10,044 |
| | real writer, group 1 / 64 / 256 | 7,022 / 6,905 / 6,904 | same | 6,845 / 6,389 / 6,665 | 9,863 / 8,941 / 8,708 | 992 / 662 / 598 | 649 / 695 / 618 | 26,533 / 29,712 / 24,951 · 73–78 · 8,015 / 8,888 / 12,139 |
| | prototype, group 1 / 16 / 64 / 256 | 6,911 / 915 / 615 / 540 | 6.3 / 6.7 / 6.7 / 6.7 MB; 32.8 / 8.3 / 7.9 / 7.7 MB | 5,627 / 798 / 503 / 596 | 8,647 / 1,322 / 695 / 2,002 | n/a | 103 / 4 / 5 / 11 | 24,966 / 3,451 / 1,966 / 5,114 · 85–166 · 8,514 / 5,767 / 3,387 / 7,769 |
| 2,000 (25,539) | real writer, group 16 | 27,594 | 19.0 MB / 124.2 MB | 25,714 | 44,318 (18,856) | 2,366 | 2,264 | 163,376 / 101 / 29,141 |
| | real writer, group 1 / 64 / 256 | 28,043 / 27,572 / 27,566 | same | 25,271 / 25,551 / 24,959 | 33,933 / 33,503 / 33,156 | 2,249 / 2,251 / 2,459 | 2,216 / 2,312 / 2,164 | 107,515 / 102,108 / 102,330 · 97–110 · 31,679 / 30,153 / 31,121 |
| | prototype, group 1 / 16 / 64 / 256 | 27,594 / 3,635 / 2,437 / 2,137 | 23.0 / 24.2 / 24.2 / 24.2 MB; 128.7 / 30.7 / 29.0 / 28.2 MB | 23,055 / 2,707 / 1,872 / 1,704 | 32,581 / 4,290 / 3,086 / 3,121 | n/a | 378 / 4 / 8 / 6 | 96,718 / 12,596 / 7,765 / 7,389 · 80–103 · 29,965 / 17,402 / 11,862 / 12,678 |
| 5,000 (63,657) | real writer, group 16 | 68,757 | 47.1 MB / 309.0 MB | 66,631 | 84,379 (57,601) | 5,630 | 5,460 | 414,150 / 138 / 74,831 |
| | prototype, group 16 | 9,062 | 59.2 MB / 75.1 MB | 7,204 | 12,026 | n/a | 7 | 29,460 / 94 / 10,458 |

Not measured: the other group sizes at 5,000 pages (a run of one size takes 20 minutes and the real writer's rows hardly
depend on the group size), a cold open (Windows has no cache drop without administrator rights; the open comes right after the
save), Linux and a network share. To measure them, on that machine and with a release build:

```bash
for p in 500 2000 5000; do for g in 1 16 64 256; do
  OEC_PAGES=$p OEC_DEVICES=0 OEC_GROUP=$g cargo test -p openecraft-core --release \
    storage_benchmark_at -- --ignored --nocapture | grep -E '^\||pages,'
done; done
# network share: set TMPDIR (Linux, macOS) or TEMP (Windows) to a folder on the share first;
# cold open: after a run, drop the cache (Linux: sync; echo 3 | sudo tee /proc/sys/vm/drop_caches) and open the folder.
```

Findings:

- The cost is still the number of files: groups of 16 cut the prototype's first save, open, `git add` and `git clone` by 8 to 12
  times (at 5,000 pages: 7 s against 67 s, 12 s against 84 s, 29 s against 414 s), groups of 64 and 256 gain 1.1 to 1.5 times
  more; the macro save is a few ms at every group size, for 16 as for 256. The default of 16 stands.
- `git status` stays about 100 ms at every size and format; `git clone` takes a third of `git add` (it packs the objects).
- Save with nothing changed grows with the project (0.9, 2.3 and 5.6 s at 500, 2,000 and 5,000 pages) and so does the macro save
  of the real writer, because every save still compares the whole project. Only the prototype, which writes the files it
  is given, is independent of the size (4 to 7 ms).
- **Done-when 4 does not hold yet.** The figures above are the baseline for later steps (no earlier figure has the same
  records, so no step is slower than it). But "saving one changed device does not grow with the project" needs the writer to
  know what changed (operation journal 3.26; the first step is the prototype's 4 to 7 ms). The file count of done-when 3 is
  not met either until devices are grouped: 27,594 files at 2,000 pages with 25,539 devices.

### The project folder with its library files (2026-12-14, plan 3.25 PR 6)

The same test after 3.25a PR 1 to 4 and 7, 3.18, 3.17a and 3.4 PR 1, now through `store::ProjectFolder` as the editor saves
(folder layout 3: `project.json`, pages, records, `library/` item files, `.oecproj` manifest): first save is
`ProjectFolder::create_at`; open is `load()`, the first of the day with its daily backup (`.session/backups/`), then again;
save with nothing changed is `save()`; the macro (one page changed, 10 devices added) is written as `Session::flush_store`
writes an edit, `Changeset::between` and `commit`. The benchmark project has a title block for every 20 pages as library
items (26, 101 and 251 library files). Machine: Intel Core i7-12700 (20 threads), 64 GB, Micron NVMe SSD 512 GB (local),
Windows 11 Pro build 26300, git 2.53, release build, `OEC_DEVICES=0` and no `OEC_GROUP` (the folder with its default group size 16
for cables and harnesses, the prototype at all four sizes). One run each; times in ms.

| Pages (devices) | Format | Files | Bytes / on disk | First save | Open: first of the day / again (parse only) | Save, nothing changed | Save, one macro | git add / status / clone |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 500 (6,378) | project folder | 6,938 (26 library) | 13.6 MB / 31.5 MB | 13,365 | 8,508 / 7,551 (5,052) | 7,415 | 6,871 (13 files written) | 23,615 / 86 / 8,545 |
| | prototype, group 1 / 16 / 64 / 256 | 6,911 / 915 / 615 / 540 | 14.9 / 15.7 / 15.7 / 15.7 MB; 32.9 / 18.0 / 17.0 / 16.8 MB | 5,875 / 745 / 489 / 452 | 7,997 / 1,179 / 811 / 713 | n/a | 14 / 5 / 4 / 3 | 23,197 / 2,990 / 2,114 / 1,886 · 80–87 · 8,868 / 5,356 / 3,682 / 3,333 |
| 2,000 (25,539) | project folder | 27,696 (101 library) | 54.0 MB / 125.0 MB | 58,754 | 33,381 / 29,419 (19,023) | 32,000 | 95,258 (13 files written) | 128,354 / 105 / 32,217 |
| | prototype, group 1 / 16 / 64 / 256 | 27,594 / 3,635 / 2,437 / 2,137 | 58.2 / 61.0 / 61.0 / 61.0 MB; 129.4 / 70.4 / 65.7 / 65.1 MB | 22,870 / 2,909 / 1,940 / 1,683 | 33,492 / 4,878 / 3,039 / 2,565 | n/a | 18 / 4 / 4 / 3 | 99,137 / 11,422 / 7,986 / 7,093 · 74–96 · 36,179 / 19,791 / 13,251 / 11,927 |
| 5,000 (63,657) | project folder | 69,009 (251 library) | 135.0 MB / 311.0 MB | 129,793 | 261,301 / 283,422 (68,533) | 276,468 | 251,565 (13 files written) | 605,442 / 251 / 81,033 |
| | prototype, group 1 / 16 / 64 / 256 | 68,757 / 9,062 / 6,077 / 5,331 | 144.6 / 151.6 / 151.6 / 151.6 MB; 321.4 / 174.5 / 162.5 / 161.3 MB | 56,905 / 7,438 / 4,641 / 4,100 | 80,732 / 13,066 / 7,760 / 6,829 | n/a | 12 / 7 / 5 / 8 | 493,717 / 30,664 / 21,701 / 17,723 · 92–129 · 83,973 / 11,506 / 33,155 / 28,477 |

Against the budgets of [speed.md](speed.md) (the others have no budget there):

- **Open a project, < 1 s: missed** at every size, by 8 times at 500 pages, 33 times at 2,000 and over 250 times at 5,000
  (the open again: 7.6, 29 and 283 s). Reading the files alone (the bracketed figure) is 5, 19 and 69 s: the number of files,
  not the model, is most of it. Even the prototype's groups of 16 (1.2, 4.9 and 13 s, read and parse only) miss it.
- **Edit visible and its checks up to date, < 100 ms: missed** where the write of an edit runs on the calling thread
  (`Session::flush_store`, a shortcut until the writer thread of plan 3-1 PR 3): one macro took 6.9, 95 and 252 s. Only 13
  files are written; the time is the comparison. `Changeset::between` keeps a field whole when any of its records changed
  (237 ms at 500 pages), so adding 10 devices hands all 6,391 device files to `commit`, which reads each one back to see that it
  is unchanged, about 1 ms a file on Windows.
- **Done-when 4 does not hold.** The macro save grows with the project (7, 95, 252 s), and the project folder is slower than
  the split export of 2026-12-09 in every step it shares with it (first save 13, 59 and 130 s against 8, 26 and 67 s; the
  macro 6.9 s against 0.8 s at 500 pages): it writes the library files, keeps the IDs and compares by changeset. These rows
  are the baseline of today's layout for the next steps (grouped devices, the operation journal 3.26, the open cache 3.27).
- Groups of 16 remain the choice: 7.6 times fewer files than one per record, and the first save, open and `git add` fall by
  about as much; 64 and 256 gain 1.2 to 1.9 times more. `git status` stays at 74 to 251 ms; for the project folder
  `git clone` is 3 to 7 times faster than `git add`.

Not measured here, left for another machine: Linux, a network share (set `TMPDIR` or `TEMP` to a folder on it, as in the
commands above), and a cold open (Windows has no cache drop without administrator rights: both opens come right after the
save, so the files are in the cache of the system; the open again at 5,000 pages was slower than the first, so take these
times as orders of magnitude). The project folder at group sizes 1, 64 and 256 was not run at 2,000 and 5,000 pages: it groups
only cables and harnesses, so its rows hardly depend on the size (see the split export above).

### The open cache (2026-12-15, roadmap 3.27)

The benchmark above, run again with `.cache/open.bin` (`store/layout/cache.rs`; same test, `OEC_DEVICES=0 OEC_GROUP=16
OEC_GIT=0`, release build). Machine: Intel Core i7-12700 (20 threads), 64 GB, local NVMe SSD, Windows 11 Pro build 26300, 2026-12-15.
One run each. The first open (slow, writes the cache) is the "first of the day" column above; "from the cache" is the open
right after, with the files in the cache of the system and none newer than two seconds (steady state); "right after the
save" is the open that comes straight after the cache was written, where the files written in the two seconds before it are
racily clean and read for their hash (it also renews their stamps, so the next open is the steady state). Memory is the
heap in use after the open (a counting allocator of the test build) and its peak during the open, without the project
the benchmark holds itself.

| Pages (devices) | Files | Cache file | Open from the files | Open from the cache | Open from the cache, right after the save | In memory / peak |
| --- | --- | --- | --- | --- | --- | --- |
| 500 (6,378) | 6,938 | 2.4 MB | 8,738 ms | 74 ms | 827 ms | 42 / 55 MB |
| 2,000 (25,539) | 27,696 | 9.5 MB | 36,534 ms | 274 ms | 1,111 ms | 170 / 222 MB |
| 5,000 (63,657) | 69,009 | 23.7 MB | (not run again, 261,301 above) | 733 ms | 2,252 ms | 435 / 644 MB |

- **Open a project, < 1 s: met from the cache at every size** (74, 274 and 733 ms), 120 to 360 times faster than from the files.
  The steady state is a listing of the folder (9 ms at 6,900 files), one file read and the parse of the pages on all threads.
- **Not met right after a save.** Files written in the last two seconds before the cache listing are read and hashed (1,173 files at
  500 pages, 0.8 s: opening a file on this machine costs about 0.7 ms with the virus scanner running). A real save writes a few
  files; the benchmark writes everything, so its first open after the cache is the worst case.
- A save does not write the cache yet: the next open does (from the files), then the one after it reads the cache.
- **Memory of an open project** (5,000 pages, 63,657 devices): 435 MB resident in the model and 644 MB at the peak of the open
  (compressed chunks and their parsed pages together). That is the figure 3.3 (pages on demand) has to bring down for phones and tablets.
- Windows only, one run: Linux, macOS and a network share are not measured.

### Pages on demand (2026-12-15, roadmap 3.3)

`ProjectFolder::load_lazy` opens a folder without the drawn content of its pages (`texts`, `shapes`, `dimensions`, `images`,
`document`: the graphics side of the table above): a page with a graphics file is `Page::unloaded` and its drawn fields are
empty until `ProjectFolder::load_graphics` reads `pages/<id>.graphics.json`. The open cache keeps the drawn content in a
section of its own, so a lazy open from the cache parses none of it. A save writes no graphics file for an unloaded page and
keeps the one on disk (`Kept`, also for `commit`); `History::sync_graphics` gives the committed project the content that was
loaded, so loading is no step; the archive loads every page first, and a new folder refuses a project with
unloaded pages. A save refuses an unloaded page that gained drawn content, and keeps `documents/` whole while any page is
unloaded (the pictures and documents it names are in graphics files not read). The daily backup is an archive, so a lazy open
from the cache skips it (it would read every graphics file); the first open from the files and every full `load` write it. `ProjectFolder::load` stays a full load.

The benchmark with `OEC_DRAWN=20` (20 free texts and 20 lines on every page), `OEC_DEVICES=0 OEC_GROUP=16 OEC_GIT=0`, release
build, same machine as the 3.27 rows (Intel Core i7-12700, 64 GB, NVMe SSD, Windows 11 Pro build 26300, 2026-12-15, one run
each); both opens from the cache in the same run, memory as above:

| Pages (devices) | Open from the cache | Lazy open | In memory / peak | Lazy in memory / peak | Pages with graphics loaded after one is shown |
| --- | --- | --- | --- | --- | --- |
| 500 (6,378) | 76 ms | 72 ms | 45.3 / 59.0 MB | 42.0 / 55.4 MB | 1 of 500 |
| 2,000 (25,539) | 306 ms | 281 ms | 179.7 / 233.6 MB | 167.7 / 220.6 MB | 1 of 2,000 |
| 5,000 (63,657) | 794 ms | 776 ms | 462.5 / 677.0 MB | 431.7 / 643.3 MB | 1 of 5,000 |

- **Open under 1 s from the cache is met** at every size, with and without the lazy open.
- **Memory is hardly lower here (about 7 %)**: the synthetic pages hold 40 drawn objects each and about 90 KB of engineering
  content (symbols, wires, 13 devices), so the graphics are a small part of what is in memory. A real drawing with frames,
  lines and pictures has far more drawn content per page; no budget for phones and tablets is met or missed by this
  measurement, because it has none to compare with. What the engineering content of 5,000 pages costs (about 430 MB) is
  what is left for 3.27's compact memory model and shared pages.
- The first open from the files still parses every graphics file (the cache is written from the whole project) and the cache
  holds all of them; only the cache hit is lazy.
- The front ends read through `Session::load_graphics` (the editor: the page shown, with the exports of one page and a print of
  it; every other command, tool pane, export and Save as loads all pages first; a save in place keeps the files of pages never
  shown) and `tools::call` (command line and MCP: the page a tool names, otherwise all pages). Loading is no undo step and no write.
- Editor open path (`io::open_project` of a folder, 5,000 pages with one free text and one line each, no engineering content),
  release build, Intel Core i7-12700, Windows 11 Pro build 26300, 2026-12-15, one run, other builds running on the machine: 12.7 s
  from the files (writes the open cache), 689 ms from the cache; 1 of 5,000 pages loaded after one is shown
  (`OEC_PAGES=5000`, test `a_project_folder_opens_without_its_graphics_and_loads_them_with_the_pages_that_are_read`).

| Decision | Why |
| --- | --- |
| Operation journal | An operation is applied in memory first, so the screen shows it at once; a writer thread appends it to the journal within milliseconds. The UI never waits for the disk |
| Batched folds | The changed files are written after 2 s without an edit, at most every 10 s, and at once on Save, close, a branch switch and before a commit, all in one save; a burst of edits writes each file once |
| Only changed files | The writer knows which pages and records an operation touched, so a save writes those files and compares nothing else |
| Bulk operations in one save | Inserting a macro or renaming a thousand devices is one journal entry and one save |
| Open cache | (Built in 3.27: a versioned file of named sections and a BLAKE3 trailer, the model as deflated JSON of the project and of each page, one open and one write on all threads; a hit that hashed files renews their stamps.) `.cache/open.bin` holds a binary image of the model, checked against the size and change time of each file from the folder listing (no file is read when they match) and the hash of any file whose size or time changed; changed files are read in parallel and the cache is updated. A file whose change time is within the file system's time resolution of the moment the cache was written (2 s on FAT and some shares) is hashed anyway, as git does, so an edit of the same size right after the cache was written is not missed |
| Results cache | The same cache layer as the open cache, with the same staleness check: per-page results (the page's scan, its index entries, the findings of local checks) keyed by the BLAKE3 hashes of every input the query read (the page's engineering file and the records, parts, library items and standards it looked up, as the incremental queries record them), the engine version and the language, in `.cache/results/`; a reopen recomputes only changed pages, and project-wide results are rebuilt from the cached per-page ones |
| Indexes at open | The in-memory indexes the engine needs are named and kept in the open cache with the model, so an open does not scan every record: links back to their source, objects made by a generator, finding states by key, library keys, and the last change of each object and page (revision, author, time), derived from `history/` and the journal rather than stored in the files |
| Pages on demand | Opening reads the index, the records and the engineering file of every page (analysis needs them, from the open cache when valid); a page's graphics file is read when the page is shown or exported. On tablets and phones this is required, not only faster: memory, not time, is the limit there |
| Shared pages | Pages and record groups are shared, not copied (`Arc` with copy on write), between the project, the undo history, the inputs of the queries, snapshots and the writer, so a page is held once in memory and a snapshot costs no copy |
| Compact memory model | Objects sit in arrays indexed through their ID; property IDs are small integers; numbers are stored in SI units; repeated texts are stored once |
| Navigation indexes in memory | Device to functions, connection point to target, page to objects, cable to cores. Each operation updates them, so a path step is a lookup, not a search |
| Browser | The same files in the browser's private file system (OPFS), written by a worker through the file system layer; one tab hosts, others join it |

**Objects with hundreds of properties.** A placed function may have 600 to 1,000 properties. It stays fast because:

- A property that is not set is not written.
- Inherited values (from device, containing region, part, symbol, page or default) are resolved when read.
- Computed values live in the results cache.
- Files are decoded once into the in-memory model, so an edit is one update in memory and one journal line.
- Children are objects of their own, not arrays inside a line; geometry is separate; CI warns when a value exceeds its size budget.
