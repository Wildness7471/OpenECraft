# Phase 3: Project file and libraries

Foundations: the project folder, the storage layer, library items, standards and history.

Back to the [roadmap](README.md). Item numbers are stable: rows of the reference link to them.

| # | Item | Needs | Size | Done when |
| --- | --- | --- | --- | --- |
| <a id="3-1"></a>3.1 | Project folder: `.oecproj` project file, `.oecdb` database saved on every operation, with log and snapshots; library items, documents and models as files; `.oecz` archive | – | L | |
| <a id="3-2"></a>3.2 | `ProjectStore` interface with the SQLite implementation | – | M | |
| <a id="3-3"></a>3.3 | Pages loaded on demand | – | M | |
| <a id="3-4"></a>3.4 | One readable JSON file per library item, with a hidden UUIDv7 and a key, in a folder per standard and kind: function definitions, symbols, macros, plot frames, plot styles, forms, title blocks, reports, templates, properties, arrangements, tables, schemes, rule sets, dictionaries, layers, parts | – | M | |
| <a id="3-5"></a>3.5 | Engine watches the project's library folder and applies changed item files as operations; company libraries offer updates with a diff | – | M | |
| <a id="3-6"></a>3.6 | Standards: an ordered list per project, first match wins down to General, for every kind; macros found by name; pinning; a check that lists items from a standard further down the list | – | M | |
| <a id="3-7"></a>3.7 | Structured item numbers: numbering schemes per kind as library items; default symbol scheme by trade, area, category, group, definition, symbol and variant; default schemes for macros, parts, plot frames and forms; the Insert center tree by segments | – | M | |
| <a id="3-8"></a>3.8 | Master data synchronisation between libraries and projects | – | M | |
| <a id="3-9"></a>3.9 | Macro update in every project that uses the macro | – | S | |
| <a id="3-10"></a>3.10 | Parts database as one JSON file per part, with a rebuildable SQLite search index | – | M | |
| <a id="3-11"></a>3.11 | System dictionary shared by all projects, missing-word list, import of EPLAN dictionaries | – | M | |
| <a id="3-12"></a>3.12 | Branches with review and merge; agents work on branches | – | M | |
| <a id="3-13"></a>3.13 | Content hashes (BLAKE3) with revision history and changed date per library item, so an older copy never replaces a newer one | – | M | |
| <a id="3-14"></a>3.14 | Storage speed: integer row IDs, WAL, one writer thread, in-memory navigation indexes, SQLite on OPFS in the browser | – | M | |
| <a id="3-15"></a>3.15 | Full history: every operation kept with author, time and front end; every operation appended to the open segment, closed segments compressed and hash-chained in `history/`; history queries on the command line and MCP; clean-up command; exports without history | – | M | |
| <a id="3-16"></a>3.16 | Drag and drop of pages and objects between windows of two projects: copied with new IDs, drawn in the target's standard | – | M | |
| <a id="3-17"></a>3.17 | Backups and integrity: check on open, one daily backup in the project folder, kept for seven days after an upgrade, repair from the backup and the history | – | S | |
| <a id="3-18"></a>3.18 | Project IDs: save as new project, and recognition of a project folder copied by hand | – | S | |
| <a id="3-19"></a>3.19 | Revision marking: changes since a revision found against its snapshot; revision styles with rules per kind of change and kind of object (colour, line type, cloud, revision marker, deleted outlines, page markers); snapshots that store only changed rows | – | M | |
| <a id="3-20"></a>3.20 | Report definitions: data, filter, grouping, sums and columns as formats; a report designer; the built-in reports shipped as definitions | – | L | |
| <a id="3-21"></a>3.21 | Agent skill set: context files per kind of file, validation scripts that run the engine, the steps to follow; tested in CI | – | M | |
| <a id="3-22"></a>3.22 | Interchange: foreign IDs, import mapping with dry-run diff, export profiles. Architecture: [AG-22](../architecture/storage.md) | 2.3 | M | |
| <a id="3-23"></a>3.23 | Settings levels as properties of the project row; project maintenance commands. Architecture: [AG-24](../architecture/storage.md) | 2.6 | S | |

**Done when** saves are crash-safe and a 5,000-page project opens in under 1 s.
