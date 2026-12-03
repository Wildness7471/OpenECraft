# Plan 3.25: Readable split files

Roadmap item [3.25](../phase-3-project-file.md#3-25) (readable split files). Design:
[ADR 0015](../../adr/0015-json-project-store.md) (accepted 2026-12-03), [storage.md](../../architecture/storage.md#storage),
[ADR 0001](../../adr/0001-object-ids.md). Lane C. Cited code is `arch/next` at `997fba16`, read and not run.
**Assumption** marks what was not verified in code.

**Decided:** the JSON files are the one store (decision [0.18](../decisions.md#d-0-18), accepted 2026-12-03;
[JSON store only](../progress/README.md#json-store-only-decision-018)). 3.25 comes after 3.24 (the folder back on its
files) and before 3.26 (operation journal).

## Goal and done-when

The project's files are readable in a text editor and by AI agents, a change is made in one place, and the layout
stays fast at any project size.

1. **One change, one place.** Renaming a device changes one line of one file; moving a symbol changes one line of its
   page; changing a free text or a drawn line changes only the page's graphics file.
2. **Merges.** Two branches that move different symbols of a page, or change different devices of one group file,
   merge without conflict through the merge driver, and as plain text where the records are apart.
3. **File count.** A project of 2,000 pages and 80,000 devices has at most about 2,500 files besides its
   graphics files, documents and models (today 84,065).
4. **Speed.** The benchmark of [storage.md](../../architecture/storage.md#speed-of-the-storage-layer) is not slower than
   its baseline for any step, and saving one changed device does not grow with the project.

## Current state (`arch/next`)

- **Split format** `crates/openecraft-core/src/storage.rs` (`LAYOUT = 1`, `RULES`, `split`, `split_since`, `join`):
  an index (`project.json` in the folder, `*.oecp` alone), `pages/<id>.json`, `data/<field>/<x>/<stem>.json` in 16
  folders, `data/<field>/order.json`, `data/<field>.json`. Every file is one line (`line`).
- **Rules:** `devices`, `strips`, `plugs`, `plc_cards`, `import_sources` are `Rule::Map` (one file per entry, named by
  tag plus 8 hex digits of its hash); `cables`, `harnesses` `Rule::List("id")`; `parts` `Rule::List("number")`;
  `symbols` `Rule::List("key")`; the rest `Rule::Whole`.
- **Keys:** the four device maps are keyed by tag (`Project::devices: BTreeMap<String, DeviceData>`), with ObjectIds in
  `device_ids`. Plan [2.2](2-2-structure-identifiers.md) PR 5 switches the store form to IDs (the "store form" of its
  point 7); the readable layout of devices builds on it.
- **Pages:** `Page` (`model.rs`) holds the engineering content (`symbols`, `wires`, `conn_defs`, `cable_defs`,
  `junctions`, `structure_boxes`, `macro_boxes`, `values`, `report`) and drawn content (`texts`, `shapes`,
  `dimensions`, `images`, `document`) in one struct and one file.
- **Folder:** `store/layout.rs` (`ProjectFolder`, `FOLDER_LAYOUT`) writes the split files beside `library/`,
  `documents/`, `models/`; the merge driver is `merge_project_file` (record by record over the split files).
- **Measured** (synthetic project of `storage/folder/tests.rs`, 2,000 pages, 80,000 devices): 84,065 files, 7 to 28 s for
  the first save, 871 to 1,113 ms to save one changed device, 415 to 538 ms for a save with nothing changed, 2.3 to
  6.5 s to open (ranges of 3 runs, [storage.md](../../architecture/storage.md#speed-of-the-storage-layer)).

## Target

```text
Plant A/
  Plant A.oecproj
  project.json                 index: layout version, page order, small project-wide fields
  pages/0.17.json              the engineering content of page 0.17 (always)
  pages/0.17.graphics.json     its drawn content (only when the page has any)
  data/devices/0.0-1023.json   devices 0.0 to 0.1023 (client 0)
  data/devices/0.1024-2047.json
  data/devices/3.0-1023.json   devices 3.0 to 3.1023 (client 3)
  data/devices/0.52.json       device 0.52 alone: a record above the size limit
  data/cables/0.0-1023.json  data/strips/…  data/plugs/…  data/plc_cards/…  data/harnesses/…
  data/parts/SIE.json          the parts of one manufacturer prefix (part numbers are keys)
  data/structure.json  data/layout.json  …   one file per project-wide area, as today
  library/  documents/  models/  journal/  history/  .cache/
```

### 1. Grouped records

| Records | Group by | File | Why |
| --- | --- | --- | --- |
| Keyed by ObjectId (devices, strips, plugs, PLC cards, cables, harnesses) | ID range: counter / 1,024, per client | `data/<kind>/<client>.<first>-<last>.json` | The ID never changes, so a record never changes file; the path follows from the ID; new records of a client append to its newest file |
| Keyed by part number | Manufacturer prefix (the text before the first `.`; `_` without one) | `data/parts/<prefix>.json` | Part numbers never change; readable; matches the manufacturer folders of the library |
| Project-wide areas | – | `data/<area>.json` | Unchanged |

- A group file is a JSON object keyed by ID (or part number), sorted, one record after the other.
- **File names tell what a file holds:** a range (`0.0-1023`) is a group, an ID (`0.52`) is one record; an ID never
  contains `-`, so the two never clash, and the range also shows the group size.
- **Large records** above 64 KB in the canonical form get a file of their own, `data/<kind>/<id>.json`, and leave
  their group; one that shrinks below 48 KB goes back (no flapping at the limit).
- **Order** of a list whose order means something (cables in the cable list) stays in `data/<kind>/order.json`;
  maps sorted by key need none.
- **Group size 1,024** for every kind. A device record is about 80 bytes on one line today (`{"parts":[…],
  "description":""}`), about 200 to 300 bytes in the canonical form and up to 1 to 2 KB once it carries properties,
  so a group file is roughly 0.2 to 2 MB. A fold rewrites the whole group, so the write cost grows with the group
  size (a few ms at 1,024, an estimate PR 6 measures); the file count barely matters for records (80,000 devices are 79 files at 1,024 against
  2,000 to 4,000 page files) and the open cache hides it. 4,096 would save about 60 files but make every fold write
  up to 8 MB and the files slow to read in an editor; 256 would add files and gain nothing. PR 6 measures 256, 1,024
  and 4,096 and confirms the default; a kind whose records grow large (cables with many cores) may get a smaller
  size in `project.json`.
- **Fixed ranges, not dynamic groups.** Groups that split or merge by size (as a B-tree does) would move records
  between files when a neighbour grows, and two branches could split the same group differently, so git would show
  moves and conflicts that are not edits. Fixed ranges keep a record's path a function of its ID alone. What may
  adapt: the group size per kind is stored in `project.json` (a kind with few, large records can use 256, one with
  many small ones 4,096), and changing it is one explicit relayout command, committed on its own; the 64 KB rule
  takes single records out of a group.

### 2. Engineering and graphics apart

The rule: **what any check, report, connection or cross-reference reads is engineering; what is only drawn is
graphics.**

| Engineering (`pages/<id>.json`) | Graphics (`pages/<id>.graphics.json`) |
| --- | --- |
| Page properties, structure, designation, frame, title block, scale, condition, report part, `values` | `shapes`: lines, rectangles, circles, arcs, hatches |
| `symbols` with their own texts (tag, function text), `wires`, `junctions` | `texts` that are free texts |
| `conn_defs`, `cable_defs`, `structure_boxes`, `macro_boxes` | `dimensions`, `images` |
| Path function texts and device boxes (read by analysis) | `document` (the reference of an embedded page) |

- **Assumption:** the split of `texts` and `shapes` above. PR 2 starts by listing every reader of each `Page` field in
  `netlist`, `analysis`, `checks`, `reports`, `references`, `functions` and `device_boxes`; a field any of them reads is
  engineering, also when the table above says otherwise.
- The graphics file exists only when the page has drawn content; removing the last drawn object removes it.
- Opening reads the engineering file of every page (analysis needs them all) and the graphics file only for a page
  that is drawn ([3.3](../phase-3-project-file.md#3-3), [3.27](../phase-3-project-file.md#3-27)). An edit of
  graphics only invalidates no analysis query ([2.4](../phase-2-object-model.md#2-4)).

### 3. Canonical writing

One writer (`storage::canonical`) for every split file, so the same project always gives the same bytes:

- A record or a page: **one property per line**, indented by two spaces.
- A list of placed objects (symbols, wires, shapes, …) and the entries of a group file: **one object per line** when
  it fits in 120 characters, else one property per line.
- **Small values stay inline:** points as `[x, y]`, scalar lists, and objects of scalars that fit on one line.
- **Key order:** `id` first, then `name` or `tag`, then the struct's field order.
- **Defaults are left out:** every field with a default gets `skip_serializing_if` (an audit in PR 1, with a test that
  a default page and record write nothing but their keys).
- **Numbers:** a whole number without `.0` (`60`, not `60.0`); readers accept both.
- Keys of maps sorted; line ends `\n`; a final newline.

### 4. References and names

**Finding a device.** Records are grouped by ID, not by place, so the file does not tell where a device sits.
Grouping by structure (`data/devices/=PLANT+CAB1.json`) would read better but break "one change, one place":
moving a device to another cabinet would move its record to another file, and two branches that move different
devices would conflict. Placing a record by its structure at creation and never moving it (speed-neutral, since all
groups are read on open anyway) was also weighed: it reads well at first and then drifts, so a file named `+CAB1`
would hold devices of `+CAB2`. Finding stays easy without either:

- The tag is the second line of each record, after its ID: `grep -rn '"tag": "-K1"' data/devices` finds every
  `-K1` with its file and line, and the lines around it show its structure IDs and part.
- `find_device` (command line and MCP, PR 7) takes a full tag such as `=PLANT+CAB1-K1` and prints the file, the line
  and the record with every ID resolved; `show_file` prints a whole group file resolved the same way.
- Records of one macro or one import were created together, so they sit next to each other in a group file.
- No index of tags is written to the project: it would be derived data (rule 4 of the store) and a merge hot spot.

- **Written form of IDs (decided 2026-12-03):** `"client.counter"`, a JSON string, always with both parts:
  `"0.17"` is object 17 of client 0, `"3.17"` object 17 of client 3. In memory the ID stays the 64-bit number of
  [ADR 0001](../../adr/0001-object-ids.md) (`client × 2⁴⁷ + counter`); the strings exist only in the files and are
  read once on open (not at all from the open cache). Reasons: readable (whose object it is), safe in JavaScript,
  which loses precision above 2⁵³, easy to search (`grep '"3.17"'`). Measured: reading a million records with two IDs
  each took the same time within the noise, a median of 120 to 124 ms over 15 runs with numbers and 124 ms with
  strings (serde_json, release build), and the files were 10 % smaller with strings. Readers of layout 1 numbers keep working through the conversion.
- Objects that people rename (devices, functions, pages, cables, structure identifiers) are referenced by ObjectId
  (plan 2.2's store form). Parts by part number and library items by key, both stable by design; properties by name.
- A record's name or tag is its second line, so `grep '"tag": "-K1"' data/devices` finds it.
- **Resolved view:** a command `show_file` (command line and MCP) prints a project file with every ID followed by the
  name it refers to, for people and agents reading the files.

## Steps (each a pull request: buildable, tested, editor, CLI/MCP and website work as before)

**PR 1 (M). Canonical writer.** `storage::canonical` replaces `line` for every split file; the `skip_serializing_if`
audit of `Page`, `SymbolInst`, `Wire`, `DeviceData`, `Cable` and the rest; whole numbers without `.0`; IDs written as `"client.counter"` strings. `LAYOUT` 2;
layout 1 still reads. Tests: same bytes after a second save, a default object writes only its keys, every example
project round-trips, a one-symbol move is a one-line diff.

**PR 2 (M). Engineering and graphics apart.** The reader list of every `Page` field (above), the split in `split` and
`join`, the graphics file only when needed. No change to `Page` in memory. Tests: an edit of a free text changes only
the graphics file, a page without drawn content has no graphics file, analysis of a project equals the analysis with
the graphics files removed.

**PR 3 (M). Grouped records by ID.** `Rule::Group` for `cables` and `harnesses` (already keyed by ID) and the
size limit; the merge driver merges a group file record by record. Tests: path from the ID, a record never changes
file, a large record moves out and back with hysteresis, merges of two branches that change different records of one
group file.

**PR 4 (S). Parts by manufacturer prefix.** `parts` into `data/parts/<prefix>.json`. Tests as PR 3.

**PR 5 (M). Device maps grouped** (after plan 2.2 PR 5, which keys them by ID). `devices`, `strips`, `plugs`,
`plc_cards` as `Rule::Group`. Done-when 1 and 3 are met here.

**PR 6 (S). Benchmarks and baseline.** The test of `storage/folder/tests.rs` takes its size from the environment
(`OEC_PAGES`, `OEC_DEVICES`) and runs at 500, 2,000 and 5,000 pages with group sizes 256, 1,024 and 4,096; results into
[storage.md](../../architecture/storage.md#speed-of-the-storage-layer). Done-when 4.

**PR 7 (S). `show_file` and `find_device`.** The resolved view of a file and the lookup of a full tag to its file
and line, on the command line and MCP (tools of `cli/src/tools/`, they read files), with help texts in the catalog.

**Conversion.** Every PR that raises `LAYOUT` reads the layout before it and writes the new one with the next save;
the folder raises `FOLDER_LAYOUT` with it so an older build refuses the folder instead of reading it half. `.oec` and
`.oecz` are unaffected (they hold the project, not the split files) except that `.oecz` packs the new split files.

## Order and parallelism

- After 3.24 (3.1 PR 11). PR 1 first (every later PR writes through it). PR 2, 3 and 4 in parallel. PR 5 after
  plan 2.2 PR 5. PR 6 after PR 3 (again after PR 5). PR 7 any time after PR 1.
- **With other items:** 3.26 (operation journal) and 3.27 (open cache) build on the file layout of PR 2 and PR 3; 3.3
  (pages on demand) on PR 2. 3.24 (the folder back on JSON files) comes before PR 1: `arch/next` stores the folder
  in `project.oecdb` since 3.1 PR 10.

## Risks

- **Group files as merge hot spots:** two people adding devices on one branch base append to the same group file.
  New IDs of different clients go to different files (ADR 0001); within one client they merge by record through the
  driver. Without the driver, git may conflict where two records were appended at the same place: the driver is
  set up once per clone, as today.
- **Save cost of a group:** rewriting a file of 1,024 records (about 0.2 to 2 MB) per change. With the operation
  journal (3.26) a file is written once per fold, not per edit. PR 6 measures it.
- **The engineering and graphics rule drifts:** a check added later reads a graphics field and misses edits. A test
  lists the `Page` fields of each side and fails for a new field that is in neither list.
- **Layout churn:** three layout raises in a row. Land PR 1 to 4 in one train if possible.

## Tests per step

PR 1: byte-stable second save, default objects, examples round trip, one-line diffs. PR 2: graphics-only edits,
no empty graphics file, equal analysis without graphics, the field list test. PR 3 and 4: path from key, stable file,
large records, merges by record. PR 5: done-when 1 and 3 on the examples and the benchmark project. PR 6: the
benchmark at three sizes. PR 7: `show_file` names every ID of a page and a group file, `find_device` finds a full tag. Every PR: `cargo test
--workspace`, both clippy lines, glyph and catalog tests, layout upgrade from the version before.

## Open questions for the maintainer

1. ~~Written form of IDs~~: decided 2026-12-03, `"client.counter"` strings ([section 4](#4-references-and-names)).
2. **Group size:** 1,024 recommended ([section 1](#1-grouped-records)); PR 6 confirms it against 256 and 4,096.
3. ~~Folder names~~: decided 2026-12-03, records stay in `data/<kind>/`, so the top of the folder shows the project
   file, pages, data, library, documents and models.
