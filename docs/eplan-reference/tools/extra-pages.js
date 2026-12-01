// Help pages linked from cached pages but missing from the inventory (API member pages excluded).
// Assigns each to the area that holds most inventory pages with the same file-name prefix (text before the first "_").
// Usage: node extra-pages.js <reference-dir> <cache-dir>  -> writes <cache-dir>/extra-urls.txt and <reference>/inventory/extra-pages.tsv
const fs = require('fs'), path = require('path');
const [ref, cache] = process.argv.slice(2);
const inv = path.join(ref, 'inventory');
const canon = u => u.replace(/\/en-US\//, '/en-us/').split('#')[0];
const have = new Set(); const prefixArea = {};
const vote = (u, a) => { const f = u.split('/').pop().toLowerCase(); const tree = u.split('/Content/')[1].split('/')[0]; const k = tree + ':' + f.split('_')[0]; (prefixArea[k] = prefixArea[k] || {}); prefixArea[k][a] = (prefixArea[k][a] || 0) + 1; };
const trees = { 'help-harness': '27-harness-cable-prod', 'help-cable': '27-harness-cable-prod', 'help-eecpro': '28-engineering-configuration', 'help-spc': '26-manufacturing',
  'help-edp-cloud': '13-parts', 'help-cloud': '20-collaboration', 'help-eview': '20-collaboration', 'help-ebuild': '20-collaboration', 'help-estock': '20-collaboration', 'help-datamanagementcs': '20-collaboration' };
for (const f of fs.readdirSync(inv).filter(f => f.endsWith('.tsv') && !f.includes('coverage'))) {
  const a = /^\d\d-/.test(f) ? f.replace('.tsv', '') : trees[f.replace('.tsv', '')];
  for (const m of fs.readFileSync(path.join(inv, f), 'utf8').matchAll(/https:\/\/www\.eplan\.help[^\t\s]*/g)) { const u = canon(m[0]); have.add(u.toLowerCase()); if (a && /\/htm\//.test(u)) vote(u, a); }
}
const extra = new Map();
for (const l of fs.readFileSync(path.join(cache, 'links.tsv'), 'utf8').split(/\r?\n/).slice(1)) {
  const [from, to] = l.split('\t'); if (!to) continue; const u = canon(to);
  if (!/\/en-us\/Infoportal\/Content\//.test(u) || !/\/2027\/Content\/htm\/[^/]+\.htm$|\/Cloud\/Content\/htm\/[^/]+\.htm$/.test(u)) continue;
  if (have.has(u.toLowerCase()) || extra.has(u.toLowerCase())) continue;
  const f = u.split('/').pop().toLowerCase(); const tree = u.split('/Content/')[1].split('/')[0]; const v = prefixArea[tree + ':' + f.split('_')[0]] || {};
  const area = Object.entries(v).sort((a, b) => b[1] - a[1])[0]?.[0] || 'unassigned';
  extra.set(u.toLowerCase(), [area, u, from]);
}
const rows = [...extra.values()].sort();
fs.writeFileSync(path.join(cache, 'extra-urls.txt'), rows.map(r => r[1]).join('\n') + '\n');
fs.writeFileSync(path.join(inv, 'extra-pages.tsv'), 'area\turl\tlinked from\n' + rows.map(r => r.join('\t')).join('\n') + '\n');
const by = {}; rows.forEach(r => by[r[0]] = (by[r[0]] || 0) + 1);
console.log(rows.length, JSON.stringify(by));
