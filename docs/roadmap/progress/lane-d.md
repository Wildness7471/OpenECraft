# Lane D progress

Lane D owns roadmap [2.45](../phase-2-object-model.md#2-45) (split of `openecraft-core`) and
[2.46](../phase-2-object-model.md#2-46) (editor panes without `&mut App`). It runs on the computer of lane A, in a
session of its own. Pull requests go into `arch/next`, titled `[D] <item>: <title>`.

State on 2026-12-02.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 2.45 PR 1 | #45 | `refactor/core-base` | Draft, built: the 16 foundation modules of `CORE_RULES` layer 1 are in `crates/openecraft-base`, core re-exports them. Waits for lane A's #42 to #44, then merges `arch/next`; `cargo test --workspace` not run yet |
| 2.45 PR 2 | | | After 2.3 PR 5: output and exchange formats (`dwg`, `export3d`, `pdf` hold `acadrust`, PNG and the fonts) |
| 2.45 PR 3 | | | After PR 2: analysis with checks and reports |
| 2.46 | | | After the editor's part of 2.3 PR 6 to N |

## Notes

- Every pull request of 2.45 moves files and changes no behaviour. It merges after a train of the other lanes, never
  in the middle of one: lane A asked for 2.45 PR 1 after #42 to #44.
- Measured on `arch/next` (2026-12-02): `acadrust`, `png` and the font crates are used by `dwg.rs`, `export3d.rs`,
  `pdf.rs` and `raster.rs` only; the parts server does not use `openecraft-core` at all.
- The build time of `openecraft-core` was not measured before the split; measure it in PR 1 so later steps have a number.
