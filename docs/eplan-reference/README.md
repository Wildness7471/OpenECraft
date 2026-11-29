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
by running the editor. Treat `◐` and `☑` as a first assessment.

## Files

| File | Holds |
| --- | --- |
| [structure.md](structure.md) | EPLAN's structure: function definition levels, trades, function categories, representation types, symbol types, connection points, page types, objects, master data, mounting planes, structure identifiers (formerly `docs/eplan-structure.md`) |
| `01` to `28` | The checklist, one file per area (table below) |
| [enumerations.md](enumerations.md) | The enumerations of the 2027 API with their values, by namespace |
| [sources.md](sources.md) | The sources, their versions and dates, and how far each was read |
| [inventory/](inventory/README.md) | Every help topic, API item and action found, by area, and per area a coverage map from topic to row |

## Summary

Rows per area by status, and how many inventory items each area covers and left `skipped` (not read; listed under
"not confirmed" in the area file). `24b-actions.md` shares the inventory and coverage map of area 24.

| File | Area | Rows | ☐ | ◐ | ☑ | ≠ | ✗ | ? | Inventory items | Skipped |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [01-project.md](01-project.md) | Projects | 113 | 24 | 36 | 8 | 21 | 9 | 15 | 193 | 20 |
| [02-pages.md](02-pages.md) | Pages and graphics | 118 | 38 | 55 | 7 | 7 | 1 | 10 | 238 | 10 |
| [03-structure.md](03-structure.md) | Structure identifiers | 56 | 8 | 34 | 9 | 3 | 0 | 2 | 32 | 0 |
| [04-devices.md](04-devices.md) | Functions and devices | 152 | 54 | 81 | 7 | 7 | 0 | 3 | 176 | 6 |
| [05-symbols.md](05-symbols.md) | Symbols | 118 | 53 | 37 | 1 | 14 | 4 | 9 | 113 | 20 |
| [06-connections.md](06-connections.md) | Connections | 83 | 32 | 35 | 7 | 5 | 0 | 4 | 124 | 34 |
| [07-cross-references.md](07-cross-references.md) | Cross-references | 44 | 18 | 20 | 3 | 2 | 0 | 1 | 29 | 0 |
| [08-terminals-plugs.md](08-terminals-plugs.md) | Terminals and plugs | 123 | 55 | 53 | 3 | 5 | 1 | 6 | 63 | 0 |
| [09-cables.md](09-cables.md) | Cables, shields, harnesses and topology | 101 | 37 | 46 | 3 | 13 | 0 | 2 | 100 | 0 |
| [10-plc-bus.md](10-plc-bus.md) | PLC and bus systems | 148 | 64 | 65 | 3 | 11 | 0 | 5 | 98 | 5 |
| [11-properties.md](11-properties.md) | Properties | 91 | 29 | 34 | 2 | 22 | 0 | 4 | 108 | 3 |
| [12-macros.md](12-macros.md) | Macros and project options | 91 | 43 | 30 | 4 | 7 | 2 | 5 | 91 | 6 |
| [13-parts.md](13-parts.md) | Parts and master data | 125 | 37 | 61 | 8 | 10 | 3 | 6 | 246 | 128 |
| [14-reports-forms.md](14-reports-forms.md) | Reports, forms and labeling | 78 | 23 | 38 | 3 | 12 | 0 | 2 | 127 | 35 |
| [15-checks.md](15-checks.md) | Checks and messages | 35 | 13 | 14 | 2 | 5 | 1 | 0 | 54 | 11 |
| [16-panel-layout.md](16-panel-layout.md) | Panel layout | 201 | 80 | 91 | 13 | 11 | 6 | 0 | 360 | 49 |
| [17-fluid-process.md](17-fluid-process.md) | Fluid power and process engineering | 77 | 38 | 31 | 2 | 5 | 1 | 0 | 60 | 0 |
| [18-preplanning.md](18-preplanning.md) | Pre-planning | 164 | 103 | 60 | 0 | 0 | 0 | 1 | 125 | 11 |
| [19-revisions.md](19-revisions.md) | Revisions and comments | 64 | 7 | 29 | 4 | 16 | 7 | 1 | 65 | 0 |
| [20-collaboration.md](20-collaboration.md) | Collaboration and cloud services | 92 | 33 | 27 | 0 | 16 | 11 | 5 | 320 | 221 |
| [21-import-export.md](21-import-export.md) | Import, export and printing | 105 | 38 | 49 | 2 | 3 | 5 | 8 | 75 | 0 |
| [22-translation.md](22-translation.md) | Translation | 38 | 15 | 15 | 0 | 7 | 1 | 0 | 45 | 0 |
| [23-ui.md](23-ui.md) | User interface | 132 | 18 | 68 | 14 | 6 | 3 | 23 | 166 | 16 |
| [24-automation.md](24-automation.md) | Automation, scripting and the API | 53 | 17 | 14 | 1 | 14 | 5 | 2 | 375 | 0 |
| [24b-actions.md](24b-actions.md) | Eplan Actions, one row each | 101 | 18 | 54 | 0 | 8 | 3 | 18 | (in 24) | (in 24) |
| [25-numbering.md](25-numbering.md) | Numbering | 72 | 18 | 41 | 1 | 3 | 7 | 2 | 80 | 0 |
| [26-manufacturing.md](26-manufacturing.md) | Manufacturing data | 96 | 49 | 35 | 0 | 9 | 0 | 3 | 113 | 0 |
| [27-harness-cable-prod.md](27-harness-cable-prod.md) | Harness proD and Cable proD | 49 | 12 | 19 | 1 | 7 | 8 | 2 | 1029 | 979 |
| [28-engineering-configuration.md](28-engineering-configuration.md) | Engineering Configuration (EEC) | 50 | 21 | 13 | 0 | 4 | 3 | 9 | 1382 | 1221 |
| **Total** | | **2770** | **995** | **1185** | **108** | **253** | **81** | **148** | **5987** | **2775** |

## What is still open

- **`?` rows** (148): not yet checked against the code. Each file names them in its rows; a pass over the code turns
  them into one of the other marks.
- **Skipped inventory items** (2,775 of 5,987): mostly leaf pages of the separate products (Harness proD, Cable proD,
  Engineering Configuration, the cloud services), API helper classes and exceptions, and dialog pages whose topic was
  covered from its parent page. Each area file lists them under "not confirmed".
- **Thin areas**: the graphical editor pages of area 02 (about 40 how-to and reference pages not read), the action
  parameters of [24b-actions.md](24b-actions.md) (about 90 action pages not read), the second half of the property
  overview (11) and of the placeholder overview (14).
- **Conflicting pages**: where two EPLAN pages disagree, the row records both sides and says so; none is resolved.
- **Reference project**: an EPLAN reference project will be checked against the rows in a follow-up. It fills what the
  help does not show (the function definition tree, the project XML, real property values) and marks the rows it
  confirms.

## Updating

- Change a row only from a source you have read; cite it.
- Keep IDs: a new capability gets the next number of its file; a wrong row is corrected, not renumbered.
- When OpenECraft builds a capability, update its mark and **Where** column in the same pull request.
- After changing rows, rebuild the summary table above from the files (count the status column of every `| E-` row) and
  check that the links of the folder resolve.
