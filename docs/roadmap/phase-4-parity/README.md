# Phase 4: EPLAN parity on the new model

Features grouped by area of the [EPLAN reference](../../eplan-reference/README.md), built on the foundations of phases 2 and 3. Cross-area items are listed here; each area has a file of its own.

## Areas

One file per area of the reference; the files are listed in the table below once written.

Back to the [roadmap](../README.md). Item numbers are stable: rows of the reference link to them.

| # | Item | Needs | Size | Done when |
| --- | --- | --- | --- | --- |
| <a id="4-1"></a>4.1 | EPLAN project import from EPLAN's XML exports, with a mapping of EPLAN symbols (needs 0.11) | 0.11, 2.19, 2.20, 3.4 | L | The EPLAN sample projects of 0.11 import with their symbols mapped and pass the checks without errors. |
| <a id="4-2"></a>4.2 | Macros with several representation types in one macro: multi-line, single-line, panel layout, pre-planning | 2.19, 3.4 | M | One macro holds all four representation types and placing it on each kind of page draws the matching one. |
| <a id="4-3"></a>4.3 | Macro projects and automatic macro generation | 4.2 | M | A macro project generates its macros automatically and the generated files equal a reference set in a test. |
| <a id="4-4"></a>4.4 | Part variants, part data per language, price lists in several currencies | 2.22 | M | A part shows its text in the project language and its price in a chosen currency, and variants select by rule. |
| <a id="4-5"></a>4.5 | Manufacturer schematic macros and 3D macros with mounting points and placement areas on parts | 2.22, 2.26 | M | A part brings its schematic and 3D macros and snaps by its mounting points in a test. |
| <a id="4-6"></a>4.6 | Document type aspect (IEC 61355) and user-defined structure aspects; customisable prefixes and sub-identifier separators checked against the parsing rules; reserved characters only in tags; white space rules and visible marks for line breaks and tabs | 2.2 | M | A custom prefix or separator that breaks the parsing rules is refused, and reserved characters occur only in tags, tested. |
| <a id="4-7"></a>4.7 | Plot frames as free drawings with path areas | 3.4 | M | A plot frame drawn freely with a path area fills from the page properties on screen and in exports. |
| <a id="4-8"></a>4.8 | Editable 2D panel layout pages drawn from parts | 2.22, 2.26 | M | A panel layout page draws parts to scale and an edit moves the 3D placement as well, covered by a test. |
| <a id="4-9"></a>4.9 | Several mounting planes in one enclosure, with routing between them (#297) | 2.26, 2.27 | L | An enclosure with two mounting planes routes a cable between them and the fill is derived, covered by a test. |
| <a id="4-10"></a>4.10 | Drawn forms with several row kinds (group headers, sub-rows) and symbols | 3.20 | M | A drawn form with group headers, sub-rows and symbols renders a report equal to a reference output. |
| <a id="4-11"></a>4.11 | Rights per function and per project, checked per operation | 2.3 | M | An operation without the right is refused in editor, CLI and MCP alike, covered by a test per right. |
| <a id="4-12"></a>4.12 | Audit views of the history: who changed what, per object, page and revision (needs 3.15) | 3.15 | S | The audit view lists author, time and change per object, page and revision, and matches the history in a test. |
| <a id="4-13"></a>4.13 | Translation while typing and machine translation of project texts | 2.35 | M | Typing a text offers dictionary translations, and machine translation fills the missing words as one undoable operation. |
| <a id="4-14"></a>4.14 | Scripting for end users inside the editor | 2.44 | M | A user script runs from a pane in the editor, uses the same commands as the CLI and can be undone as one step. |
| <a id="4-15"></a>4.15 | 3D harness routing on the machine's MCAD geometry | 2.42 | L | A harness routes through imported machine geometry and its lengths match a reference model within tolerance. |
| <a id="4-16"></a>4.16 | Exporters declare the characters their targets accept, map the rest and list every changed tag | 2.2 | S | An export to a target with a limited character set maps the rest and lists every changed tag, covered by a test. |

**Done when** the EPLAN sample projects of 0.11 import and pass the checks, and no row of the [EPLAN reference](../../eplan-reference/README.md) is ☐ without a built item or a ✗ with a reason.
