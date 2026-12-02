# Progress: three lanes

The roadmap is built on three computers at once, each running one **lane**. They coordinate only through the fork
`Wildness7471/OpenECraft`: branch `arch/next` (the code), draft pull requests (claims) and the lane files in this
folder on branch `docs/architecture-first` (state and notes). The maintainer approved code pull requests and merges
into `arch/next` and asked to continue as if the target architecture were approved.

| Lane | File | Owns | When blocked, takes |
| --- | --- | --- | --- |
| A | [lane-a.md](lane-a.md) | [2.3](../plans/2-3-operations.md) PR 4 to last, then [2.4](../plans/2-4-incremental-queries.md) A2 to C3; [2.45](../phase-2-object-model.md#2-45) (split of `openecraft-core`) and [2.46](../phase-2-object-model.md#2-46) (panes without `&mut App`), taken over from lane D | Phase-2 items on queries, the navigator and commands |
| B | [lane-b.md](lane-b.md) | [2.6](../plans/2-6-schema-registry.md) PR 5 to 9 | Phase-2 items on properties and units |
| C | [lane-c.md](lane-c.md) | [3.1](../plans/3-1-project-folder-store.md) PR 6 to 9, then 1.18 and the 1.21 follow-ups | Phase-3 items on files and sharing, phase-1 leftovers |

Lane D was retired on 2026-12-02 (there are three computers); its file [lane-d.md](lane-d.md) keeps its history.

The history before the lanes (PRs #3 to #39) is in [../progress.md](../progress.md).

## Read first: changes of 2026-12-02

Every lane rereads this README now and acts on its part before its next claim or train:

0. **New, do this first: one train for all lanes** ([coordination](#coordination-git-lanes)). No lane runs its own
   train or pushes `arch/next` any more.
   - **Remove `target-dir` from `~/.cargo/config.toml`.** A target folder shared by worktrees builds the **wrong
     code**: cargo names a workspace crate alike in every worktree and compares only times. Measured 2026-12-02 with
     cargo 1.100: worktree b ran the code of worktree a, without an error. A "passed" of a build in a shared folder
     may be of other code; the next full train run settles it.
   - Let a running train or build finish, then set up the computer:
     `git fetch && git show origin/docs/architecture-first:docs/roadmap/tools/lanes.py > lanes.py && python lanes.py setup A`
     (the own lane letter), delete that `lanes.py`, and leave `git lanes watch` running in a terminal.
1. **Once per machine** (before the next build):
   - `cargo install cargo-nextest --locked`.
   - Keep build caches: do not set `CARGO_INCREMENTAL=0`; build with `git lanes cargo …`. In the user cargo config
     (`~/.cargo/config.toml`) set `sccache` and `rust-lld.exe` where available ([Machine notes](#machine-notes)).
   - Pull `docs/architecture-first` and `arch/next`: `arch/next` now has `[profile.dev] debug = "line-tables-only"`,
     the nextest profile `quick` (`.config/nextest.toml`) and `changelog.d/` (#80).
2. **How items are built** ([rules 2 to 4](#rules-every-lane-follows), [fast loop](#fast-loop-and-full-gates-2026-12-02)):
   the workflow takes `size`, reviews with Opus, merges S items in one Opus round; trains take every ready pull
   request and run the full gates once; user-visible changes add `changelog.d/<key>.md`, not `CHANGELOG.md` lines.
3. **Lane A:** owns 2.45 and 2.46 (lane D retired) and the [upstream sync](#upstream-sync-2026-12-02-owner-lane-a),
   queued with `git lanes ready` like every other branch.
4. **Lane C:** next item is 3.1 PR 11 (item 3.24), the project folder back on its JSON files
   ([storage direction](#storage-direction-2026-12-02-decision-018)); 3.25 (readable split files) and 3.26 (operation
   journal) follow 3.2.
5. **Lane B:** after the upstream sync, check 2.2 against upstream #352 (IEC 81346) before building it.
6. **All testing is local:** GitHub Actions stays off on the fork (its free minutes always ran out). The local full
   gates of the train are the gate of `arch/next`; never wait for or assume a CI run.
7. **Before anything goes upstream:** the [release checklist](#release-to-upstream-back-to-full-checks) puts every
   check back to the full bar.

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
| 1 | [2.18](../phase-2-object-model.md#2-18) batches | [2.14](../phase-2-object-model.md#2-14) overrides per property | [3.1 PR 11](../plans/3-1-project-folder-store.md) / [3.24](../phase-3-project-file.md#3-24) the project folder back on its JSON files, then [3.2](../phase-3-project-file.md#3-2) prove the done-when: one test suite over every store, then [3.25](../phase-3-project-file.md#3-25) readable split files |
| 2 | [2.5](../phase-2-object-model.md#2-5) jobs API | [2.8](../phase-2-object-model.md#2-8) property arrangements | [3.18](../phase-3-project-file.md#3-18) project IDs |
| 3 | [1.2](../phase-1-speed.md#1-2) tracked changes (after 2.4 A2) | [2.7](../phase-2-object-model.md#2-7) format language (plan first, several pull requests) | [3.17](../phase-3-project-file.md#3-17) backups and integrity |
| 4 | [1.3](../phase-1-speed.md#1-3) analysis on worker threads | [2.2](../phase-2-object-model.md#2-2) structure identifiers as aspects | [3.4](../phase-3-project-file.md#3-4) one file per library item (after 3.1 PR 8) |
| 5 | [1.6](../phase-1-speed.md#1-6) WASM threads | [2.15](../phase-2-object-model.md#2-15) manual order | [3.13](../phase-3-project-file.md#3-13) content hashes |
| 6 | [2.12](../phase-2-object-model.md#2-12) plugin extension points | [2.10](../phase-2-object-model.md#2-10) forward-only versions | [3.6](../phase-3-project-file.md#3-6) standards |
| 7 | [2.16](../phase-2-object-model.md#2-16), [2.17](../phase-2-object-model.md#2-17) main functions, merged devices | [3.23](../phase-3-project-file.md#3-23) settings levels | [3.7](../phase-3-project-file.md#3-7) structured item numbers |
| 8 | [2.11](../phase-2-object-model.md#2-11) results cache (needs 3.1) | [3.11](../phase-3-project-file.md#3-11) system dictionary (needs 3.4) | [3.10](../phase-3-project-file.md#3-10) parts as files |
| 9 | [2.13](../phase-2-object-model.md#2-13), [2.44](../phase-2-object-model.md#2-44) WASM plugins, API surface | | [3.3](../phase-3-project-file.md#3-3) pages on demand with [3.27](../phase-3-project-file.md#3-27) open cache, [3.14](../phase-3-project-file.md#3-14) storage speed |
| 10 | | | [1.7](../phase-1-speed.md#1-7) server lock, [1.4](../phase-1-speed.md#1-4) retained GPU scene |
| After 2.3 | | | [3.26](../phase-3-project-file.md#3-26), [3.5](../phase-3-project-file.md#3-5), [3.8](../phase-3-project-file.md#3-8), [3.9](../phase-3-project-file.md#3-9), [3.12](../phase-3-project-file.md#3-12), [3.15](../phase-3-project-file.md#3-15), [3.19](../phase-3-project-file.md#3-19), [3.21](../phase-3-project-file.md#3-21), [3.22](../phase-3-project-file.md#3-22), [3.16](../phase-3-project-file.md#3-16) |
| After the spine | 2.19, 2.43, 2.20, 2.41, 2.34, 2.25, 2.33, 2.31, 2.40, then 2.21, 2.29, 2.30 | 2.36, 2.38, 2.35, 2.32, 2.37, 2.22, 2.23 (needs D-AG05), 3.20 | 2.26, 2.27, 2.28, 2.39, then 2.42 and 2.24 with lane B |

Lane A merges the pull requests of 2.45 and 2.46 right after a train, never in the middle of one: they move files
every lane touches. When phases 2 and 3 are merged, the lanes split
[phase 4](../phase-4-parity/README.md) by area file: lane A 03 to 10 and 25, lane B 11 to 15, 22 and 28, lane C 01,
02, 16 to 21, 23, 24, 26 and 27; phases 5 and 6 are split when phase 4 is half done. A lane that reaches the end of
its column takes the first free row of another column and says so on that lane's last pull request.

## Storage direction (2026-12-02, decision [0.18](../decisions.md#d-0-18))

- **One store: JSON files** ([ADR 0015](../../adr/0015-json-project-store.md)), replacing decision 0.17 and
  [ADR 0014](../../adr/0014-store-capabilities.md). No SQLite project store and no store capabilities.
- The project folder goes back on its split files (3.1 PR 11, item 3.24); a `project.oecdb` folder converts on open.
  Build nothing new on `openecraft-store-sqlite`; it keeps only that conversion and is removed one release later.
- Database features are built on files: the operation journal (3.26), history segments (3.15), revisions as file
  hashes (3.19), the open cache (3.27) with pages on demand (3.3), the daily `.oecz` backup (3.17).
- Split files are readable diffs (3.25): records named by ObjectId, one object per line, merged by line and record.
- Shared sessions lock objects, not files or pages ([ADR 0016](../../adr/0016-object-locks.md), item 5.17).
- SQLite stays allowed only as a rebuildable index in `.cache/` (parts search, 3.10) and in the parts server.

## Upstream sync (2026-12-02, owner: lane A)

The fork's `master` now equals upstream `nilres/OpenECraft` master (`701aa58c`, fast-forwarded after all three gates
passed). `arch/next` lacks 19 upstream feature commits since `fe9b5020` (30 November), about 23,500 lines. Lane A
owns merging them, because most conflicts are in its code.

- **How:** one merge train between trains, in its own worktree: `git merge origin/master` into `origin/arch/next`,
  resolve, run the three gates, push. Since `git lanes`: queue the sync branch with `git lanes ready`; nobody pushes into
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
   args `[{key, branch, item, spec, size}]`): a Sonnet build in an agent-owned worktree, then an **Opus review**. M,
   L and XL items get a Sonnet fix after it; S items are reviewed and fixed by the same Opus agent, one round less.
   Opus reviews because a missed bug costs a train: every finding it catches saves a full gate run later.
3. **Queue, do not merge.** When a pull request is reviewed, fixed and no draft: `git lanes ready <branch>`. The
   strongest computer that is on merges the queued branches of **all** lanes in one train with one run of the full
   gates ([coordination](#coordination-git-lanes)). Nobody else pushes `arch/next`, also not for the upstream sync
   or file moves. Never force-push.
   A queued branch is frozen: a push to it sends it back. Leave its conflict events of Auto-fix alone; if a push is
   needed, run `git lanes ready` again after it.
4. **Conflicts:** a user-visible change adds a fragment `changelog.d/<branch-key>.md` (one or more `- **…**`
   bullets as in `CHANGELOG.md`) instead of editing `CHANGELOG.md`, so pull requests no longer conflict there;
   an older branch that edited `CHANGELOG.md` keeps both entries. Catalog `.tsv` files take both lines and run
   `cargo run -p openecraft-i18n --example tidy`; `[workspace] members` keeps both.
5. **Write guard (2.3 PR 3):** new direct writes to the project fail the ratchet
   `openecraft/src/conventions/legacy_writes.txt`. Route new writes through `Session::edit`; raise a count only
   with a commit that says why.
6. **Update your lane file** on `docs/architecture-first` after each claim and each merge (small commit, pull with
   `--ff-only` first). Only edit your own lane file; shared notes go in this README by a separate commit.
7. Commit as `240749296+jarrett-meyer@users.noreply.github.com`. Never post on the upstream `nilres/OpenECraft`.

## Coordination: `git lanes`

[../tools/lanes.py](../tools/lanes.py) (tests: `python docs/roadmap/tools/test_lanes.py`). Its state is one file on
branch `lane-coord`, changed by plain fast-forward pushes only, so two computers can never both win. The fork is
public: the state holds no computer names, paths or logs.

| Command | What it does |
| --- | --- |
| `git lanes watch` | Leave it running in a terminal on every computer. Gives a sign of life every 15 minutes and runs the trains while this is the strongest computer (memory first, then cores). When that one is off for 45 minutes, or out of memory or disk, the next strongest takes over |
| `git lanes ready <branch>` | Queues the branch at its present commit. Refuses a draft, a conflict with `arch/next`, and a branch that contains another pull request that is not queued |
| `git lanes wait <branch>` | Ends when the branch was merged or came back: run it in the background and go on with the next item |
| `git lanes status` | Who runs trains, the queue, what was merged and what came back with the reason |
| `git lanes cargo <args>` | **Every** build, test and clippy run of a lane, also by agents. Runs one build per 16 GB of memory at a time, the train's included, and keeps worktrees apart. Plain `cargo run` for a window that stays open |
| `git lanes update` | Takes the newest script |

A train merges the queue in order, keeps both sides of catalogs and `CHANGELOG.md`, runs `tidy`, then the full gates.
A failing test is run again alone (flaky); if it fails again, the train finds the branch by bisection with only that
check, sends it back and goes on with the others. Code that already passed is not tested again. If `arch/next` itself
fails, no branch is blamed and trains wait until it is fixed: that one fix is pushed by hand.

## Fast loop and full gates (2026-12-02)

Run every `cargo` line of this table as `git lanes cargo …`.

The three gates of AGENTS.md stay the bar for `arch/next`, but they run once per train, not after every edit:

| Step | Runs | Gates |
| --- | --- | --- |
| Build and fix agents, while working | after each change | `cargo nextest run --workspace -E 'rdeps(<changed crate>)'` (the changed crates and the crates that use them; build the whole workspace, since `-p` changes the dependency features and rebuilds them); `cargo clippy --workspace --all-targets` |
| Build and fix agents, before pushing | once | `cargo nextest run --workspace --profile quick` (all tests except the slow ones of `.config/nextest.toml`), both clippy lines |
| Merge train | once per train | the full gates: `cargo nextest run --workspace` (or `cargo test --workspace`) including the slow tests, both clippy lines |

A pull request whose quick run passed but whose train run fails goes back to its lane with the failing test.

## Machine notes

- **Keep build caches.** Do not set `CARGO_INCREMENTAL=0`. `git lanes cargo` keeps the builds in
  `~/openecraft-slots/<n>` (the train in `train`, or `git config openecraft.trainTarget <folder>`) and reuses the
  dependencies over worktrees; **never** set a shared `target-dir`. `target/` folders of finished worktrees and the old
  `C:/cargo-target` can go. A train needs 40 GB free. Where installed, use `sccache`
  (`[build] rustc-wrapper = "sccache"`). `arch/next` builds tests and debug programs with line tables only (`[profile.dev]`). Measured
  2026-12-02 on 4 cores: rebuilding the test binaries after an edit of `openecraft-core` takes 32 s instead of
  193 s, a cold build 767 s instead of 889 s, `target/` 14 GB instead of 22 GB.
- **Faster linking:** on Windows set `[target.x86_64-pc-windows-msvc] linker = "rust-lld.exe"` in the user cargo
  config; on Linux use `mold` (`-C link-arg=-fuse-ld=mold`). Machine settings, not committed.
- **nextest:** `cargo install cargo-nextest --locked` once per machine.
- Known warnings (not new): `epr/convert.rs:1286`, `app/harness_ui.rs:254` and `:260`. Known flaky on Windows:
  `credentials::windows::tests::all_store_operations_wait_for_the_same_target_lock` (rerun alone).
- The slow tests (over a minute each, measured 2026-12-02 on 4 cores: the canvas test binary takes 618 s, core 282 s)
  are listed in `.config/nextest.toml`; the quick profile skips them, the train runs them.
- Windows: if git says "dubious ownership" (Entra ID migration), take ownership of the repository folder
  (`takeown /F <repo> /R /D Y`); do not add a `safe.directory` exception. If Smart App Control blocks cargo build
  scripts, it has to be switched off.
- No CI on the fork: GitHub Actions is off by choice (the free minutes ran out every time). All gates run on the lane
  machines; a lane that can, runs the Linux gates in WSL from time to time, since the lanes run on Windows.

## Release to upstream: back to full checks

Everything above trades checks for speed inside the fork. Before anything goes to `nilres/OpenECraft` (a pull
request of a finished item, or `arch/next` as a whole), the release branch is put back to the full bar and must
pass all of it:

1. Merge the latest upstream `master`; resolve and keep upstream's features working.
2. `python changelog.d/assemble.py`: the fragments go into `CHANGELOG.md` under the unreleased version and are
   deleted; read the result as release notes.
3. A clean build: `cargo clean`, no shared target folder, no `sccache`, no linker overrides.
4. The three gates of AGENTS.md exactly as written (`cargo test --workspace`, not nextest, so nothing is filtered),
   run locally on Windows and on Linux (WSL or a Linux machine), plus `cargo bench -p openecraft-core --bench speed`.
5. macOS: run the gates on a Mac if one is available; otherwise say in the upstream pull request that macOS was not
   tested, so the maintainer's own checks cover it. Build the packages locally with the installer scripts
   (`docs/releasing.md`) for the platforms at hand.
6. An Opus review of the whole diff against upstream `master`, read by a person, with every finding fixed or
   answered.
7. `legacy_writes.txt` and `reads_everything.txt` reviewed: every count above upstream's is explained in the pull
   request.
8. Upstream's rules hold: AGENTS.md, the clean room pledge, translations in the four languages, docs in four
   languages, no fork-only tooling left in the diff that upstream did not ask for.

## Questions waiting for the maintainer

Asked one at a time, each with an explanation, a recommendation and what EPLAN does:

1. The 14 rows marked as left out of the roadmap (groups A to D; EEC formats; EEC diagram editor).
2. [D-AG05](../decisions.md#d-ag05): how the content of a switched-off project option is kept.
3. [0.12](../decisions.md#d-0-12): review of the content of the generated benchmark projects.
4. Confirm the provisional defaults [P-1 to P-7](../decisions.md#provisional-defaults).
5. Whether to merge PR #2 (`docs/architecture-first` into `docs/roadmap`).
6. The limits of the 5,000-page benchmark, which were extrapolated, not measured.
