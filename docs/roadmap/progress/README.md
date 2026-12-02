# Progress: three lanes

The roadmap is built on three computers at once, each running one **lane**. They coordinate only through the fork
`Wildness7471/OpenECraft`: branch `arch/next` (the code), draft pull requests (claims) and the lane files in this
folder on branch `docs/architecture-first` (state and notes). The maintainer approved code pull requests and merges
into `arch/next` and asked to continue as if the target architecture were approved.

| Lane | File | Owns | When blocked, takes |
| --- | --- | --- | --- |
| A | [lane-a.md](lane-a.md) | [2.3](../plans/2-3-operations.md) PR 4 to last, then [2.4](../plans/2-4-incremental-queries.md) A2 to C3 | Phase-2 items on queries, the navigator and commands |
| B | [lane-b.md](lane-b.md) | [2.6](../plans/2-6-schema-registry.md) PR 5 to 9 | Phase-2 items on properties and units |
| C | [lane-c.md](lane-c.md) | [3.1](../plans/3-1-project-folder-store.md) PR 6 to 9, then 1.18 and the 1.21 follow-ups | Phase-3 items on files and sharing, phase-1 leftovers |
| D | [lane-d.md](lane-d.md) | [2.45](../phase-2-object-model.md#2-45) (split of `openecraft-core`), then [2.46](../phase-2-object-model.md#2-46) (panes without `&mut App`) | Nothing: its items move files every lane touches, so it waits for the merge trains |

The history before the lanes (PRs #3 to #39) is in [../progress.md](../progress.md).

## What each lane takes next

Added 2026-12-02 so that no lane runs out of work. When the items of the table above are merged or wait on another
lane, a lane takes the next row of its list below whose **Needs** are merged, claims it by rule 1 and adds it to its
lane file. Take the rows in order; skip a row that still waits and come back to it. An item without a plan in
[../plans/](../plans/) gets one first when it is size L or XL (a pull request of its own on `docs/architecture-first`,
split into pull requests like the four plans there); S and M items are one pull request each.

**The spine rule holds** ([phase 2](../phase-2-object-model.md)): nothing from 2.19 on starts before 2.3 and 2.4 are
finished and `Op::Legacy` and the "reads everything" wrapper are deleted. Rows marked *after the spine* wait for that;
items of phase 3 that need 2.3 wait for the last pull request of 2.3.

| Order | Lane A: operations, queries, commands | Lane B: properties, formats, units | Lane C: files, libraries, speed |
| --- | --- | --- | --- |
| 1 | [2.18](../phase-2-object-model.md#2-18) batches | [2.14](../phase-2-object-model.md#2-14) overrides per property | [3.1 PR 10](../plans/3-1-project-folder-store.md) the project folder on `project.oecdb`, then [3.2](../phase-3-project-file.md#3-2) prove the done-when: one test suite over every store, then [3.24](../phase-3-project-file.md#3-24) store capabilities |
| 2 | [2.5](../phase-2-object-model.md#2-5) jobs API | [2.8](../phase-2-object-model.md#2-8) property arrangements | [3.18](../phase-3-project-file.md#3-18) project IDs |
| 3 | [1.2](../phase-1-speed.md#1-2) tracked changes (after 2.4 A2) | [2.7](../phase-2-object-model.md#2-7) format language (plan first, several pull requests) | [3.17](../phase-3-project-file.md#3-17) backups and integrity |
| 4 | [1.3](../phase-1-speed.md#1-3) analysis on worker threads | [2.2](../phase-2-object-model.md#2-2) structure identifiers as aspects | [3.4](../phase-3-project-file.md#3-4) one file per library item (after 3.1 PR 8) |
| 5 | [1.6](../phase-1-speed.md#1-6) WASM threads | [2.15](../phase-2-object-model.md#2-15) manual order | [3.13](../phase-3-project-file.md#3-13) content hashes |
| 6 | [2.12](../phase-2-object-model.md#2-12) plugin extension points | [2.10](../phase-2-object-model.md#2-10) forward-only versions | [3.6](../phase-3-project-file.md#3-6) standards |
| 7 | [2.16](../phase-2-object-model.md#2-16), [2.17](../phase-2-object-model.md#2-17) main functions, merged devices | [3.23](../phase-3-project-file.md#3-23) settings levels | [3.7](../phase-3-project-file.md#3-7) structured item numbers |
| 8 | [2.11](../phase-2-object-model.md#2-11) results cache (needs 3.1) | [3.11](../phase-3-project-file.md#3-11) system dictionary (needs 3.4) | [3.10](../phase-3-project-file.md#3-10) parts as files |
| 9 | [2.13](../phase-2-object-model.md#2-13), [2.44](../phase-2-object-model.md#2-44) WASM plugins, API surface | | [3.3](../phase-3-project-file.md#3-3) pages on demand, [3.14](../phase-3-project-file.md#3-14) storage speed |
| 10 | | | [1.7](../phase-1-speed.md#1-7) server lock, [1.4](../phase-1-speed.md#1-4) retained GPU scene |
| After 2.3 | | | [3.5](../phase-3-project-file.md#3-5), [3.8](../phase-3-project-file.md#3-8), [3.9](../phase-3-project-file.md#3-9), [3.12](../phase-3-project-file.md#3-12), [3.15](../phase-3-project-file.md#3-15), [3.19](../phase-3-project-file.md#3-19), [3.21](../phase-3-project-file.md#3-21), [3.22](../phase-3-project-file.md#3-22), [3.16](../phase-3-project-file.md#3-16) |
| After the spine | 2.19, 2.43, 2.20, 2.41, 2.34, 2.25, 2.33, 2.31, 2.40, then 2.21, 2.29, 2.30 | 2.36, 2.38, 2.35, 2.32, 2.37, 2.22, 2.23 (needs D-AG05), 3.20 | 2.26, 2.27, 2.28, 2.39, then 2.42 and 2.24 with lane B |

Lane D keeps 2.45 and 2.46 only. When phases 2 and 3 are merged, the lanes split
[phase 4](../phase-4-parity/README.md) by area file: lane A 03 to 10 and 25, lane B 11 to 15, 22 and 28, lane C 01,
02, 16 to 21, 23, 24, 26 and 27; phases 5 and 6 are split when phase 4 is half done. A lane that reaches the end of
its column takes the first free row of another column and says so on that lane's last pull request.

## Storage direction (2026-12-02, decision [0.17](../decisions.md#d-0-17))

- **Both are stores** ([ADR 0014](../../adr/0014-store-capabilities.md)): SQLite (`project.oecdb`) is the default and
  the working format; JSON (`.oec`, `.oecp`, split files) stays a writable store with fewer capabilities.
- Features that need a database are built in SQL in `openecraft-store-sqlite`, behind `ProjectStore`, and declared
  as capabilities; do not build them a second time over the JSON files.
- The project folder moves onto `project.oecdb` (3.1 PR 10); the journal for JSON saves is item 3.24.
- Keep SQL portable (SQLite and Postgres) and keep `rusqlite` out of `openecraft-core`.

## Upstream sync (2026-12-02, owner: lane A)

The fork's `master` now equals upstream `nilres/OpenECraft` master (`701aa58c`, fast-forwarded after all three gates
passed). `arch/next` lacks 19 upstream feature commits since `fe9b5020` (30 November), about 23,500 lines. Lane A
owns merging them, because most conflicts are in its code.

- **How:** one merge train between trains, in its own worktree: `git merge origin/master` into `origin/arch/next`,
  resolve, run the three gates, push. Announce it on the train pull request first; lanes B, C and D merge nothing into
  `arch/next` while it runs.
- **Conflicts** (trial merge on 2026-12-02 before train 11, 46 files): `history.rs` (6 hunks), `conventions/tests.rs`,
  `reports.rs`, `pdf.rs`, `index.rs`, `ops.rs`, `netlist.rs`, `structure.rs`, `model.rs`, `archive.rs`, `cli/src/session.rs`,
  `cli/src/tools/*`, `builtin/pages.rs`, `builtin/drawing.rs`, `pane_windows.rs`, `ribbon.rs`, editor `app/*`,
  `docs/plugins.md` in four languages, `docs/architecture.md`, `Cargo.toml`, `CHANGELOG.md` (rule 4).
- **Resolve toward the target architecture, not toward upstream:** writes go through `Session::edit` and operations,
  history stays the engine's, storage goes through `ProjectStore`, reads of checks and reports through queries.
  Upstream's new direct writes raise `legacy_writes.txt` (and `reads_everything.txt`) only with a commit that names
  them; the 2.3 PR of their area converts them. Upstream features stay working: their tests pass unchanged.
- **Roadmap overlaps to record after the merge** (lane A notes them in its lane file, the owners adjust their items):
  upstream #352 (IEC 81346 letter codes, aspects, levels, types) covers part of 2.2, lane B;
  #360 (macros from the command line and MCP) and #376 add commands that 2.3 PR 7 to N convert, lane A;
  #337 (AI assistant in the editor, the open project over MCP) touches 3.21 and the automation items, lane C checks.
- **From now on:** after each upstream release or about weekly, the maintainer fast-forwards `master`, and lane A
  merges it into `arch/next` in its next train, so the gap stays small.

## Rules every lane follows

1. **Claim before building.** Open a draft pull request into `arch/next` titled `[A|B|C] <item>: <title>` with a
   `wip:` commit, before any agent starts. Check the open pull requests first (`gh pr list --repo
   Wildness7471/OpenECraft --state open`): an item with an open pull request belongs to that lane. Never build an
   item another lane owns; ask on its pull request instead.
2. **One pull request per item**, built with [../tools/phase-items.js](../tools/phase-items.js) (Workflow tool;
   args `[{key, branch, item, spec}]`): Sonnet build in an agent-owned worktree, independent review, Sonnet fix,
   pull request.
3. **Each lane merges its own pull requests** with a merge train (one agent in its own worktree): `git merge --no-ff`
   the reviewed branches onto `origin/arch/next`, resolve, run the three gates of AGENTS.md, then
   `git push origin HEAD:arch/next`. Fast-forward only. If the push is refused, another lane merged first: fetch,
   merge the new `arch/next`, run the gates again, push again. Never force-push.
4. **Conflicts:** `CHANGELOG.md` keeps both entries; catalog `.tsv` files take both lines and run
   `cargo run -p openecraft-i18n --example tidy`; `[workspace] members` keeps both.
5. **Write guard (2.3 PR 3):** new direct writes to the project fail the ratchet
   `openecraft/src/conventions/legacy_writes.txt`. Route new writes through `Session::edit`; raise a count only
   with a commit that says why.
6. **Update your lane file** on `docs/architecture-first` after each claim and each merge (small commit, pull with
   `--ff-only` first). Only edit your own lane file; shared notes go in this README by a separate commit.
7. Commit as `240749296+jarrett-meyer@users.noreply.github.com`. Never post on the upstream `nilres/OpenECraft`.

## Machine notes

- Set `CARGO_INCREMENTAL=0` and delete `target/` after a push; parallel builds filled the disk twice.
- Known warnings (not new): `epr/convert.rs:1286`, `app/harness_ui.rs:254` and `:260`. Known flaky on Windows:
  `credentials::windows::tests::all_store_operations_wait_for_the_same_target_lock` (rerun alone).
- The `openecraft-canvas` panel 3D tests take tens of minutes on a loaded machine; let them finish.
- Windows: if git says "dubious ownership" (Entra ID migration), take ownership of the repository folder
  (`takeown /F <repo> /R /D Y`); do not add a `safe.directory` exception. If Smart App Control blocks cargo build
  scripts, it has to be switched off.
- CI on the fork: macOS runners never start; the gate is the Linux, Windows and web jobs.

## Questions waiting for the maintainer

Asked one at a time, each with an explanation, a recommendation and what EPLAN does:

1. The 14 rows marked as left out of the roadmap (groups A to D; EEC formats; EEC diagram editor).
2. [D-AG05](../decisions.md#d-ag05): how the content of a switched-off project option is kept.
3. [0.12](../decisions.md#d-0-12): review of the content of the generated benchmark projects.
4. Confirm the provisional defaults [P-1 to P-7](../decisions.md#provisional-defaults).
5. Whether to merge PR #2 (`docs/architecture-first` into `docs/roadmap`).
6. The limits of the 5,000-page benchmark, which were extrapolated, not measured.
