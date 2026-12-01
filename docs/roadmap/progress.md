# Progress and resume notes

Where the development of the roadmap stands, and how to pick it up again. Work happens on the fork
`Wildness7471/OpenECraft`, branch `arch/next`, one pull request per roadmap item. The maintainer approved code pull
requests into `arch/next` and asked to continue as if the target architecture were approved.

State on 2026-12-01.

## Merged into `arch/next`

| PR | Item | Change |
| --- | --- | --- |
| #3 | 1.22 | Text width factor tested on screen |
| #4 | 1.15 | Example projects on the Home page of the File tab |
| #5 | 1.1, 0.12 | Benchmark projects and speed limits in CI (`bench.yml`) |
| #6 | 1.13 | DXF / DWG blocks imported as symbols, attributes as tags |
| #7 | 1.12 | PDF/A-3b and PDF layers |
| #8 | 1.25 | Wire setting: warning per line instead of reconnecting moved devices |
| #9 | 1.23 | Layer manager |
| #10 | 1.8 | Cross-probing between schematic, layout, 3D, bill of materials and PLC |
| #11 | 1.9 | Print document opened safely on Windows |
| #12 | 1.5 | Per-page R-tree, object snaps |
| #13 | 2.1 | Hidden ObjectIds, file format 3 |
| #14 | 2.6 PR 1 | Units module |
| #15 | 1.10 | PLCnext Engineer export |
| #16 | 1.11 | Komax, Schleuniger, Rittal wire machine exports |
| #17 | 1.16 | Arrow keys in the ribbon, Add New in the pane menu |
| #18 | 3.1 PR 1 | `ProjectStore` trait, memory and folder backends |

`arch/next` is at `773fd763`; `cargo test --workspace` passed there (3760 tests).

## Open, not merged

| Branch | Item | State | Next step |
| --- | --- | --- | --- |
| `wip/merge-train-2` | #19-#22 | `arch/next` with #22, #21, #19 and #20 merged; conflicts resolved; gates **not run** | Run the three gates on it, fix, fast-forward `arch/next` to it; delete the four feature branches |
| `feat/op-engine-skeleton` (PR #22) | 2.3 PR 1 | Reviewed, fixed | Merged by the train above |
| `feat/page-windows` (PR #21) | 1.19 | Reviewed, fixed | Merged by the train above |
| `feat/command-line` (PR #19) | 1.17 | Reviewed, fixed | Merged by the train above |
| `feat/3d-view-speed` (PR #20) | 1.18 | Done-when not met (60 fps, picking under 1 ms not proven); CI failed on clippy `manual_is_multiple_of`, fixed at the branch tip | Merged by the train above; item stays open |
| `feat/model-view-sections` | 1.14 | Implementation, review fixes and a merge of `arch/next` pushed; final gates and PR not done | Run gates, open the PR; `wip/model-view-sections-15` holds an older fix attempt, compare and delete |
| `feat/prop-ids` | 2.6 PR 2 | `wip:` commit, unfinished | Finish with the item workflow |
| `feat/store-callers` | 3.1 PR 2 | `wip:` commit, unfinished | Finish with the item workflow |
| `feat/store-sqlite` | 3.1 PR 3 | `wip:` commit, unfinished | Finish with the item workflow |
| `feat/plot-styles` | 1.24 | `wip:` commits, unfinished | Finish with the item workflow |

## Next items after those

2.3 PR 2 (History over the engine), then 2.3 PR 3 and 4 in series; 1.20 (needs 1.19); 1.21 (needs 1.20); 2.6 PR 3
(after PR 2); 3.1 PR 4 (needs PR 1 and 3); 2.4 after 2.3. Plans: [plans/](plans/).

## How the work runs

- One workflow per batch: build (Sonnet) in an agent-owned worktree, independent review, fix (Sonnet), push, pull
  request into `arch/next`. The build step continues from `origin/<branch>` when a `wip:` commit is there.
- Agents work on a local branch name of their own (`work/<key>`) and push `HEAD:<branch>`, because a branch checked out
  in another worktree cannot be checked out again.
- A hook blocks writing into another session's worktree; agents must use worktrees they own
  (`isolation: worktree`).
- Merging: a merge train in one agent-owned worktree merges the reviewed branches, resolves CHANGELOG and catalog
  conflicts (tidy example), runs the gates once and fast-forwards `arch/next`. GitHub then marks the pull requests merged.
- CI on the fork: macOS runners never start (jobs are cancelled after about 2.5 hours), so the gate is the Linux,
  Windows and web jobs. Every push ran CI twice (push and pull request); cancel the push runs of pull request branches.
- Known before this work: 3 clippy warnings on newer rustc (`epr/convert.rs:1286`, `app/harness_ui.rs:254`, `:260`) and
  a sometimes failing Windows test in `openecraft-client` (`credentials::windows`).
- Set `CARGO_INCREMENTAL=0` and delete `target/` after a push: parallel builds filled the disk twice.

## Questions waiting for the maintainer

Asked one at a time, each with an explanation, a recommendation and what EPLAN does:

1. The 14 rows marked as left out of the roadmap (groups A to D; EEC formats; EEC diagram editor).
2. [D-AG05](decisions.md#d-ag05): how the content of a switched-off project option is kept.
3. [0.12](decisions.md#d-0-12): review of the content of the generated benchmark projects.
4. Confirm the provisional defaults [P-1 to P-7](decisions.md#provisional-defaults).
5. Whether to merge PR #2 (`docs/architecture-first` into `docs/roadmap`).
6. The limits of the 5,000-page benchmark, which were extrapolated, not measured.
