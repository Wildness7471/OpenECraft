# Lane B progress

Lane B owns roadmap [2.6](../plans/2-6-schema-registry.md) PR 5 to 9 (schema registry: property rows, resolution
chain, property paths, editor and reports on the registry, library files). When blocked it takes phase-2 items on
properties and units that no open pull request claims. Pull requests go into `arch/next` on the fork, titled
`[B] <item>: <title>`.

State on 2026-12-01.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 2.6 PR 9 | #32 | `feat/prop-library-macros` | Claimed, building |
| 2.6 PR 5 | | | Blocked: needs 2.6 PR 4 (typed values), not on `arch/next` and not claimed |
| 2.6 PR 6 | | | Blocked: needs PR 5 |
| 2.6 PR 7 | | | Blocked: needs PR 4 |
| 2.6 PR 8 | | | Blocked: needs PR 5 and 7 |
| 2.9 | #33 | `feat/property-catalog-pages` | Claimed while blocked, building |

## Notes

- `docs/roadmap/progress/README.md` and `docs/roadmap/tools/phase-items.js` were not on the fork when lane B
  started; lane B runs an equivalent inline workflow (Sonnet builder in its own worktree, independent review, Sonnet
  fix).
- 2.6 PR 9 is smaller than planned: export / import of the property library (`export_property_library`,
  `import_property_library`) and `Library::merge` by ID landed with #26 and #31.

## Questions for the maintainer

1. `docs/roadmap/progress/README.md`, `lane-b.md` and `docs/roadmap/tools/phase-items.js` were missing on
   `origin/docs/architecture-first`. Is another lane meant to push them, or should lane B's inline workflow be
   committed as `phase-items.js`?
