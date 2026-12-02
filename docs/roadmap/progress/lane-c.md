# Lane C progress

Lane C owns roadmap [3.1](../plans/3-1-project-folder-store.md) (project folder store) from PR 6 to 9, then the
unmet done-when of 1.18 and the follow-ups of 1.21. When blocked it takes phase-3 items on files and sharing that no
open pull request claims. Pull requests go into `arch/next`, titled `[C] <item>: <title>`.

State on 2026-12-01.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 3.1 PR 1 to 4 | #18, #27, #23, #30 | | Merged (ProjectStore, callers, SQLite store, `.oecproj`) |
| 3.1 PR 5 | #38 | `feat/save-per-op` | Merged (arch/next `92d752c1`) |
| 3.1 PR 6 | #49 | `feat/crash-test` | Claimed, building (kill tests of `SqliteStore` and of the folder save) |
| 3.1 PR 7 | #50 | `feat/oecz-folder` | Claimed, building (`.oecz` version 3 of the folder files) |
| 3.1 PR 8 | #51 | `feat/library-files` | Claimed; builds after PR 7 merges (both change `layout.rs` save and load) |
| 3.1 PR 9 | | | Docs and changelog |
| 1.18 | #20 | | Merged, done-when not met: 60 fps and picking under 1 ms not proven. Needs a measured benchmark |
| 1.21 follow-ups | #36 | | Merged; see below |

## Notes

- The project folder of PR 4 and 5 holds the split JSON files (`project.json`, `pages/`, `data/`), not
  `project.oecdb`: `openecraft-store-sqlite` has no caller yet. So PR 6 tests both the SQLite store and the folder
  save, PR 7 zips the folder files (no SQLite backup in `openecraft-core`, which stays wasm-clean) and PR 8 moves
  library items out of the project fields, not out of a database.

## Questions for the maintainer (asked one at a time at the end)

1. Should the project folder move onto `project.oecdb` as ADR 0003 says, or keep the split JSON files that git can
   merge record by record? Recommendation: keep split JSON as the folder format and use SQLite later only as a cache
   or for the server; EPLAN keeps a database per project, which is what makes its projects hard to merge.
2. Until that is decided, may the 3.1 done-when "survives a kill during a save" be read as "the folder save is
   journaled and the kill test passes"?

## 1.21 follow-ups (review of #36, not checked whether the fix covered them)

1. A monitor restore also applies the ribbon, workspace and navigator tab (`monitors_ui.rs` calls `apply_layout`);
   it should apply only the dock and pane windows.
2. Off Windows the fallback key uses `pixels_per_point`, so zooming or moving the window switches the setup; return
   early when `io::monitors()` is empty, or use `native_pixels_per_point`.
3. The main window's place is not stored or restored.
4. Project windows (1.20) are not restored.
5. Dialog places are not tracked: cover them or narrow the item and the CHANGELOG.
