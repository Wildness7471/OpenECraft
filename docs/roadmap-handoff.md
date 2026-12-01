# Handoff: target architecture, standards and the full roadmap

Brief for the next session. Read it fully before starting. Written 2026-12-01.

## Where things stand

| What | State |
| --- | --- |
| EPLAN reference | Done. `docs/eplan-reference/` on branch `docs/eplan-reference`, pull request [Wildness7471/OpenECraft#1](https://github.com/Wildness7471/OpenECraft/pull/1) into `docs/roadmap`. 4,147 rows in 28 areas, every public 2027 help page read and checked; property catalog (`properties/`, 3,523 properties), API reference (`api/`), enumerations, inventory with coverage maps, tools. Start at its `README.md` |
| Roadmap and target architecture | Committed on branch `docs/roadmap`: `docs/roadmap.md`, `docs/target-architecture.md`, this handoff and the `README.md` links. They link to `docs/eplan-reference/`, which arrives when PR #1 is merged into `docs/roadmap` |
| Page cache | `C:\Users\jm2-jarrett\eplan-help-cache` (EPLAN's text, never commit it): `index.tsv` maps URL to file, `text/` holds the plain text of 62,214 pages. Scripts in `C:\Users\jm2-jarrett\eplan-help-tools` (copies in `docs/eplan-reference/tools/`) |
| Known blockers | Commits are signed through 1Password: when a commit fails with "failed to write commit object", ask the user to unlock it, never bypass signing. `graphify.exe` is blocked by Windows Application Control; use grep and reading the code. Git Bash heredocs eat backslashes: write files with the Write or Edit tool |

## The goal

One coherent plan for building OpenECraft without building anything twice:

1. **The EPLAN reference** says what EPLAN does, page by page, with links. It is the single place for EPLAN
   behaviour.
2. **The target architecture** says how OpenECraft works and where it differs: the object model, operations,
   storage, computation, co-authoring, speed. It does not describe EPLAN; where it needs EPLAN behaviour it links to
   the reference rows.
3. **Standards**: OpenECraft follows IEC and the other standards of its trades. The plan says which standards apply
   where, and the architecture supports them.
4. **The roadmap** is short and simple: phases, items, what done means. Foundations first, so that every feature
   is built once on the final model. Every gap of the reference is either a roadmap item or deliberately left out.

## What to do, in order

### 1. Land the documents

- With the user's OK, merge PR #1 into `docs/roadmap` and pull. The links to `eplan-reference/` then resolve.
- Roadmap C.9 ("complete structure.md from the sources its section 12 names") is mostly done by the reference; what
  is left is the reference-project pass (roadmap 0.11). Reword it when the roadmap is rewritten.

### 2. Split and trim the target architecture to what makes OpenECraft different

`docs/target-architecture.md` is about 1,230 lines and still explains EPLAN in places. First propose the folder
layout of "Document layout" to the user and split the file into `docs/architecture/`; then trim each file.

- Go section by section. For each paragraph decide: **OpenECraft design** (keep), **EPLAN behaviour** (replace with a
  link to the reference rows, `[E-08-031](eplan-reference/08-terminals-plugs.md)` or `structure.md`), or **both**
  (keep the design sentence, link the EPLAN part).
- Keep what an implementer needs that the reference does not hold: data structures, rules of IDs and names, storage
  layout, operations, queries, speed budgets, collaboration, schema evolution.
- Each `≠` and `✗` row of the reference cites a principle of the target architecture by its anchor. Keep those
  anchors (or update the rows when an anchor moves; `tools/check.js` and a link check find broken ones).
- Done when no paragraph describes EPLAN without a link, and the file is shorter.

### 3. Check that the architecture carries every feature (architecture first)

The point is to avoid a rebuild later. For each area of the reference (01 to 28), list what the architecture must
support so that the area's features can be built on it later without changing the model or the storage, for example:

- representation types and several placements of one function (04, 05, 07)
- multi-level, distributed and accessory terminals (08)
- options and variants, macros with value sets and placeholders (12)
- revisions, comparison and change tracking (19)
- layout space in 3D, mates and routing (16)
- pre-planning segments and PCT loops (18)
- parts with accessories and function templates (13)
- formats of block properties and calculations (11, and the formula language of 28 as a comparison)
- reports and forms as queries (14), checks as incremental queries (15), numbering (25), translation (22)
- the API and automation (24): what OpenECraft's operations and plugin API must expose

Write the result as a table in the target architecture (area, needs, architecture section that covers it, gap). Every
gap becomes an architecture change or an ADR before features are planned on top of it.

### 4. Standards

- List the standards OpenECraft follows and what each governs: IEC 81346 (structure, reference designations),
  IEC 61355 (document kinds), IEC 60617 (symbols), IEC 61082 (documents), IEC 60204-1 (machine equipment),
  IEC 60445 / 60446 (conductor identification and colours), IEC 62491 (cables and conductors labels), ISO 1219
  (fluid), ISO 10628 and ISA 5.1 / IEC 62424 (P&ID). IEC is the default; NFPA (NFPA 79, ANSI/IEEE 315), GB
  (Chinese), GOST (Russian, ESKD) and JIS (Japanese) must be selectable per project.
- For each: where the architecture supports it, which reference areas it touches, and what the default
  configuration uses. EPLAN's own handling of standards is in the reference (for example change of standard in 05,
  structure identifiers in 03).
- Clean room: standards are paid documents. Use only public descriptions, the user's own copies, and what the user
  confirms. Never reproduce a standard's text or drawings. Ask the user which sources they hold.

### 5. Triage the gaps and write the full roadmap

- 1,683 reference rows are ☐ (not built); 1,131 of them say "no roadmap item". Also review the ◐ rows (1,639) for
  what is missing.
- Assign every such row to a roadmap item (new or existing), group related rows under one item, or mark the row ✗
  with a reason. Update the row's **Where** column with the item number, so the reference and the roadmap stay
  linked both ways.
- Write the roadmap as the `docs/roadmap/` folder of "Document layout" (a short README with the phases at a glance,
  one file per phase), the simple, complete plan:
  - phases in build order: decisions, then foundations (object model, operations, storage, queries, speed), then
    features grouped by area, then beyond EPLAN, with the content track in parallel
  - per item: number, one line, size, the reference row ranges it covers, what done means
  - no feature item before the foundation item it depends on
- Done when no ☐ row says "no roadmap item", and the roadmap reads in one sitting.

### 6. Decisions to walk through with the user

Collect every open decision in one list and walk the user through them, one at a time, with options and a
recommendation:

- Phase 0 of the roadmap: ADRs 0.1 to 0.5 and 0.13 to 0.15; decisions 0.6 to 0.10; 0.11 (EPLAN sample exports);
  0.16 (publish the target architecture).
- The open questions at the end of the target architecture (numbering tree, format-language syntax, shipped
  standards, page sort keys, support window, full history by default, hidden IDs in exports).
- New decisions from steps 3 to 5 (architecture gaps, ✗ rows that need the user's agreement, standards defaults).

## How to work

- Rules of the repository: `AGENTS.md` (commit only when asked, imperative summary plus a short body, the
  Co-Authored-By line; no code changes in this work). The clean-room pledge in `CONTRIBUTING.md`.
- Never write a fact about EPLAN from memory: cite a reference row or a cached page. Never set an OpenECraft status
  from memory: grep the code or write `?`.
- Subagents: run as many Sonnet subagents in parallel as the work splits into, through workflows where it fits; tell
  each to save as it goes, resume stopped agents with SendMessage instead of starting new ones. Use the advisor before committing to an approach and before declaring
  done.
- Useful commands:
  - `node C:\Users\jm2-jarrett\eplan-help-tools\check.js <reference-dir> C:\Users\jm2-jarrett\eplan-help-cache [area]`
    checks rows, coverage, copied wording and facts; report in `eplan-help-cache\check-report.md`.
  - Count status marks per file: the summary table in `docs/eplan-reference/README.md` and the `table.js` logic in
    `tools/` (rebuild the table after changing rows).
- Commit per step on its own branch from `docs/roadmap` (for example `docs/architecture-trim`, `docs/roadmap-full`),
  and open pull requests on the fork: `gh pr create --repo Wildness7471/OpenECraft ...` (without `--repo`, `gh`
  targets the upstream repository and fails).

## The user's answers (2026-12-01)

1. **Standards:** IEC is the default. NFPA, GB, GOST and JIS must be supported as alternatives (standards selectable
   per project, as the target architecture's ordered list of standards allows). The user holds no copies of any
   standard: work from public descriptions only, and mark what cannot be confirmed.
2. **Document structure:** split the roadmap, and the target architecture too, into a folder structure in the way a
   professional project would, so that an AI reads only what a task needs instead of whole documents. See
   "Document layout" below.
3. **Features to leave out:** none decided up front. The differences the user wants are already in the target
   architecture; use them as the reasons for ≠ and ✗.

## Document layout

AI sessions have limited context, so every document must be findable and readable on its own:

- One folder per document set, each with a `README.md` index: what the set is for, one line per file, and where to
  start. Proposed:

  ```text
  docs/roadmap/            README.md (phases at a glance, how items are numbered, status), one file per phase
                           (phase-0-decisions.md, phase-1-foundations.md, ...), decisions.md (every open decision)
  docs/architecture/       README.md (principles, map of the files), one file per topic of the target
                           architecture (object-model.md, ids-and-names.md, operations.md, storage.md,
                           queries.md, properties.md, standards.md, collaboration.md, speed.md, versions.md,
                           coverage.md for the area-by-area check of step 3)
  docs/eplan-reference/    as it is (README index, area files, properties/, api/, inventory/)
  ```

- Files stay small (aim for under about 500 lines; the reference's limit of about 1,500 is the upper bound), start
  with two or three sentences saying what the file holds, and link to related files instead of repeating them.
- Stable IDs everywhere (roadmap items, ADRs, decisions, reference rows) so links survive moves and an AI can grep
  for an ID.
- Keep the old paths working: `docs/roadmap.md` and `docs/target-architecture.md` become short pointers to the new
  folders, as `docs/eplan-structure.md` did. Check the links of `README.md` and `docs/architecture.md` (the existing
  crate architecture document, which stays) and of the reference rows that cite target-architecture anchors; update
  those anchors to the new files.
- Agree the layout with the user before moving files (step 2 of "What to do" starts with this).
