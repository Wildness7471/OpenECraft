# Lane C progress

Lane C owns roadmap [3.1](../plans/3-1-project-folder-store.md) (project folder store) from PR 6 to 9, then the
unmet done-when of 1.18 and the follow-ups of 1.21. When blocked it takes phase-3 items on files and sharing that no
open pull request claims. Pull requests go into `arch/next`, titled `[C] <item>: <title>`.

State on 2026-12-01.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 3.1 PR 1 to 4 | #18, #27, #23, #30 | | Merged (ProjectStore, callers, SQLite store, `.oecproj`) |
| 3.1 PR 5 | #38 | `feat/save-per-op` | Reviewed, fixed; in merge train 7 |
| 3.1 PR 6 | | | Next: crash test |
| 3.1 PR 7 | | | `.oecz` of a project folder |
| 3.1 PR 8 | | | Library items as files (mechanism only) |
| 3.1 PR 9 | | | Docs and changelog |
| 1.18 | #20 | | Merged, done-when not met: 60 fps and picking under 1 ms not proven. Needs a measured benchmark |
| 1.21 follow-ups | #36 | | Merged; see below |

## 1.21 follow-ups (review of #36, not checked whether the fix covered them)

1. A monitor restore also applies the ribbon, workspace and navigator tab (`monitors_ui.rs` calls `apply_layout`);
   it should apply only the dock and pane windows.
2. Off Windows the fallback key uses `pixels_per_point`, so zooming or moving the window switches the setup; return
   early when `io::monitors()` is empty, or use `native_pixels_per_point`.
3. The main window's place is not stored or restored.
4. Project windows (1.20) are not restored.
5. Dialog places are not tracked: cover them or narrow the item and the CHANGELOG.
