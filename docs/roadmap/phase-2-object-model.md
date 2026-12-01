# Phase 2: Object model

Foundations: hidden IDs, operations, incremental queries, the property schema and the format language. The design is in [../architecture/](../architecture/README.md).

Back to the [roadmap](README.md). Item numbers are stable: rows of the reference link to them.

| # | Item | Needs | Size | Done when |
| --- | --- | --- | --- | --- |
| <a id="2-1"></a>2.1 | ObjectIds beneath the device tags and names (counter and client number), client table, file format 3 with conversion | – | L | |
| <a id="2-2"></a>2.2 | Structure identifiers stored as aspects and segments, not as text | – | M | |
| <a id="2-3"></a>2.3 | Typed operations as the only write path; undo and history from the operation log | – | L | |
| <a id="2-4"></a>2.4 | Incremental queries for nets, cross references, checks, reports, routing and computed properties | – | XL | |
| <a id="2-5"></a>2.5 | Jobs API: cancellable, with progress and partial results, local or on a server | – | M | |
| <a id="2-6"></a>2.6 | Schema registry with custom properties, property paths and units; shipped properties as typed columns, custom ones in JSONB | – | L | |
| <a id="2-7"></a>2.7 | Format language for block properties: variables, nesting, `match`, set functions, separators with more control, full regular expressions, the extended functions, replacement tables at three levels, a portable math library, cost estimate and step budget; the format dialog as its visual editor; compiled once per format, recomputed through a reverse index of what each result read; names in formats bound to property IDs, so renames never break them | – | L | |
| <a id="2-8"></a>2.8 | Property arrangements with every placement setting | – | M | |
| <a id="2-9"></a>2.9 | Property catalog published as reference pages | – | S | |
| <a id="2-10"></a>2.10 | Forward-only versions: keep unknown fields, upgrade on open, standalone converter for old formats | – | M | |
| <a id="2-11"></a>2.11 | Results cache in the project folder | – | M | |
| <a id="2-12"></a>2.12 | Plugin extension points: project events, symbols, plugin panes and ribbon buttons | – | M | |
| <a id="2-13"></a>2.13 | Analyses and plugins as incremental queries in sandboxed WASM | – | M | |
| <a id="2-14"></a>2.14 | Overrides per property: the levels at which a value or format may be changed, down to a single object | – | S | |
| <a id="2-15"></a>2.15 | Manual order: sort keys for library trees, terminals, pins, cores, channels, structure identifiers, layers, columns and favourites | – | M | |
| <a id="2-16"></a>2.16 | Main functions in every representation that places a function, with 3D placements as functions; check for devices whose main function is not placed | – | M | |
| <a id="2-17"></a>2.17 | Devices with the same tag merged as one operation; a function definition per placed function, within the category and connection points of its symbol | – | M | |
| <a id="2-18"></a>2.18 | Batches for scripts and agents: recomputing and redrawing once at the end | – | S | |
| <a id="2-19"></a>2.19 | Functions, placements and representation types: one function placed in several representations. Architecture: [AG-01](../architecture/domain-model.md) | 2.1, 2.3 | L | |
| <a id="2-20"></a>2.20 | Connections generated from the drawing, user data on connection definition points (as decided in D-AG02). Architecture: [AG-02](../architecture/domain-model.md) | 2.4 | L | |
| <a id="2-21"></a>2.21 | Compound devices: terminal strips, multi-level, distributed and accessory terminals, jumpers, plugs. Architecture: [AG-03](../architecture/domain-model.md) | 2.19 | M | |
| <a id="2-22"></a>2.22 | Part references, function templates, accessories, assemblies and part variants. Architecture: [AG-04](../architecture/domain-model.md) | 2.19 | M | |
| <a id="2-23"></a>2.23 | Project options and variants, macro value sets and placeholders (storage of switched-off content: D-AG05, open). Architecture: [AG-05](../architecture/coverage.md#ag-05-options-variants-macros-with-value-sets-and-placeholders-adr) | 2.3, D-AG05 | M | |
| <a id="2-24"></a>2.24 | Configuration model: component classes, parameters, rules and generation, with provenance of generated objects (full, D-AG06). Architecture: [AG-06](../architecture/coverage.md#ag-06-rule-based-configuration-component-classes-instances-generation-adr) | 2.3, 2.7, 2.23 | XL | |
| <a id="2-25"></a>2.25 | Comparison of two states or projects, and verification of an incoming project. Architecture: [AG-07](../architecture/queries.md) | 2.4 | M | |
| <a id="2-26"></a>2.26 | 3D layout space: placements, mounting features, handle and mounting-point pairs; parametric constraints stored in the same model (D-AG08). Architecture: [AG-08](../architecture/coverage.md#ag-08-3d-layout-space-assemblies-mates-mounting-logic-drilling-and-nc-data-adr) | 2.19, 2.22 | L | |
| <a id="2-27"></a>2.27 | Routing networks stored, routes and fill derived. Architecture: [AG-09](../architecture/queries.md) | 2.20, 2.26 | M | |
| <a id="2-28"></a>2.28 | Pre-planning objects, segment definitions and refinement to detail. Architecture: [AG-10](../architecture/domain-model.md) | 2.19 | M | |
| <a id="2-29"></a>2.29 | Lines: cables, cores, shields, conduits, pipes, hoses, harness units. Architecture: [AG-11](../architecture/domain-model.md) | 2.20 | M | |
| <a id="2-30"></a>2.30 | PLC and bus structure: racks, cards, channels, points, ports, networks, addresses. Architecture: [AG-12](../architecture/domain-model.md) | 2.19 | M | |
| <a id="2-31"></a>2.31 | Numbering and allocation: counters, preview, reuse of free values. Architecture: [AG-13](../architecture/operations.md) | 2.3 | M | |
| <a id="2-32"></a>2.32 | Format language additions: address functions, error(), freeze to literal. Architecture: [AG-14](../architecture/properties.md) | 2.7 | S | |
| <a id="2-33"></a>2.33 | Report blocks that own their generated pages; regeneration as operations. Architecture: [AG-15](../architecture/queries.md) | 2.4, 2.41 | M | |
| <a id="2-34"></a>2.34 | Check findings with stable keys, acceptance state, check schemes, scoped runs. Architecture: [AG-16](../architecture/queries.md) | 2.4 | M | |
| <a id="2-35"></a>2.35 | Translation data: project language set, dictionary, missing-word query. Architecture: [AG-17](../architecture/properties.md) | 2.6 | M | |
| <a id="2-36"></a>2.36 | Property validation: bounds, pattern, protection of objects and devices. Architecture: [AG-18](../architecture/properties.md) | 2.6 | S | |
| <a id="2-37"></a>2.37 | Regions: objects with a polygon that assign structure and names by containment. Architecture: [AG-19](../architecture/queries.md#regions) | 1.5, 2.6 | M | |
| <a id="2-38"></a>2.38 | Page kinds as a library kind with flags. Architecture: [AG-20](../architecture/domain-model.md) | 2.6 | S | |
| <a id="2-39"></a>2.39 | Working sections as saved filters for rights and exports; subprojects as branches limited to a section (D-AG21). Architecture: [AG-21](../architecture/coverage.md#ag-21-working-sections-subprojects-and-scoped-rights-adr) | 2.41, 3.12 | M | |
| <a id="2-40"></a>2.40 | Undo in shared sessions: inverse operations, refused on later writes by others. Architecture: [AG-23](../architecture/operations.md) | 2.3 | S | |
| <a id="2-41"></a>2.41 | Views: navigators, filters and trees as stored query definitions. Architecture: [AG-25](../architecture/queries.md) | 2.4 | M | |
| <a id="2-42"></a>2.42 | Harness and cable design model inside the editor, on the 3D, routing and line kinds (D-AG26). Architecture: [AG-26](../architecture/coverage.md#ag-26-scope-of-harness-and-cable-design-adr) | 2.26, 2.27, 2.29 | XL | |
| <a id="2-43"></a>2.43 | Connection points with stable IDs and logic attributes. Architecture: [AG-27](../architecture/domain-model.md) | 2.19 | S | |
| <a id="2-44"></a>2.44 | API surface: operation events, extension points, stored scripts. Architecture: [AG-28](../architecture/automation.md) | 2.3, 2.12 | M | |

**Done when** the visible page and open reports are up to date within 100 ms of an edit and a project reopens in under 1 s.
