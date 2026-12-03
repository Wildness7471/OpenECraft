# Upstream issues and pull requests

The open issues and pull requests of `nilres/OpenECraft`, who works on each, and the roadmap items they touch, so
that no one builds the same thing twice. Checked point by point against the issue texts on 2026-12-03; shared with
the maintainer on [nilres/OpenECraft#362](https://github.com/nilres/OpenECraft/issues/362). Issues are disabled on
the fork, so every reference is written in full.

Back to the [roadmap](README.md). Update this file when an issue is opened, closed, assigned or offered.

## Rules for the lanes

- **Owner first.** An issue with an upstream owner (assigned, or offered on the issue and accepted by the maintainer)
  is built by that owner on master. The lanes do not build it; they only move the result to the new model once it is
  merged, in the roadmap item named.
- **Free** issues are open to anyone; a lane that takes one says so on the issue first.
- The roadmap items named below stay as they are: they describe the new-model work, not the fix on master.

## Owners

| Owner | Issues and pull requests |
| --- | --- |
| nilres (maintainer) | #263 circuit simulation, pull request #394 |
| elecktrikgenie (offered on #421 and #398, the maintainer asked to assign them) | #398, #399, #400, #401, #402, #404, #405, #417, #418, #419, #420, #421; also offered #409, #410, #413, #423; #403 and #416 later, after the maintainer decides how |
| Zantobix (assigned) | #277 residential installations: `.epr` import, symbol variants, reports, backups |
| ollieeeeeee (assigned) | #221 UX improvements, pull request #293 |
| RoelfA | #343 mounting page tags, pull request #344 |
| jessenic | pull requests #407, #412, #415, #396 |

## Issues, point by point

Numbers are `nilres/OpenECraft#…`. **Fork** says what `arch/next` already has.

| Issue | Point | Owner | Roadmap item | Fork |
| --- | --- | --- | --- | --- |
| #402 | Parts commands fall back to the public server and send the file (privacy) | elecktrikgenie | – (fix on master first) | – |
| #400 | Fuse disconnection times below the curve range | elecktrikgenie | – | – |
| #404 | Wire between two contacts of one device left out of the panel wiring | elecktrikgenie | – | – |
| #405 | Maker's 3D model of an enclosure dropped when larger than the part size | elecktrikgenie | – | – |
| #409 | Connection points field cuts off long designations | elecktrikgenie (offered) | – | – |
| #410 | Device tag repeated on every connector pin | elecktrikgenie (offered) | – (later [F08](phase-4-parity/08-terminals-plugs.md)) | – |
| #413 | Paste does not keep the coordinates of the copied objects | elecktrikgenie (offered) | – | – |
| #395 | Automatic connections (question) | free | – | Exists; needs an answer |
| #399 | DXF import: circles, arcs, ellipses, splines and bulged polylines become lines; layers dropped | elecktrikgenie | – (fix on master) | – |
| #399 | DXF import: blocks into symbols, attributes into tags | fork | [1.13](phase-1-speed.md#1-13) | Built (elecktrikgenie leaves it out) |
| #401 | DXF / DWG export: a sheet per page, symbols as blocks with attributes, AC1015 or later | elecktrikgenie | [F21.3](phase-4-parity/21-import-export.md#f21-3), [F21.4](phase-4-parity/21-import-export.md#f21-4) | – |
| #420 | 1. Width factor for texts of forms and title blocks | elecktrikgenie | [1.22](phase-1-speed.md#1-22) (reopened) | Page texts only |
| #420 | 2. `max_width` measured with the widths of the drawn font, not characters × 0.62 | elecktrikgenie | – | – |
| #420 | 3. `{project.description}` keeps its lines | elecktrikgenie | – | – |
| #420 | 4. Frame labels on both sides and at the bottom; separate horizontal and vertical margins | elecktrikgenie | [4.7](phase-4-parity/README.md#4-7), [F14.10](phase-4-parity/14-reports-forms.md#f14-10) | – |
| #420 | 5. A title block made from a DXF / DWG block | elecktrikgenie | [1.13](phase-1-speed.md#1-13) (blocks as symbols) | Blocks as symbols, not as title blocks |
| #421 | 1. Holes across the width and slots on copper bars | elecktrikgenie | [F16.17](phase-4-parity/16-panel-layout.md#f16-17), [F16.10](phase-4-parity/16-panel-layout.md#f16-10) | – |
| #421 | 2. A drawing of each bar (flat pattern, bent view) | elecktrikgenie | [F16.17](phase-4-parity/16-panel-layout.md#f16-17) (copper unfold) | – |
| #421 | 3. Bars placed in the layout and 3D, with clearance checks | elecktrikgenie | [F16.17](phase-4-parity/16-panel-layout.md#f16-17) | – |
| #417 | All drilling patterns of an EPLAN part, chosen per placed device | elecktrikgenie | [F13.3](phase-4-parity/13-parts.md#f13-3) | – |
| #417 | Door cutouts for devices on the plate; "Hole" instead of "Tapped hole" | elecktrikgenie | [F16.10](phase-4-parity/16-panel-layout.md#f16-10) | – |
| #398 | Normals in EPLAN 3D mesh streams (fix ready) | elecktrikgenie | – | – |
| #398 | Macro folder (`$(MD_MACROS)`) for parts imports; a folder of `.ema` files; 3D window macros on their own | elecktrikgenie | [4.2](phase-4-parity/README.md#4-2), [4.5](phase-4-parity/README.md#4-5), [F01.13](phase-4-parity/01-project.md#f01-13) | – |
| #398 | EPLAN symbol definitions read from the user's own PXF export; `merge_symbol_definitions` cannot refresh a definition | elecktrikgenie | [4.1](phase-4-parity/README.md#4-1) | – |
| #418 | Multi-pole single-line placements: `n` pins per drawn point, one label per point | elecktrikgenie | [4.2](phase-4-parity/README.md#4-2), [F05.10](phase-4-parity/05-symbols.md#f05-10) | – |
| #419 | EPLAN `SPECIAL` connection symbols (T-nodes, angles, interruption and definition points, structure boxes) read as the native ones; such macros as window macros; autoconnect after insert | elecktrikgenie | [4.1](phase-4-parity/README.md#4-1), [4.2](phase-4-parity/README.md#4-2) | – |
| #403 | EPLAN projects from the PXF export (`.epj`) | elecktrikgenie, later | [4.1](phase-4-parity/README.md#4-1) (its samples answer [0.11](decisions.md#d-0-11)) | – |
| #416 | 1–4. Busbar Icw / Ipk, assembly ratings, temperature rise to IEC/TR 60890, forms of separation | elecktrikgenie, later | [6.20](phase-6-beyond.md#6-20) | – |
| #416 | 5. Template creates no enclosure; load shows `-0.00`; short-circuit report leaves out devices not in the single-line diagram | elecktrikgenie | – (fix on master) | – |
| #423 | Symbols from PNG, JPEG and SVG pictures | elecktrikgenie (offered) | [F05.14](phase-4-parity/05-symbols.md#f05-14) | – |
| #424 | User symbol library across projects, with folders, search and previews | free | [3.4](phase-3-project-file.md#3-4), [3.5](phase-3-project-file.md#3-5), [3.6](phase-3-project-file.md#3-6) | – |
| #424 | Edit a placed symbol from the page, save as project or user library copy | free | [F05.5](phase-4-parity/05-symbols.md#f05-5) | – |
| #424 | Exchange a symbol keeping tag, PLC address, pins, function text, part and wires | free | [F05.4](phase-4-parity/05-symbols.md#f05-4), [2.43](phase-2-object-model.md#2-43) | – |
| #424 | Visibility of function texts per placed symbol | free | [2.8](phase-2-object-model.md#2-8), [2.14](phase-2-object-model.md#2-14) | Arrangements built (2.8) |
| #424 | Cross references between a PLC box and its I/O symbols | free | [F10.9](phase-4-parity/10-plc-bus.md#f10-9), [F07](phase-4-parity/07-cross-references.md) | – |
| #422 | Highlight every function of the selected device on all pages, in its own colour, switchable | free | [1.8](phase-1-speed.md#1-8), [F02.7](phase-4-parity/02-pages.md#f02-7) | Cross-probing between views; not the highlight |
| #397 | Two pages of one project side by side (viewer first, then editable); freeze the main page | free | [1.19](phase-1-speed.md#1-19) | Page in its own window, several projects; not two pages of one project |
| #393 | A list of links to manufacturers' download pages | free | [F13.12](phase-4-parity/13-parts.md#f13-12), [C.4](content.md#c-4) | – |
| #221 | 1. "Add New" in the pane menu | ollieeeeeee | [1.16](phase-1-speed.md#1-16) | **Built in the fork too** (fork #17): offered to him or dropped |
| #221 | 2–5. Context menus per pane, Schematics tab, page tree, page icons | ollieeeeeee | [1.16](phase-1-speed.md#1-16) | Ribbon arrow keys only |
| #343 | Tags of narrow devices on mounting pages | RoelfA | – | – |
| #277 | Installation plans, symbol variants, `.epr` import | Zantobix | [6.6](phase-6-beyond.md#6-6) | – |
| #278 | Lighting calculation from floor plans (or an export of luminaire positions) | free; the maintainer is undecided | [6.5](phase-6-beyond.md#6-5) | – |
| #263 | Circuit simulation | nilres | [6.1](phase-6-beyond.md#6-1) | – |
| #362 | Target architecture | – | [phase 0](phase-0-decisions.md) | Approved 2026-12-03 |

## Open pull requests that touch rewritten code

| Pull request | Overlap | Order |
| --- | --- | --- |
| #394 circuit simulation | `model.rs`, command registry | Merged on master; brought into the rewrite |
| #407 split projects in the web editor | Folder store, `openecraft-ui` io ([3.2](phase-3-project-file.md#3-2), [3.24](phase-3-project-file.md#3-24), [3.30](phase-3-project-file.md#3-30)) | Merged on master; taken into the store |
| #411 distribution board overview | `history.rs`, checks, reports ([2.3](phase-2-object-model.md#2-3), [2.4](phase-2-object-model.md#2-4)) | Merged on master; brought into the rewrite |
| #382 PDM links by page id | Page IDs ([2.1](phase-2-object-model.md#2-1)) | Merged on master; the ObjectIds take it over |
| #293 navigation, Schematics ribbon | `strips.rs`, ops | Merged on master; brought into the rewrite |
| #412, #415, #396 parts server; #344 mounting tags | None | – |

Mounting planes (#297) were merged upstream as #351: [4.9](phase-4-parity/README.md#4-9) only moves them to the new
model.

On 2026-12-03 a test merge of the ten upstream commits since the last sync (`701aa58c`) into `arch/next` gave 38
conflicting files, mostly from the moves of [2.45](phase-2-object-model.md#2-45) and the reports added upstream
(#385). The [upstream sync](progress/README.md#upstream-sync-2026-12-02-owner-lane-a) resolves them.
