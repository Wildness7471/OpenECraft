# Phase 1: Local speed and quick parity

Speed work on the current model and small parity items that do not depend on the new object model.

Back to the [roadmap](README.md). Item numbers are stable: rows of the reference link to them.

| # | Item | Needs | Size | Done when |
| --- | --- | --- | --- | --- |
| <a id="1-1"></a>1.1 | Benchmarks in CI with enforced speed budgets | – | M | |
| <a id="1-2"></a>1.2 | Tracked changes instead of comparing the whole project every frame | – | M | |
| <a id="1-3"></a>1.3 | Analysis and checks on worker threads | – | L | |
| <a id="1-4"></a>1.4 | Retained GPU scene with instanced symbols and a glyph atlas | – | L | |
| <a id="1-5"></a>1.5 | R-tree per page for selection and object snaps (endpoint, midpoint, intersection, perpendicular, tangent, centre) | – | M | |
| <a id="1-6"></a>1.6 | WASM threads and cancellable jobs in the browser | – | M | |
| <a id="1-7"></a>1.7 | Split the project-wide lock of the project server | – | M | |
| <a id="1-8"></a>1.8 | Cross-probing between schematic, 3D, bill of materials and PLC (#266) | – | M | |
| <a id="1-9"></a>1.9 | Native print dialog on the desktop | – | S | |
| <a id="1-10"></a>1.10 | PLCnext export | – | S | |
| <a id="1-11"></a>1.11 | Wire processing machine formats: Komax, Schleuniger, Rittal Wire Terminal | – | M | |
| <a id="1-12"></a>1.12 | PDF/A and PDF layers | – | M | |
| <a id="1-13"></a>1.13 | DXF / DWG import that turns blocks into symbols and attributes into tags | – | M | |
| <a id="1-14"></a>1.14 | Section views, exploded views and hand dimensions on 3D model views | – | M | |
| <a id="1-15"></a>1.15 | Start page in File › Start with recent and demo projects (#260) | – | S | |
| <a id="1-16"></a>1.16 | UX improvements (#221) and arrow keys inside the ribbon | – | M | |
| <a id="1-17"></a>1.17 | Keyboard command line with aliases beside the ribbon; window and crossing selection; dynamic input | – | M | |
| <a id="1-18"></a>1.18 | 3D view speed: bounding volume tree for picking, culling, level of detail, instancing | – | M | |
| <a id="1-19"></a>1.19 | Pages in windows of their own: drag a page tab out or onto another window; several pages and views side by side; ribbon, panes and every command in every window | – | L | |
| <a id="1-20"></a>1.20 | Several projects open at once, each window marked with its project, panes following the window in front | – | M | |
| <a id="1-21"></a>1.21 | Workspaces per monitor setup: places of windows, panes and dialogs kept per monitor as they are moved, automatic switch when the monitors change, one JSON file per workspace | – | M | |
| <a id="1-22"></a>1.22 | Width factor for every text, drawn through the `Draw` trait on screen and in SVG, PDF and DXF | – | S | |
| <a id="1-23"></a>1.23 | Layer manager: colour, line type, line weight, text style, transparency and plot style per layer; a default layer per kind of object | – | M | |
| <a id="1-24"></a>1.24 | Plot style tables, colour-dependent and named, with import of AutoCAD `.ctb` and `.stb`; colour, grey or black and white per output | – | M | |
| <a id="1-25"></a>1.25 | Reconnecting moved connection points with corners, or a list of warnings to review, as a project setting | – | M | |

**Done when** pages pan and drag at 60 fps at 5,000 pages, an own edit shows in under 16 ms, and CI enforces the budgets.
