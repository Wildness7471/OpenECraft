# Lane A progress

Lane A owns roadmap [2.3](../plans/2-3-operations.md) (operations) from PR 4 to the last PR, then
[2.4](../plans/2-4-incremental-queries.md) (incremental queries) from A2 to C3. When blocked it takes phase-2 items on
queries, the navigator and commands that no open pull request claims. Pull requests go into `arch/next`, titled
`[A] <item>: <title>`.

State on 2026-12-02.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 2.3 PR 1 to 3 | #22, #28, #34 | | Merged (engine, History over it, write guard) |
| 2.4 A1 | #37 | `feat/query-engine` | Merged (arch/next `92d752c1`) |
| 2.3 PR 4 | #42 | `feat/commands-through-engine` | Merged, train 8 (arch/next `75cc99bb`); website logs as `Origin::Editor`; undo test covers commands without parameters plus 5 with |
| 2.3 PR 5 | #46 | `feat/typed-ops` | Merged, train 9 (arch/next `d733ed17`); only delete, cut and paste emit typed ops so far: the canvas place / move / rotate tools and the drag txn (replacing `can_commit`) move to the editor PR of 6 to N |
| 2.3 PR 6 | #64 | `feat/typed-pages` | Merged, train 11 (arch/next `6e9b236b`): the command context `Ctx`, the `TYPED` table; `delete_page` and `sort_pages` typed, the other pages commands wait for the section table (PR 8) |
| 2.3 PR 7 | #72 | `feat/typed-devices` | Claimed, building: devices commands |
| 2.3 PR 8 | #73 | `feat/typed-structure` | Claimed, building: structure commands, section table, the rest of pages |
| 2.3 PR 9 to N | | | After PR 6: one PR per `builtin/<area>.rs` in parallel (devices, structure, properties, drawing, wiring, terminals, then the rest), editor panes, canvas place / move / rotate and the drag txn |
| 2.3 last | | | Remove the `Op::Legacy` fallback |
| 2.4 A2 | #43 | `feat/change-sets` | Merged, train 8; the train added: a replaced project is a change of everything |
| 2.4 A3 | #44 | `feat/query-bench` | Merged, train 8 (was already met by A1 and 1.1; pins the generator) |
| 2.4 B1 | #47 | `feat/query-index` | Merged, train 9 |
| 2.4 B2 | #48 | `feat/query-netlist` | Merged, train 9; cold build 157 ms against 107 ms legacy on `bench_project(200)`, unconnected move 35 ms; `page_fingerprint` and the legacy path stay until C3 |
| 2.4 B3 | #57 | `feat/query-wiring` | Merged, train 10 (arch/next `1ab4d991`) |
| 2.4 B4 | #63 | `feat/query-routing` | Merged, train 11: `routing_component` and `route` queries; `kept`, `rerouted`, `routes_pending` not yet queries; an unroutable route drops the straight ways out of its own component only |
| 2.4 B5 | #58 | `feat/query-reports` | Merged, train 10; rack elevation and PV strings declare their reads, the other reports are on the ratchet `reads_everything.txt` |
| 2.4 B6 | #59 | `feat/query-checks` | Merged, train 10; checks have a local / global scope; 41 checks on the ratchet |
| 2.4 C1 | #74 | `feat/query-session` | Claimed, building |
| 2.4 C2, C3 | | | After C1 |
| 2.4 D1 to D3 | | | Wait on 2.3, 2.6 / 2.7 and 1.1 |
| 2.45 PR 1 | #45 | `refactor/core-base` | Merged (from lane D) |
| 2.45 PR 2 | #65 | `refactor/core-formats` | Merged, train 11 (arch/next `6e9b236b`) |
| 2.45 PR 3 | | | After PR 2: analysis with checks and reports (from lane D) |
| 2.46 | | | After the editor's part of 2.3 PR 6 to N (from lane D) |

## Notes

- 2.3 PR 4 to 5 touch core files every lane touches: keep them small and merge fast.
- Lane A also ran the history before the lanes ([../progress.md](../progress.md)); its last merge trains were 6
  (#34, #36) and 7 (#37, #38, #39).
- 2.6 PR 4 was built twice: #39 (lane A, before the lanes existed) and lane B's #35. #39 is the one merged; #35 was
  asked to stand down (comment on #35).
- Lane D (architecture review, 2026-12-01) asked: finish 2.3 and 2.4 before any 2.19+ domain item; after PR 5 lands,
  fan PR 6 to N out wide; give the "reads everything" wrapper (P-5) a ratchet file like `legacy_writes.txt` in the
  2.4 PR that adds it (B5/B6). Lane D's 2.45 (`openecraft-base` leaf crate) merges after lane A's train of #42 to #44
  or rebases onto it; lane A tells lane D before PR 5 merges.
- 2026-12-01: lane A took over lane D ([lane-d.md](lane-d.md)) from the architecture review session. Order: after the
  train of #42 to #44, merge arch/next into `refactor/core-base` (#45, 2.45 PR 1), fix the CORE_RULES and
  `docs/architecture.md` lines, run all three gates including the full `cargo test --workspace`, measure
  `cargo check -p openecraft-core` from clean before and after, merge with a train. Then 2.45 PR 2 (output formats)
  after 2.3 PR 5, PR 3 (analysis), and 2.46 after the editor part of 2.3 PR 6 to N. To judge on #45: the rules among
  the 16 moved modules are no longer pinned by CORE_RULES; `read_zip_limited` became `pub`.
- Train 8 (2026-12-02): #42, #43, #44 and #45 merged into arch/next `75cc99bb`; all three gates green (3 known
  warnings). Build scripts crash (`0xc0000005`) when a worktree sits in the Temp folder: keep train worktrees under
  `.claude/worktrees/`.
- Train 9 (2026-12-02): #46, #47 and #48 merged into arch/next `d733ed17`; one conflict in `analysis.rs` (the
  `Cache` holds both the B1 index and the B2 queries); all three gates green (3 known warnings).
- Train 10 (2026-12-02): #57, #58 and #59 merged into arch/next `1ab4d991` after a remerge over lane C's #51;
  B5 and B6 both added `reads_everything.txt` and its test, merged into one file with both tests; gates green.
- Train 11 (2026-12-02): #63, #64 and #65 (lane D's 2.45 PR 2) merged into arch/next `6e9b236b`; clean merge, gates green.
