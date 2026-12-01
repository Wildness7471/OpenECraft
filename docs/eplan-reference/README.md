# EPLAN reference and checklist

What EPLAN does, area by area, with a source for every statement, and for each capability whether OpenECraft has it,
where, and why it differs where it does. It answers three questions over the life of the project:

1. What does EPLAN do here, exactly? (with a link to the help page)
2. Does OpenECraft do it yet, and where?
3. Where OpenECraft differs, what is the reason?

## OpenECraft first

OpenECraft is designed from its own principles ([target-architecture.md](../target-architecture.md#principles)): hidden
IDs beneath the names users see, every change an operation, a project folder with readable files, a format language for
block properties, co-authoring. EPLAN's behaviour is the reference for what users expect to be able to do, not for how
to store or compute it. A row where EPLAN works differently is not a gap to copy: it records how OpenECraft does the
same job and why (`≠`), or why it is left out on purpose (`✗`).

## Rules

- **Correct above complete.** Every statement about EPLAN cites the page it comes from. Nothing is filled in from
  memory. What the sources do not confirm is marked `not confirmed`; each file ends with that list.
- **Clean room** ([CONTRIBUTING.md](../../CONTRIBUTING.md)). Concepts and behaviour in our own words. No copied
  sentences, dialog layouts, symbol drawings, form layouts or message texts. Interface names are listed in full:
  API classes, members and signatures, enumeration values, and the property catalog (numbers, identifiers, display
  names and the classes that carry each property). Their meanings are written in our own words.
- **Sources.** The public 2027 user help and API reference on eplan.help, read in November 2026; the EPLAN RAG index of
  the 2026 API reference where noted. No EPLAN installation, no API access, no decompiling. See [sources.md](sources.md).

## How to read a row

```markdown
| ID | EPLAN capability | How EPLAN does it | Source | OpenECraft | Where | Difference and reason |
```

- **ID**: `E-<file>-<number>`, stable once given. New rows take the next free number; a number is never reused. Gaps in
  the numbering are allowed.
- **How EPLAN does it**: inputs, options, rules, limits and defaults, as far as the cited pages state them. Long
  material sits in a sub-section below the table.
- **Source**: `help 2027`, `API 2027` or `API 2026` links. "inventory title only" means the row only records that the
  topic exists; its page was not read.
- **Where**: the module, command or document of this repository; for `☐` the roadmap item that builds it, or "no
  roadmap item".

| Mark | Meaning |
| --- | --- |
| ☐ | Not built |
| ◐ | Partly built; the difference column says what is missing |
| ☑ | Built, same behaviour or better |
| ≠ | Done differently by design; the reason is required |
| ✗ | Deliberately not built; the reason is required |
| ? | Not yet checked against the code |

The OpenECraft columns were filled by searching the code and `docs/features/`, mostly by module and function names, not
by running the editor.

## Files

| File | Holds |
| --- | --- |
| [structure.md](structure.md) | EPLAN's structure: function definition levels, trades, function categories, representation types, symbol types, connection points, page types, objects, master data, mounting planes, structure identifiers (formerly `docs/eplan-structure.md`) |
| `01` to `28` | The checklist, one file per area (table below); long areas continue in `24b`, `24c`, `27b` and `28b` |
| [properties/](properties/README.md) | The property catalog: all 3,523 properties with identifier, display name, category, type, index and object classes, each linked to its official page |
| [api/](api/README.md) | Every namespace, type and member of the 2027 APIs (Platform, Harness proD, Cable proD) with C# signatures, each linked to its official page |
| [tools/](tools/README.md) | The scripts that fetch, convert, generate and check the reference from a local cache of the help pages |
| [enumerations.md](enumerations.md) | The enumerations of the 2027 API with their values, by namespace |
| [sources.md](sources.md) | The sources, their versions and dates, and how far each was read |
| [inventory/](inventory/README.md) | Every help topic, API item and action found, by area, and per area a coverage map from topic to row |

## Summary

Rows per area file by status, and the entries of each area's coverage map (one per page, API item or action of the
area; a page can sit in two areas' maps). `24b` and `24c` share the inventory and coverage map of area 24, `27b` and
`28b` those of 27 and 28.

| File | Area | Rows | ☐ | ◐ | ☑ | ≠ | ✗ | ? | Coverage entries | Skipped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [01-project.md](01-project.md) | Projects | 203 | 82 | 61 | 9 | 33 | 18 | 0 | 194 | 0 |
| [02-pages.md](02-pages.md) | Pages and graphics | 154 | 48 | 88 | 7 | 10 | 1 | 0 | 244 | 0 |
| [03-structure.md](03-structure.md) | Structure identifiers | 58 | 10 | 36 | 9 | 3 | 0 | 0 | 32 | 0 |
| [04-devices.md](04-devices.md) | Functions and devices | 168 | 66 | 87 | 7 | 8 | 0 | 0 | 181 | 0 |
| [05-symbols.md](05-symbols.md) | Symbols | 123 | 62 | 40 | 1 | 16 | 4 | 0 | 113 | 0 |
| [06-connections.md](06-connections.md) | Connections | 103 | 45 | 45 | 7 | 6 | 0 | 0 | 124 | 0 |
| [07-cross-references.md](07-cross-references.md) | Cross-references | 51 | 21 | 22 | 4 | 4 | 0 | 0 | 30 | 0 |
| [08-terminals-plugs.md](08-terminals-plugs.md) | Terminals and plugs | 124 | 59 | 54 | 4 | 5 | 2 | 0 | 63 | 0 |
| [09-cables.md](09-cables.md) | Cables, shields, harnesses and topology | 113 | 40 | 50 | 3 | 19 | 0 | 1 | 178 | 0 |
| [10-plc-bus.md](10-plc-bus.md) | PLC and bus systems | 179 | 84 | 80 | 3 | 12 | 0 | 0 | 99 | 0 |
| [11-properties.md](11-properties.md) | Properties | 107 | 40 | 38 | 2 | 27 | 0 | 0 | 113 | 0 |
| [12-macros.md](12-macros.md) | Macros and project options | 94 | 47 | 33 | 5 | 7 | 2 | 0 | 91 | 0 |
| [13-parts.md](13-parts.md) | Parts and master data | 191 | 70 | 87 | 11 | 17 | 6 | 0 | 260 | 0 |
| [14-reports-forms.md](14-reports-forms.md) | Reports, forms and labeling | 103 | 37 | 48 | 3 | 15 | 0 | 0 | 127 | 0 |
| [15-checks.md](15-checks.md) | Checks and messages | 40 | 13 | 18 | 2 | 6 | 1 | 0 | 103 | 0 |
| [16-panel-layout.md](16-panel-layout.md) | Panel layout | 217 | 84 | 98 | 13 | 16 | 6 | 0 | 361 | 0 |
| [17-fluid-process.md](17-fluid-process.md) | Fluid power and process engineering | 78 | 39 | 31 | 2 | 5 | 1 | 0 | 60 | 0 |
| [18-preplanning.md](18-preplanning.md) | Pre-planning | 166 | 105 | 61 | 0 | 0 | 0 | 0 | 127 | 0 |
| [19-revisions.md](19-revisions.md) | Revisions and comments | 68 | 7 | 30 | 4 | 19 | 8 | 0 | 65 | 0 |
| [20-collaboration.md](20-collaboration.md) | Collaboration and cloud services | 182 | 77 | 51 | 1 | 34 | 19 | 0 | 322 | 0 |
| [21-import-export.md](21-import-export.md) | Import, export and printing | 112 | 45 | 54 | 2 | 6 | 5 | 0 | 75 | 0 |
| [22-translation.md](22-translation.md) | Translation | 44 | 19 | 17 | 0 | 7 | 1 | 0 | 45 | 0 |
| [23-ui.md](23-ui.md) | User interface | 138 | 28 | 80 | 16 | 11 | 3 | 0 | 172 | 0 |
| [24-automation.md](24-automation.md) | Automation, scripting and the API | 91 | 27 | 23 | 2 | 30 | 9 | 0 | 375 | 0 |
| [24b-actions.md](24b-actions.md) | Eplan Actions, one row each | 101 | 33 | 56 | 1 | 8 | 3 | 0 | (in 24) | (in 24) |
| [24c-action-parameters.md](24c-action-parameters.md) | Parameters of the Eplan Actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 | (in 24) | (in 24) |
| [25-numbering.md](25-numbering.md) | Numbering | 76 | 21 | 43 | 1 | 4 | 7 | 0 | 80 | 0 |
| [26-manufacturing.md](26-manufacturing.md) | Manufacturing data | 96 | 51 | 36 | 0 | 9 | 0 | 0 | 113 | 0 |
| [27-harness-cable-prod.md](27-harness-cable-prod.md) | Harness proD and Cable proD | 367 | 94 | 161 | 3 | 31 | 78 | 0 | 1062 | 0 |
| [27b-harness-cable-prod.md](27b-harness-cable-prod.md) | Harness proD and Cable proD (continued) | 65 | 33 | 24 | 0 | 5 | 3 | 0 | (in 24) | (in 24) |
| [28-engineering-configuration.md](28-engineering-configuration.md) | Engineering Configuration (EEC) | 361 | 203 | 72 | 0 | 50 | 25 | 11 | 1493 | 0 |
| [28b-engineering-configuration.md](28b-engineering-configuration.md) | Engineering Configuration (EEC), part 2: formula functions, regular expressions, Form-UI, scripting methods | 174 | 107 | 15 | 1 | 17 | 27 | 7 | (in 24) | (in 24) |
| **Total** | | **4147** | **1697** | **1639** | **123** | **440** | **229** | **19** | **6302** | **0** |

Every one of the 5,890 pages, API items and actions of the inventory is in a coverage map: cited by rows, `nav` (a
navigation page, or a page identical to another one), or `excluded` with the reason (a page that returns HTTP 404).
None is `skipped`.

## What is still open

- **The OpenECraft columns** were set by searching the code (grep and reading the modules a row names), not by running
  the editor. Treat `◐` and `☑` as a first assessment. The rows still marked `?` say why in their difference column.
- **Shared wording**: `tools/check.js` still finds about 300 rows that share eight or more words with a cited page.
  They are lists of option, command, property and file names, code and formulas, which are interface names; prose runs
  were rewritten.
- **Values the check cannot match** (about 30 rows): formulas, placeholders and key names the pages write in another
  form. They were read on the pages and kept.
- **Conflicting pages**: where two EPLAN pages disagree, the row records both sides and says so; none is resolved.
- **API meanings**: [api/](api/README.md) lists every class and member with its C# signature and a link to its page,
  but no meaning in our own words; meanings are written in the area files where a feature needs them.
- **Reference project**: an EPLAN reference project will be checked against the rows in a follow-up. It fills what the
  help does not show (the function definition tree, the project XML, real property values) and marks the rows it
  confirms.

## Updating

- Change a row only from a source you have read; cite it.
- Keep IDs: a new capability gets the next number of its file; a wrong row is corrected, not renumbered.
- When OpenECraft builds a capability, update its mark and **Where** column in the same pull request.
- After changing rows, rebuild the summary table above from the files (count the status column of every `| E-` row) and
  check that the links of the folder resolve.
