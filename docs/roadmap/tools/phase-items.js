export const meta = {
  name: 'phase-items-isolated',
  description: 'Implement roadmap items on arch/next in agent-owned worktrees: build, review, fix, PR',
  phases: [
    { title: 'Build', detail: 'own worktree per item, implement with tests, push branch', model: 'sonnet' },
    { title: 'Review', detail: 'independent review of each pushed branch' },
    { title: 'Fix', detail: 'apply findings, push, open PR', model: 'sonnet' },
  ],
}

const ITEMS = args

const COMMON = (it) => `You are implementing one roadmap item in the Rust workspace OpenECraft (an EPLAN-style electrical CAE editor). Follow AGENTS.md strictly (tests in separate tests.rs files, translations in all four required languages via the catalog and the tidy example, glyph rule, plugin/registry rules, editor commands need a place in the ribbon, no plain string literals in widgets, cfg(target_arch) only in openecraft-ui io.rs and main.rs, CHANGELOG.md entry for user-visible changes). Other agents work on other items in parallel on sibling branches; keep the change focused.

You run in your own git worktree (your current directory). Work only there; never write into other worktrees. Write files with the Write/Edit tools.

The item: ${it.spec}

Before designing, check whether upstream already built part of it (grep the code, \`git log --oneline -i --grep\`). Architecture context: \`git show origin/docs/architecture-first:docs/architecture/README.md\` and the plans in \`git show origin/docs/architecture-first:docs/roadmap/plans/\`. Do not implement later roadmap items; make the smallest complete change. If the item is already done, write tests proving the done-when and say so. If the item is too large for one PR, do a complete first slice and list the rest in your report.

Build hygiene (disk is shared by parallel builds): set CARGO_INCREMENTAL=0 for cargo commands.
Gates (run them, do not skip): cargo test --workspace; cargo clippy --workspace --all-targets; cargo clippy -p openecraft -p openecraft-parts-manager -p openecraft-website --target wasm32-unknown-unknown. No new warnings (3 known pre-existing ones: epr/convert.rs:1286, app/harness_ui.rs:254/260).
Commits: small logical commits, imperative summary, short body, ending with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>".`

const BUILD = (it) => `${COMMON(it)}

Setup first: git fetch -q origin && (git checkout -B work/${it.key} origin/${it.branch} || git checkout -B work/${it.key} origin/arch/next)
If origin/${it.branch} existed, it holds a "wip:" commit of an earlier build agent that stopped before finishing: read it (git show HEAD), keep what is right, finish it, and merge origin/arch/next if it moved.
Implement with tests, run the gates, commit, then push: git push origin HEAD:${it.branch}
Return: branch, design summary, files changed, exact gate results, anything not done.`

const REVIEW = (it, built) => `Review a change for roadmap item ${it.item} of OpenECraft. Implementer's report:
---
${built}
---
Run \`git fetch -q origin\` then read \`git diff origin/arch/next...origin/${it.branch}\` (read-only; do NOT edit files). Read AGENTS.md.
Check: real bugs and edge cases, data loss, old project files still loading, whether the done-when is truly met (${it.spec}), AGENTS.md rules (test layout, 4-language catalog sorted, glyphs, plugin/registry and ribbon rules, cfg confinement, CHANGELOG), needless complexity. Report only real problems with file:line, what is wrong and the fix; or "no findings".`

const FIX = (it, review) => `${COMMON(it)}

Setup first: git fetch -q origin && git checkout -B fix/${it.key} origin/${it.branch}
A reviewer reported:
---
${review}
---
Fix every real finding (skip ones you verify are wrong, say why). Then merge the latest origin/arch/next (git merge origin/arch/next; CHANGELOG conflicts keep both entries; catalog .tsv conflicts take both lines and run \`cargo run -p openecraft-i18n --example tidy\`). Run the gates. Commit, then:
  git push origin HEAD:${it.branch}
  gh pr create --repo Wildness7471/OpenECraft --base arch/next --head ${it.branch} --title "<imperative title>" --body "<what changed and why in plain words; roadmap item ${it.item} and its done-when; tests run and results; what is not done>\n\n🤖 Generated with [Claude Code](https://claude.com/claude-code)"
Finally delete ./target (build output only) to free disk.
Return: PR URL, final gate results, findings fixed and skipped, what is not done.`

return await pipeline(
  ITEMS,
  (it) => agent(BUILD(it), { label: `build:${it.key}`, phase: 'Build', model: 'sonnet', isolation: 'worktree' }),
  (built, it) => agent(REVIEW(it, built), { label: `review:${it.key}`, phase: 'Review' }).then(r => ({ built, review: r })),
  (prev, it) => agent(FIX(it, prev.review), { label: `fix:${it.key}`, phase: 'Fix', model: 'sonnet', isolation: 'worktree' }).then(f => ({ item: it.item, review: prev.review, fix: f })),
)