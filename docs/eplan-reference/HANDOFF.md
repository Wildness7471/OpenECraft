# Handoff: the EPLAN reference and checklist

Brief for the session that builds `docs/eplan-reference/`. Read it fully before starting.

## Goal

A complete, detailed and correct description of what EPLAN does and how it works, written so that OpenECraft can be
designed from it and checked off against it. Every EPLAN capability becomes one checklist row that records whether
OpenECraft has it, where, and, where OpenECraft does it differently, why.

It is the single place that answers three questions over the life of the project:

1. What does EPLAN do here, exactly? (with a link to the help page)
2. Does OpenECraft do it yet, and where?
3. Where OpenECraft differs, what is the reason?

## Rules

- **Correct above complete.** Every statement about EPLAN cites the page it comes from (URL and version). Nothing is
  filled in from memory or general knowledge. What a source does not confirm is marked `not confirmed`, never
  guessed.
- **Clean room** ([CONTRIBUTING.md](../../CONTRIBUTING.md)). Describe concepts and behaviour in our own words. No
  copied sentences, dialog layouts, symbol drawings, form layouts or property databases. API identifiers and
  numeric values of enumerations and properties are interface facts an importer needs and may be listed.
- **Our design first.** OpenECraft follows [target-architecture.md](../architecture/README.md) (hidden IDs,
  operations, readable files, format language, project folder, co-authoring). A row where EPLAN works differently is
  not a gap to copy: it records how OpenECraft does the same job and why, citing the principle.
- **Sources, in this order:**
  1. The EPLAN RAG index (`mcp__…__eplan_search`, about 55,000 chunks of the 2026 API reference and user guide;
     filter with `category` "Api" or "User Guide").
  2. The public 2027 help and API reference on eplan.help, read through the `web-fetch` agent, to confirm and
     to fill what the index lacks. Prefer 2027 over 2026 where both exist and note the version.
  3. A reference project the user will provide later (section "Later" below).
- **No API access, no decompiling, no EPLAN installation.** Public pages only.

## Where to look

The API reference shows the shape of the whole product best. Cover every namespace and assembly:

| Assembly / namespace | What it shows |
| --- | --- |
| `Eplan.EplApi.DataModel` and `.EObjects`, `.Graphics`, `.E3D`, `.MasterData`, `.Planning`, `.Topology`, `.Revisions`, `.Helpers` | Every object kind of a project and its properties (the `…PropertyList` classes and `Properties.*` enumerations) |
| `Eplan.EplApi.Base` and `.Base.Enums` | Function categories, bus systems, potential types, item types, settings, units |
| `Eplan.EplApi.HEServices` | Services: project management, export and import, print, reports, labeling, check, translation, macros, parts and device selection, revisions |
| `Eplan.EplApi.ApplicationFramework` | Actions, the commands of the product; include the hidden actions in the index |
| `Eplan.EplApi.EServices`, `.Gui`, `.System`, `.Scripting` | Events, dialogs, settings, scripting |
| `Eplan.EplApi.MasterData` | Parts management and master data |

The user guide shows behaviour: per module (Electric P8, Pro Panel, Fluid, Preplanning, Harness proD, the Smart and
cloud add-ons as far as documented), every dialog, setting, navigator, report and check.

Start from what exists, do not repeat it:
[eplan-structure.md](../eplan-structure.md) (already covers function definitions, categories, representation types,
symbol types, connection points, page types, objects, master data, mounting planes, structure identifiers and a list
of gaps), [roadmap/baseline.md](../roadmap/baseline.md) (what OpenECraft had before the roadmap; it replaces `eplan-gap-analysis.md`) and
[roadmap.md](../roadmap/README.md). Fold `eplan-structure.md` into the new folder, keep its content and links working.

## What to write

```text
docs/eplan-reference/
  README.md            how to read and update it, status legend, summary table of every area with counts
  01-project.md        projects, settings, schemes, templates, management, archives, rights
  02-pages.md          page types, plot frames, page navigation, page properties
  03-structure.md      structure identifiers, structure boxes, structure management
  04-devices.md        functions, devices, function definitions, main / auxiliary functions, device selection
  05-symbols.md        symbol libraries, symbols, variants, symbol editor, representation types
  06-connections.md    connections, connection points, potentials, nets, signals, definition points, numbering
  07-cross-references.md  cross references, contact images, interruption points
  08-terminals-plugs.md
  09-cables.md         cables, shields, harnesses, topology
  10-plc-bus.md
  11-properties.md     property system, user-defined properties, block properties, arrangements, property catalog
  12-macros.md         window, page, symbol and pre-planning macros, value sets, placeholders, macro boxes
  13-parts.md          parts management, data portal, accessories, assemblies, product groups
  14-reports-forms.md  report types, forms, report blocks, labeling
  15-checks.md         project check, message management, check schemes
  16-panel-layout.md   layout space, 3D, mounting, routing, copper, NC data (Pro Panel)
  17-fluid-process.md  fluid power, P&ID, process engineering
  18-preplanning.md
  19-revisions.md      revisions, comparison, change tracking, review and comments
  20-collaboration.md  multi-user, locking, cloud services
  21-import-export.md  every exchange format
  22-translation.md
  23-ui.md             workspaces, navigators, dialogs, ribbon, keyboard
  24-automation.md     API, scripting, actions, events
  25-numbering.md      device tags, pages, connections, terminals
  enumerations.md      every enumeration with its values, by namespace
  sources.md           every page read, with version and date
```

Split or merge files where the material needs it; keep each under about 1,500 lines.

### Row format

Each file is a set of tables, one per topic, with one row per capability:

```markdown
| ID | EPLAN capability | How EPLAN does it | Source | OpenECraft | Where | Difference and reason |
| --- | --- | --- | --- | --- | --- | --- |
| E-06-014 | Potential definition point | A point on a connection that sets potential name, type and colour for the whole net | [help 2027](https://www.eplan.help/…) | ◐ | `potentials.rs` | Stored as a definition object keyed by hidden ID; no change in behaviour |
```

- **ID:** `E-<file>-<number>`, stable once given; new rows take the next number, never reuse one.
- **How EPLAN does it:** enough detail to design from: inputs, options, rules, limits, defaults. Long material
  goes in a sub-section below the table, linked from the row.
- **OpenECraft status:**

| Mark | Meaning |
| --- | --- |
| ☐ | Not built |
| ◐ | Partly built; the difference column says what is missing |
| ☑ | Built, same behaviour or better |
| ≠ | Done differently by design; the reason is required |
| ✗ | Deliberately not built; the reason is required |
| ? | Not yet checked against the code |

- **Where:** the module, command or document in this repository; for ☐, the roadmap item that builds it.
- Fill the OpenECraft columns by checking the code (`grep`, `docs/features/`), not from memory. Where the check is
  too costly, set `?`.
- Each file ends with a short list of what in its area is still `not confirmed`.

## How to work

- Plan the areas first: run broad searches per namespace and per module, list every object, service, action and
  dialog found, and assign each to a file. Write that inventory to `sources.md` before writing rows, so nothing is
  missed.
- The work is large. Use subagents per area (the user allows it for this task); each returns rows with sources, the
  session merges and checks them. Verify a sample of each agent's rows against its cited pages.
- Do not finish an area until its inventory items all have a row.
- Commit per area on a branch of its own (`docs/eplan-reference`), with the repository's commit rules
  ([AGENTS.md](../../AGENTS.md)); open a pull request at the end. Do not change code.

## Done when

- Every namespace and assembly of the API and every module of the user guide is in the inventory, and every
  inventory item has a row.
- Every row cites a source; unconfirmed points are marked.
- Every row has an OpenECraft status other than `?`, or a list in `README.md` names the ones left.
- `README.md` has the summary table: per area, the number of rows by status.
- Links in the documents resolve.

## Later

The user will provide an EPLAN reference project. A follow-up session then checks the rows against it, fills what
the help does not show (the function definition tree, the project XML structure, real property values) and marks
which rows it confirmed.
