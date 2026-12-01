# Phase 1: Local speed and quick parity

Speed work on the current model and small parity items that do not depend on the new object model.

Back to the [roadmap](README.md). Item numbers are stable: rows of the reference link to them.

| # | Item | Needs | Size | Done when |
| --- | --- | --- | --- | --- |
| <a id="1-1"></a>1.1 | Benchmarks in CI with enforced speed budgets | 0.12 | M | CI runs the benchmarks on the 1,000 and 5,000 page projects and fails a pull request that exceeds a budget of speed.md. |
| <a id="1-2"></a>1.2 | Tracked changes instead of comparing the whole project every frame | – | M | An idle frame does no project comparison and a benchmark shows an own edit costing time in proportion to the change only. |
| <a id="1-3"></a>1.3 | Analysis and checks on worker threads | 1.2 | L | A benchmark shows the UI thread never blocked by a check or report run, and an edit during a run cancels it. |
| <a id="1-4"></a>1.4 | Retained GPU scene with instanced symbols and a glyph atlas | – | L | A 5,000-page project pans and drags at 60 fps in the frame benchmark, with the same pictures as before in the render tests. |
| <a id="1-5"></a>1.5 | R-tree per page for selection and object snaps (endpoint, midpoint, intersection, perpendicular, tangent, centre) | – | M | Hit tests and snaps on a page of 50,000 objects stay under 1 ms in a benchmark, and a test covers each snap kind. |
| <a id="1-6"></a>1.6 | WASM threads and cancellable jobs in the browser | 1.3 | M | The web editor runs a check in a worker without blocking input, and cancelling it stops it within 100 ms. |
| <a id="1-7"></a>1.7 | Split the project-wide lock of the project server | – | M | A test with two users editing different pages shows neither waiting for the other. |
| <a id="1-8"></a>1.8 | Cross-probing between schematic, 3D, bill of materials and PLC (#266) | – | M | Selecting a device in one view selects it in the others, covered by a test per pair of views. |
| <a id="1-9"></a>1.9 | Native print dialog on the desktop | – | S | File › Print opens the system print dialog on Windows, Linux and macOS and prints the chosen pages. |
| <a id="1-10"></a>1.10 | PLCnext export | – | S | The export is registered as an exporter and its output opens in PLCnext Engineer in a test with a sample project. |
| <a id="1-11"></a>1.11 | Wire processing machine formats: Komax, Schleuniger, Rittal Wire Terminal | – | M | Each format is an exporter whose output matches a reference file in a test. |
| <a id="1-12"></a>1.12 | PDF/A and PDF layers | – | M | An exported PDF passes a PDF/A validator and shows layers a viewer can switch. |
| <a id="1-13"></a>1.13 | DXF / DWG import that turns blocks into symbols and attributes into tags | – | M | A sample DXF with blocks and attributes imports as symbols with tags, covered by a test. |
| <a id="1-14"></a>1.14 | Section views, exploded views and hand dimensions on 3D model views | – | M | A model view shows a section, an exploded view and hand dimensions, and the render tests pass. |
| <a id="1-15"></a>1.15 | Start page in File › Start with recent and demo projects (#260) | – | S | A new start shows recent and demo projects and opens one with a click. |
| <a id="1-16"></a>1.16 | UX improvements (#221) and arrow keys inside the ribbon | – | M | The listed points of #221 are closed and the arrow keys move through every ribbon tab, covered by a test. |
| <a id="1-17"></a>1.17 | Keyboard command line with aliases beside the ribbon; window and crossing selection; dynamic input | – | M | Any command runs from the command line by name or alias, and window and crossing selection are covered by tests. |
| <a id="1-18"></a>1.18 | 3D view speed: bounding volume tree for picking, culling, level of detail, instancing | – | M | A benchmark of a large panel layout keeps 60 fps and picking stays under 1 ms. |
| <a id="1-19"></a>1.19 | Pages in windows of their own: drag a page tab out or onto another window; several pages and views side by side; ribbon, panes and every command in every window | – | L | A page tab dragged out opens in its own window with the full ribbon and edits stay in sync, tested on desktop. |
| <a id="1-20"></a>1.20 | Several projects open at once, each window marked with its project, panes following the window in front | 1.19 | M | Two projects open side by side, each window names its project and the panes follow the front window. |
| <a id="1-21"></a>1.21 | Workspaces per monitor setup: places of windows, panes and dialogs kept per monitor as they are moved, automatic switch when the monitors change, one JSON file per workspace | 1.19, 1.20 | M | Unplugging and replugging a monitor restores the saved workspace file for that setup, covered by a test. |
| <a id="1-22"></a>1.22 | Width factor for every text, drawn through the `Draw` trait on screen and in SVG, PDF and DXF | – | S | A text with a width factor looks the same on screen and in SVG, PDF and DXF in the render tests. |
| <a id="1-23"></a>1.23 | Layer manager: colour, line type, line weight, text style, transparency and plot style per layer; a default layer per kind of object | – | M | Each layer setting changes the drawing and the exports, and new objects land on their default layer, covered by tests. |
| <a id="1-24"></a>1.24 | Plot style tables, colour-dependent and named, with import of AutoCAD `.ctb` and `.stb`; colour, grey or black and white per output | 1.23 | M | A sample `.ctb` and `.stb` import and change the plotted colours and line weights as in the reference output. |
| <a id="1-25"></a>1.25 | Reconnecting moved connection points with corners, or a list of warnings to review, as a project setting | – | M | Moving a device reconnects its lines with corners or lists a warning per line, by the project setting, covered by tests. |

**Done when** pages pan and drag at 60 fps at 5,000 pages, an own edit shows in under 16 ms, and CI enforces the budgets.
