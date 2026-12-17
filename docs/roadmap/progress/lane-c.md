# Lane C progress

Lane C owned roadmap [3.1](../plans/3-1-project-folder-store.md) (project folder store) PR 6 to 9, 1.18 and the
follow-ups of 1.21 (merged). Since 2026-12-03 it owns the JSON store: 3.24, the benchmark of plan 3.25, 3.28, 3.30,
3.25a, 3.26, 3.3 with 3.27, 3.14 ([README](README.md#json-store-only-decision-018)). When blocked it takes phase-3 items on files and sharing that no
open pull request claims. Pull requests go into `arch/next`, titled `[C] <item>: <title>`.

State on 2026-12-16: paused at a stopping point (maintainer's request), nothing in flight. #152 to #155 are claims without code. Order when resumed: 3.6 PR 2, 3.26 PR 1 to 6, 3.14, 3.7, 3.10. 3.26 is not blocked: #106, #107 and #112 of 2.3 are merged and `Op::Legacy` is gone; what stays of 2.3 (`legacy_mut`, `legacy_writes.txt`) still makes typed steps through `engine::diff`.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 3.1 PR 1 to 4 | #18, #27, #23, #30 | | Merged (ProjectStore, callers, SQLite store, `.oecproj`) |
| 3.1 PR 5 | #38 | `feat/save-per-op` | Merged (arch/next `92d752c1`) |
| 3.1 PR 6 | #49 | `feat/crash-test` | Merged (arch/next `1b29b969`): kill test of `SqliteStore` only. The folder kill test is not done: `ProjectFolder::save` has no journal over several files, and reusing `storage/folder.rs`'s journal means widening its path confinement (new design). 3.1 done-when stays open |
| 3.1 PR 7 | #50 | `feat/oecz-folder` | Merged (arch/next `1b29b969`): archive version 3 of the folder files |
| 3.1 PR 8 | #51 | `feat/library-files` | Merged (arch/next `db3a6951`): forms, title blocks, plot frames, macros as `library/general/<kind>/<stem>.json`. Second review: write `library/` before `data/`, and `FOLDER_LAYOUT` 2 in `Name.oecproj` (not `storage::LAYOUT`, which released versions read) so older builds refuse a folder with library files |
| 3.1 PR 9 | #67 | `feat/folder-store-docs` | Merged (arch/next `87eefbdd`, train C7) |
| 1.18 | #20 | | Merged, done-when not met: 60 fps and picking under 1 ms not proven |
| 1.18 S1 | #52 | `feat/pick-bvh` | Merged (arch/next `a3dccd3c`). Picking through `Bvh::ray`: mean 0.53 to 0.54 us, max 8.7 us at 10,000 objects (was about 422 ms zoomed out). Picking half of the done-when met |
| 1.18 S2 | #66 | `feat/gpu-frame` | Merged (arch/next `9f2110d7`). Draws only the runs of objects in view; runs less than 2,048 vertices apart merge, and more than 64 runs or 70 % of the vertices fall back to one draw of the whole part. 10,000 boxes in build order: zoomed in 1 call, 69,768 of 120,000 vertices; zoomed out and any shuffled order fall back to the full draw (never worse than before). Follow-up: sort objects by space when the buffers are built to keep the saving. GPU frame time not measured (no headless GL): 60 fps still unproven |
| 1.18 S3 | #61 | `feat/paint-order` | Merged (arch/next `6aa355a4`). CPU projection at 10,000 boxes: zoomed in 2.9 ms (was 19), zoomed out 11.6 ms (was 422); 21.6 ms when rerun on the loaded machine during the train |
| 1.21 follow-ups | #69 | `feat/workspace-followups` | Merged (arch/next `63a994cf`, train C7). Code on arch/next already covered all five; this adds `App::restore_setup` (UI-free) and regression tests; dialog places stay untracked (CHANGELOG narrowed) |
| 3.1 PR 10 | #76 | `feat/folder-oecdb` | Merged (train of lane A). Not in it: `.oecz` v3 online backup, a command for `export_split` |
| 3.2 | #88 | `feat/store-suite` | Merged (train of lane A). One conformance suite over MemoryStore, SqliteStore and the project folder store (database and split files), foreign changes counted; loads and the CLI commit go through `ProjectFolderStore`; ratchets pin the remaining direct callers. Done-when partial |
| 3.2 PR 2 | #89 | `feat/store-engine` | Merged (arch/next `0f05c9ad`). Full saves, creation and save counts through `ProjectStore`; the `ProjectFolder` ratchet lists only the 2 archive callers. Not done: the split `.oecp` format (7 pinned callers) moves when `FolderStore` counts foreign changes, a later pull request of 3.2 |
| 3.24 | #133 | `feat/json-store` | Merged (253e900d). The folder back on its JSON files, `.gitignore`/`.gitattributes` of ADR 0015, `openecraft-store-sqlite` deleted (D-R10); conformance suite on MemoryStore, FolderStore and ProjectFolderStore; a save stopped midway leaves the old project except the id counter |
| 3.25 PR 6 | #134 | `perf/storage-bench` | Merged: the storage benchmark at 500 and 2,000 pages (5,000 past the time limit), today's split files and the kind-block prototype at groups of 1, 16, 64 and 256; table in `docs/architecture/storage.md` |
| 3.28 | #135 | `feat/client-numbers` | Merged. Review fixes: the counter record saved after every folder commit (editor and CLI), old folders start client 0 at a random slot above `next_id.json` as `scatter_ids` did, renumbering covers `device_ids`. Open: nothing calls `renumber_unpushed` yet (clash on open needs `verify --repair` until 3.29/3.31) |
| 3.30 | #136 | `feat/fs-layer` | Merged: plan 3.25 PR 0: `storage::fs::FileSystem` with `Disk` and `Memory`; stores, layout, archive and workcopy go through it; a conventions test keeps `std::fs` out. OPFS, Android, iOS later |
| 3.25a PR 1 | #137 | `feat/canonical-writer` | Merged: one property per line, defaults left out, ids as "client.counter", BLAKE3 hashes, `LAYOUT` 2 (a layout 1 folder is rewritten whole on its first commit; one-line layout 1 files keep text ids). `API_VERSION` 2: plugins get no keys at their default (docs/plugins.md). Benchmark re-run not done (disk) |
| 3.25a PR 2 | #138 | `feat/page-graphics` | Merged (63cbfecc) |
| 3.25a PR 3 | #139 | `feat/group-records` | Merged: cables and harnesses in group files by ID (16 per file, 64 KB out, 48 KB back), merge driver per record; a stale own file is removed on commit. Open: `group::join` keeps a duplicate id silently (own file wins) |
| 3.25a PR 4 | #140 | `feat/part-files` | Merged: parts in `data/parts/<prefix>/<rest>.json` in the library's file format; a prefix with a lower-case letter gets `~` + 8 hex of its hash (one folder per case on NTFS), a trailing dot or space is hex-escaped (`%2E`, `%20`; the plan's `%` prefix left the space). Open: name check of part files (PR 7) |
| 3.25a PR 6 | #142 | `perf/split-bench` | Merged (train C, 2026-12-14). Measures the project folder (layout 3, library files) on Windows, local NVMe: 500 / 2,000 / 5,000 pages first save 13.4 / 58.8 / 130 s, open 8.5 / 33 / 261 s, macro save 6.9 / 95 / 252 s. Open under 1 s and edit under 100 ms missed; done-when 4 not met (question 5). `commit` reads back every handed device file (about 1 ms each): left to 3.26 and the writer thread. Left for another machine: Linux, network share, cold open |
| 3.25a PR 7 | #141 | `feat/file-tools` | Merged: `fmt`, `check` (`--staged` reads the whole git index), `show_file`, `find_device`; check reports a duplicate id in a group and an own file. Open: `fmt` drops defaults only in cables, harnesses, devices, strips, plugs and PLC cards; pages, part files and `data/<field>.json` keep the text-canonical form (a page alone cannot write its structure references). The editor's hook install waits for 3.29 |
| Speed gate (D-R8) | | `docs/architecture-first` | Done (`c0b9dd07`): `lanes.py` runs the 500-page `scale` example in every train; limits twice the best train, at least 50 ms, only falling |
| 3.18 | #143 | `feat/project-ids` | Merged (4638b55a) |
| 3.17a | #144 | `feat/check-on-open` | Merged (9c3859c4) |
| 3.4 PR 1 | #145 | `feat/library-files` | Merged (0b96766f): file model, symbols, macros, title blocks, plot frames, report schemes, arrangements, function definitions, user properties, tables, rule sets, page templates (layout 3) |
| 3.4 PR 2 | #146 | `feat/library-files-2` | Merged (train C, 2026-12-15): layers, plot styles, forms, dictionaries as library files (layout 4); `PlotTable.styles` defaulted so `check_files` accepts the folder; `.oecz` of a newer layout refused. Left: deterministic migration IDs, sha-derived part IDs in `.oecp` / web save, `inspect` reading `library/` |
| 3.27 | #147 | `feat/open-cache` | Merged (train C, 2026-12-15). `.cache/open.bin` (size, time, hash, racily clean; format and layout in its stamps). 5,000 pages open in 733 ms from the cache; memory 435 / 644 MB. Review fixed: devices and cables not bound on a hit. Left: cache written on open only, not after a save (`shortcut:`); no open-time indexes in the image yet |
| 3.3 | #148 | `feat/pages-on-demand` | Merged (train C, 2026-12-15). Model and folder part: `load_lazy`, per-page graphics state, `load_graphics`, loaded-page counter (5,000 pages: test at model level). Save keeps graphics and documents of unloaded pages; an unloaded page given new graphics is an error. A lazy cache hit skips the daily backup. No front end calls it yet (no changelog) |
| 3.3 PR 2 | #149 | `feat/pages-on-demand-2` | Merged (train C, 2026-12-15). Editor and CLI open folders lazily; canvas, exports (`load_graphics_for_export`), print, Save as and CLI / MCP tools load the pages they read. Review fixed: a broken graphics file blocked Open, New and Close (editor and MCP), an error posted every frame. Left: recovery copy and unloaded marks not checked |
| 3.13 | #150 | `feat/library-hashes` | Merged (train C, 2026-12-15). Content hash and revisions per library item in `history/library/<day>.jsonl` (`merge=union`), removals recorded; `library_sync` skips older copies and items removed here; command shows hash and revisions. Left: no editor pane for items, parts sync untested, `append_history` race between two processes, 3.15 / 3.26 take the lines over |
| 3.6 | #151 | `feat/standards` | Merged (arch/next `8e94105c`). Ordered list, one resolver for 9 kinds (`ROUTED`), standards in netlist and analysis shape, history per standard, check, commands, settings field. Done-when not met yet: pins are stored but not read by drawing, index or netlist; part, property, table, rule_set, layer, plot_style and dictionary_entry still read General only. Not benchmarked |
| 3.6 PR 2 | #155 | `feat/standards-2` | Claimed, not started: pins in drawing, index and netlist, the other 7 kinds, a command that adds an item to a standard, translated docs, drawing speed measured |
| 3.26 PR 1 | #154 | `feat/journal-writer` | Claimed; builds after 3.6 PR 2 |
| 3.7 | #152 | `feat/item-numbers` | Claimed; builds after 3.26 |
| 3.10 | #153 | `feat/parts-as-files` | Claimed; builds after 3.7 |

## Next (README, "What each lane takes next")

JSON store only (README, decision 0.18 accepted 2026-12-03; order of 2026-12-03): 3.2 (#89) is merged; next 3.24 (3.1 PR 11, the folder back on its JSON files), the benchmark of [plan 3.25](../plans/3-25-readable-files.md) PR 6 (line format; the grouping key is decided: kind blocks), 3.28 (client numbers), 3.30 (file system layer), 3.25a; 3.26 after the last pull request of 2.3 ([plan](../plans/3-26-operation-journal.md)), 3.27 with 3.3 beside it; 3.25b after 2.2b. No new SQLite work. Between them: 3.17a, 3.18, 3.4, 3.13, 3.6, 3.7, 3.10, 3.14 and 1.4 (1.7 is folded into 5.17); phase-3 items needing 2.3 wait for its last pull request. Check upstream #337 (AI assistant, the open project over MCP) against 3.21 after lane A's upstream sync. Lane C no longer runs trains of its own: a reviewed pull request is queued with `git lanes ready <branch>`; this computer runs `git lanes watch` (2026-12-02: strongest, so it runs the trains of all lanes, at Idle priority) and builds without a shared `target-dir`.

Builds run at full speed since 2026-12-07; disk space (about 25 to 45 GB free) and memory are the limits.

## Notes

- Train C7 (2026-12-02, #67 and #69 onto the upstream sync, arch/next `9d9333bd`): first train with nextest, the shared
  target folder (since removed: it builds the wrong code, README) and rust-lld; 4,307 of 4,310 passed, the 3 i18n catalog failures were a misplaced cli entry, fixed by
  `tidy` (27 of 27 after). Both clippy lines: known warnings only.
- Merge train C1 (2026-12-02, #49 and #50): gates passed except three tests skipped because they hung for hours at
  almost no CPU while other builds ran: `panel_ui::tests::nothing_drawn_in_3d_clips_anything`,
  `panel_ui::tests::parts_placed_in_a_room_go_into_the_schematic_for_the_protective_device_chosen` (canvas) and
  `storage::tests::libraries_are_stored_by_name` (parts-server). Neither PR touches their code; rerun them on a quiet
  machine. Train C4 (#61): the full workspace run died once while `libraries_are_stored_by_name` ran (load);
  split reruns passed. Train C2 (#52) ran all three alone and in the full run: they pass (canvas ones in release in about
  30 s; `libraries_are_stored_by_name` needs `--bins`).

- 2026-12-02: parallel builds filled C: (98 %); the PR 7 fix and the first 1.18 S1 build stopped. Run at most two
  builds at once and delete `target/` of finished agent worktrees.

- 1.18 scoping (2026-12-02): the desktop draws on the GPU (`view3d.rs:214`, `gpu3d.rs`), which uploads the whole
  scene and has no cull; the CPU `project()` measured in #20 runs on the desktop only for a click or hover, so a
  zoomed-out click costs about 422 ms at 10,000 boxes. `pick_3d` scans projected faces; `paint_order`
  (`vec3.rs:132`) is all pairs.

- The project folder of PR 4 and 5 holds the split JSON files (`project.json`, `pages/`, `data/`), not
  `project.oecdb`: `openecraft-store-sqlite` has no caller yet. So PR 6 tests both the SQLite store and the folder
  save, PR 7 zips the folder files (no SQLite backup in `openecraft-core`, which stays wasm-clean) and PR 8 moves
  library items out of the project fields, not out of a database.

## Questions for the maintainer (asked one at a time at the end)

Questions 1, 2 and 4 (folder store, its journal, the kill done-when) are answered by decision 0.17 and 3.1 PR 10.

3. 1.18 needs a frame time measured on a real GPU. Can you run the desktop editor on a large layout and read the
   frame time (a measurement overlay can be added), or should 1.18 count as done on vertex counts and CPU cost?
   Recommendation: add a frame-time readout and measure once on your machine; EPLAN gives no fps figure either.

5. 3.25a done-when 4 is not met: the project folder opens in 8.5 s at 500 pages and 261 s at 5,000 (budget 1 s), and a
   macro save takes 6.9 to 252 s (budget 100 ms). Should 3.25a close with these numbers recorded and the speed work
   go to 3.26 (journal) and the writer thread, or stay open until the budgets are met? Recommendation: close it as
   measured, and make "open under 1 s at 500 pages" a done-when of 3.26.

## 1.21 follow-ups (review of #36, not checked whether the fix covered them)

1. A monitor restore also applies the ribbon, workspace and navigator tab (`monitors_ui.rs` calls `apply_layout`);
   it should apply only the dock and pane windows.
2. Off Windows the fallback key uses `pixels_per_point`, so zooming or moving the window switches the setup; return
   early when `io::monitors()` is empty, or use `native_pixels_per_point`.
3. The main window's place is not stored or restored.
4. Project windows (1.20) are not restored.
5. Dialog places are not tracked: cover them or narrow the item and the CHANGELOG.
