# Upstream issues and pull requests

The open issues and pull requests of `nilres/OpenECraft` mapped to roadmap items, so that no one builds the same thing
twice. Shared with the maintainer on [nilres/OpenECraft#362](https://github.com/nilres/OpenECraft/issues/362#issuecomment-7394654246)
(2026-12-03), with the timeline proposed there. Issues are disabled on the fork; this repository's numbers never
appear here, every reference is written in full.

Back to the [roadmap](README.md). Update this file when an issue is opened, closed or claimed.

## Before a lane claims an item

Check this file. An item marked **upstream** is not built in the fork; the lanes only move it to the new model once it
is merged upstream. An issue under **Fix on master** is left to upstream contributors unless the maintainer asks.

## Fix on master

Bugs of the current behaviour that need no item of the new model.

| Issue | What | Note |
| --- | --- | --- |
| nilres/OpenECraft#402 | `parts_import` sends a file to the public parts server when no server is set | Privacy; fix first |
| nilres/OpenECraft#400 | Fuse disconnection times far below the curve range | Short-circuit calculation |
| nilres/OpenECraft#404 | A wire between two contacts of one device is left out of the panel wiring | |
| nilres/OpenECraft#405 | Enclosure 3D model dropped when larger than the part size | Part import |
| nilres/OpenECraft#409 | Connection points field cuts off long designations | Properties pane |
| nilres/OpenECraft#410 | Device tag repeated on every connector pin | Later also [F08](phase-4-parity/08-terminals-plugs.md) |
| nilres/OpenECraft#413 | Paste does not keep the coordinates of the copied objects | |
| nilres/OpenECraft#343 | Tags of narrow devices overlap on mounting pages | Pull request nilres/OpenECraft#344 |
| nilres/OpenECraft#395 | Automatic connections (question) | Exists; an answer is enough |

## Issues covered by a roadmap item

| Issue | Item | State |
| --- | --- | --- |
| nilres/OpenECraft#221 UX improvements | [1.16](phase-1-speed.md#1-16) | Ribbon arrow keys built; the rest open |
| nilres/OpenECraft#397 multi-window schematic view | [1.19](phase-1-speed.md#1-19), [1.20](phase-1-speed.md#1-20) | Built in the fork |
| nilres/OpenECraft#422 highlight cross-referenced devices | [1.8](phase-1-speed.md#1-8), [F02.7](phase-4-parity/02-pages.md#f02-7) | Cross-probing built; highlight of related functions open, by ObjectId after [2.19](phase-2-object-model.md#2-19) |
| nilres/OpenECraft#424 custom devices and symbol libraries | [3.4](phase-3-project-file.md#3-4), [3.6](phase-3-project-file.md#3-6), [F05.4](phase-4-parity/05-symbols.md#f05-4), [F05.5](phase-4-parity/05-symbols.md#f05-5) | Planned; exchange keeping tag and data needs [2.43](phase-2-object-model.md#2-43) |
| nilres/OpenECraft#423 symbols from pictures | [F05.14](phase-4-parity/05-symbols.md#f05-14) | Planned |
| nilres/OpenECraft#403 EPLAN projects from PXF (`.epj`) | [4.1](phase-4-parity/README.md#4-1) | Planned; its samples answer decision [0.11](decisions.md#d-0-11) |
| nilres/OpenECraft#398, #417, #418, #419 EPLAN macro and part import | [4.1](phase-4-parity/README.md#4-1), [F12](phase-4-parity/12-macros.md), [F13](phase-4-parity/13-parts.md) | Planned; fixes that stay inside the importers can land on master now |
| nilres/OpenECraft#420 title blocks from DXF | [3.4](phase-3-project-file.md#3-4), [1.22](phase-1-speed.md#1-22) | Width factor tested in the fork; fit width and multi-line text open |
| nilres/OpenECraft#421 copper bars | [F16.17](phase-4-parity/16-panel-layout.md#f16-17) | Planned |
| nilres/OpenECraft#416 IEC 61439 assemblies | [6.20](phase-6-beyond.md#6-20) | Planned |
| nilres/OpenECraft#393 links to manufacturer idz files | [C.4](content.md#c-4) | Planned |
| nilres/OpenECraft#263 circuit simulation | [6.1](phase-6-beyond.md#6-1) | **Upstream**: nilres/OpenECraft#394 |
| nilres/OpenECraft#297 several mounting planes | [4.9](phase-4-parity/README.md#4-9) | **Upstream**: merged as nilres/OpenECraft#351 |
| nilres/OpenECraft#278 lighting calculation | [6.5](phase-6-beyond.md#6-5) | Later |
| nilres/OpenECraft#277 residential installations | [6.6](phase-6-beyond.md#6-6) | Later |
| nilres/OpenECraft#362 target architecture | [phase 0](phase-0-decisions.md) | Approved 2026-12-03 |

## Open pull requests that touch rewritten code

| Pull request | Overlap | Proposed order |
| --- | --- | --- |
| nilres/OpenECraft#394 circuit simulation | `model.rs`, command registry | Merged before the move-only pull requests of [2.45](phase-2-object-model.md#2-45) and [2.46](phase-2-object-model.md#2-46) |
| nilres/OpenECraft#407 split projects in the web editor | Folder store, `openecraft-ui` io ([3.2](phase-3-project-file.md#3-2), [3.24](phase-3-project-file.md#3-24), [3.30](phase-3-project-file.md#3-30)) | Merged as it is; taken into the store |
| nilres/OpenECraft#411 distribution board overview | `history.rs`, checks, reports ([2.3](phase-2-object-model.md#2-3), [2.4](phase-2-object-model.md#2-4)) | Merged before the move-only pull requests |
| nilres/OpenECraft#382 PDM links by page id | Page IDs ([2.1](phase-2-object-model.md#2-1)) | Merged as it is; the ObjectIds take it over |
| nilres/OpenECraft#293 navigation, Schematics ribbon | `strips.rs`, ops | A small rebase |
| nilres/OpenECraft#412, #415, #396 parts server; #344 mounting tags | None | – |

On 2026-12-03 a test merge of the ten upstream commits since the last sync (`701aa58c`) into `arch/next` gave 38
conflicting files, mostly from the moves of [2.45](phase-2-object-model.md#2-45) and the reports added upstream
(nilres/OpenECraft#385). The [upstream sync](progress/README.md#upstream-sync-2026-12-02-owner-lane-a) resolves them.
