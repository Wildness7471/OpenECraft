# Decisions

Every decision the roadmap needs, decided or open, in one list. Decided ones record the choice and the date; open ones
state the question, the options and the recommendation. IDs are stable: `D-AGnn` for the architecture gaps of
[coverage.md](../architecture/coverage.md), `0.n` for the items of [phase 0](phase-0-decisions.md), `D-OQn` for the
[open questions](../architecture/open-questions.md) of the architecture.

## Architecture gaps

| ID | Question | Decision | Date |
| --- | --- | --- | --- |
| <a id="d-ag02"></a>D-AG02 | What is a connection? ([AG-02](../architecture/coverage.md#ag-02-stable-identity-and-stored-data-of-derived-connections-nets-and-potentials-adr)) | As in EPLAN: connections are generated from the drawing; user data (number, colour, cross-section) is stored on connection definition points placed on the line ([E-06-021](../eplan-reference/06-connections.md)). | 2026-11-30 |
| <a id="d-ag05"></a>D-AG05 | How is the content of a switched-off project option kept? ([AG-05](../architecture/coverage.md#ag-05-options-variants-macros-with-value-sets-and-placeholders-adr)) | **Open.** Options: A, objects stay in place with their option, shown faint or hidden and skipped by reports (EPLAN, [E-12-073](../eplan-reference/12-macros.md)); B, moved to a side store until switched on (current code). Recommendation: A. The user wants to learn how options are used first. | – |
| <a id="d-ag06"></a>D-AG06 | Is a rule-based configuration layer (EPLAN Engineering Configuration) in scope? ([AG-06](../architecture/coverage.md#ag-06-rule-based-configuration-component-classes-instances-generation-adr)) | Yes, fully integrated in OpenECraft, in Rust on the same engine: component classes, parameters, rules and generation, with provenance of generated objects. | 2026-11-30 |
| <a id="d-ag08"></a>D-AG08 | How are parts positioned in the 3D layout? ([AG-08](../architecture/coverage.md#ag-08-3d-layout-space-assemblies-mates-mounting-logic-drilling-and-nc-data-adr)) | Both, staged: handle and mounting-point pairs with snapping first ([E-16-084](../eplan-reference/16-panel-layout.md)); parametric constraints stored in the same model from the start and kept by a constraint solver later (item 6.17), with no storage change. | 2026-11-30 |
| <a id="d-ag21"></a>D-AG21 | How is a working section defined? ([AG-21](../architecture/coverage.md#ag-21-working-sections-subprojects-and-scoped-rights-adr)) | As in EPLAN: a saved filter ([E-01-140](../eplan-reference/01-project.md)), used for edit rights and exports; a subproject is a branch limited to the section that merges back. | 2026-11-30 |
| <a id="d-ag26"></a>D-AG26 | Is harness and cable design (EPLAN Harness proD, Cable proD) part of the model? ([AG-26](../architecture/coverage.md#ag-26-scope-of-harness-and-cable-design-adr)) | Yes, fully integrated in the editor, in Rust, on the 3D layout, routing and line kinds. | 2026-11-30 |

## Phase 0

The ADRs and decisions 0.1 to 0.16 of [phase-0-decisions.md](phase-0-decisions.md) are open; they are walked through
with the maintainer one at a time.

## Open questions of the architecture

See [open-questions.md](../architecture/open-questions.md). Question 7 (hidden IDs in exports) is answered in
[storage.md](../architecture/storage.md): IDs are exported as name-based UUIDs derived from the project ID and the
object ID.
