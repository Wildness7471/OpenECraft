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
