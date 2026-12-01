# Computation and extensibility

How derived results are cached and recomputed incrementally, how block properties are evaluated, how reports are defined and which later features the foundations carry.

**In short:** derived results such as nets, checks and reports are cached, recomputed only when their inputs change,
and computed off the UI thread.

| Piece | What it does |
| --- | --- |
| Incremental queries | Compute nets, cross references, checks, reports, routing and computed properties, in the style of `salsa`. Each query depends on individual properties. Libraries are marked durable, so page edits skip them |
| Immutable snapshots | Let workers, plugins and servers read the project without copying or locking it |
| Jobs | Run heavy work locally or on a server through one API. They can be cancelled and report progress and partial results |
| Results cache | `.cache/` in the project folder, keyed by the hashes of its inputs and the engine version. Filled in the background; can always be rebuilt. The visible page is always computed locally first |
| Determinism | Shared results are identical on native, WASM and server |
| Analyses and plugins | Incremental queries in Rust or sandboxed WASM. Units are part of the schema. New properties appear in tables, reports, filters and MCP without code |

## Evaluating block properties

Block properties are the largest computed workload: thousands of formats, each reading several objects. They are
evaluated like this:

1. **Compile once per format.** A format is parsed and type-checked into a small evaluation tree once. All objects
   that use the same format share it, found by the hash of its text.
2. **Record what was read.** Evaluating a format for an object records every property and every set (such as "all
   functions of this device") it read.
3. **Reverse index.** From each property and set to the block properties that read it. An operation marks exactly
   those as out of date, nothing else.
4. **Visible first.** Out-of-date block properties on the visible page are recomputed at once; the rest follow in the
   background, on several threads.
5. **Large changes as a job.** When one change makes more than a few thousand results out of date, for example a
   changed project property, they are recomputed as a background job with progress. The visible page still comes
   first.
6. **Kept across sessions.** Results are stored in the results cache with the hash of their inputs, so opening a
   project does not compute them again.
7. **Superseded work is dropped.** Being out of date is a mark, not a queue: changing a property ten times marks its
   dependents once. Every computation records the revision it started from; when a newer edit changes one of its
   inputs, it is cancelled and its result discarded, and only the latest state is computed.
8. **Early cut-off.** When a recomputed value equals the old one, the values that depend on it are not recomputed.

Budgets enforced by the benchmarks: an edit that affects 10,000 block properties brings the visible page up to date
in under 100 ms; opening a project with cached results computes no block property.

## Reports

Reports are not fixed in the software. Every report, built-in or custom, is a report definition: a library item that
says what is reported and how it is grouped, summed and laid out.

- **Data:** the kind of object (devices, functions, terminals, cables, connections, parts, pages …), a filter written
  in the format language, and the sort order.
- **Grouping and summing:** group by any property or format, such as part number for a parts list; sum, count or
  combine the rows of a group with the aggregates of the format language.
- **Columns:** each column is a format, so a column can compute, look up, replace and combine anything a block
  property can.
- **Layout:** a form (a table or a drawn form) and the pages it fills ([E-14-013](../eplan-reference/14-reports-forms.md)).
- **Code where it is needed:** a definition can call a plugin in Rust or sandboxed WASM for summaries the format
  language cannot express, and plugins can add report definitions of their own.
- **For every user:** a report designer in the editor shows the definition as a table of columns, groups and
  filters with a live preview, and writes the same file. The built-in reports are shipped as definitions, so any of
  them can be copied and changed.
- Reports are incremental queries like any other result, so open reports stay up to date as the project changes.

## Future capabilities

These foundations carry later features:

| Future capability | Relies on |
| --- | --- |
| Circuit and control-logic simulation (#263) | Queries, jobs, branches |
| Short-circuit and arc-flash studies across variants | Units, determinism, branches |
| Thermal and lighting calculation (#278) | Jobs, GPU compute, results cache |
| Layout and routing optimisation | Cancellable jobs with partial results |
| Cross-project analytics | Columnar export, Postgres |
