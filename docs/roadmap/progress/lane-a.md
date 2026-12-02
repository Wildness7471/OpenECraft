# Lane A progress

Lane A owns roadmap [2.3](../plans/2-3-operations.md) (operations) from PR 4 to the last PR, then
[2.4](../plans/2-4-incremental-queries.md) (incremental queries) from A2 to C3. When blocked it takes phase-2 items on
queries, the navigator and commands that no open pull request claims. Pull requests go into `arch/next`, titled
`[A] <item>: <title>`.

State on 2026-12-01.

## Items

| Item | PR | Branch | State |
| --- | --- | --- | --- |
| 2.3 PR 1 to 3 | #22, #28, #34 | | Merged (engine, History over it, write guard) |
| 2.4 A1 | #37 | `feat/query-engine` | Merged (arch/next `92d752c1`) |
| 2.3 PR 4 | #42 | `feat/commands-through-engine` | Claimed, building (commands run through the engine: CLI, MCP, website, Plugins tab) |
| 2.3 PR 5 | | | After PR 4: typed ops for the core objects |
| 2.3 PR 6 to N | | | After PR 5: one PR per `builtin/<area>.rs`, can run in parallel |
| 2.3 last | | | Remove the `Op::Legacy` fallback |
| 2.4 A2 | #43 | `feat/change-sets` | Claimed, building (change sets from the snapshot diff) |
| 2.4 A3 | #44 | `feat/query-bench` | Claimed, building (bench harness, recompute counters, large-project generator) |
| 2.4 B1 to B6 | | | After A2 |
| 2.4 C1 to C3 | | | After B |
| 2.4 D1 to D3 | | | Wait on 2.3, 2.6 / 2.7 and 1.1 |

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
