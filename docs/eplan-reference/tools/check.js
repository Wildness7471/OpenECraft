// Checks of the EPLAN reference against its inventory and the cached page text.
// Usage: node check.js <reference-dir> <cache-dir> [area-prefix ...]   (prefixes such as 08 limit the per-row checks)
// Writes <cache-dir>/check-report.md and prints a summary.
const fs = require('fs'), path = require('path');
const [ref, cache, ...only] = process.argv.slice(2);
const inv = path.join(ref, 'inventory');
const MARKS = ['☐', '◐', '☑', '≠', '✗', '?'];
const BS = String.fromCharCode(92);
const out = [];
const say = s => out.push(s);

// --- cached text by URL
const textOf = {};
const idx = path.join(cache, 'index.tsv');
if (fs.existsSync(idx)) for (const l of fs.readFileSync(idx, 'utf8').split(/\r?\n/).slice(1)) {
  const c = l.split('\t'); if (c[1] !== '200') continue;
  const t = path.join(cache, 'text', c[3].replace(/\.html?$/i, '') + '.txt');
  if (fs.existsSync(t)) textOf[c[0]] = t;
}
const norm = u => u.split('#')[0].trim();
const words = s => s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim().split(' ').filter(Boolean);

// --- rows
const files = fs.readdirSync(ref).filter(f => /^\d.*\.md$/.test(f)).sort();
const rows = []; const ids = {};
for (const f of files) {
  const num = f.match(/^(\d+)/)[1];
  fs.readFileSync(path.join(ref, f), 'utf8').split(/\r?\n/).forEach((l, i) => {
    if (!/^\| E-/.test(l)) return;
    const cells = l.split(BS + '|').join('\u0001').split('|').slice(1, -1).map(c => c.split('\u0001').join('|').trim());
    const id = cells[0];
    rows.push({ f, line: i + 1, id, cells, num });
    (ids[id] = ids[id] || []).push(f + ':' + (i + 1));
  });
}
say('# Check report\n');
// --- format
const fmt = [];
for (const r of rows) {
  if (r.cells.length !== 7) fmt.push(`${r.f}:${r.line} ${r.id}: ${r.cells.length} cells`);
  else if (!MARKS.includes(r.cells[4])) fmt.push(`${r.f}:${r.line} ${r.id}: status "${r.cells[4].slice(0, 20)}"`);
  if (!r.id.startsWith('E-' + r.num + '-')) fmt.push(`${r.f}:${r.line} ${r.id}: ID of another file`);
  if (!/\]\(https?:/.test(r.cells[3] || '') && !/inventory title only/.test(r.cells[3] || '')) fmt.push(`${r.f}:${r.line} ${r.id}: no source link`);
}
for (const [id, at] of Object.entries(ids)) if (at.length > 1) fmt.push(`${id}: duplicate at ${at.join(', ')}`);
say(`## Format: ${fmt.length} problems\n`); fmt.forEach(x => say('- ' + x)); say('');

// --- coverage
const invUrls = new Set();
for (const f of fs.readdirSync(inv).filter(f => f.endsWith('.tsv') && !f.endsWith('.coverage.tsv')))
  for (const m of fs.readFileSync(path.join(inv, f), 'utf8').matchAll(/https:\/\/www\.eplan\.help[^\t\s]*/g)) invUrls.add(norm(m[0]));
const cov = {}; const rowIds = new Set(rows.map(r => r.id)); const badRef = [];
for (const f of fs.readdirSync(inv).filter(f => f.endsWith('.coverage.tsv')))
  for (const l of fs.readFileSync(path.join(inv, f), 'utf8').split(/\r?\n/).slice(1)) {
    if (!l.trim()) continue; const [u, v = ''] = l.split('\t'); const val = v.trim();
    const key = norm(u); (cov[key] = cov[key] || []).push(val);
    if (!/^(nav|skipped|read|excluded)\b/.test(val)) for (const id of val.split(/[,\s]+/).filter(Boolean)) if (!rowIds.has(id)) badRef.push(`${f}: ${id}`);
    else for (const id of (val.match(/E-\d+[a-z]?-\d+/g) || [])) if (!rowIds.has(id)) badRef.push(`${f}: ${id}`);
  }
const missing = [...invUrls].filter(u => !cov[u]);
const skipped = Object.entries(cov).filter(([, v]) => v.every(x => x === 'skipped')).map(([u]) => u);
say(`## Coverage\n\n- Inventory URLs: ${invUrls.size}\n- In no coverage map: ${missing.length}\n- Only \`skipped\`: ${skipped.length}\n- Coverage entries citing an unknown row ID: ${badRef.length}\n- Inventory URLs with cached text: ${[...invUrls].filter(u => textOf[u]).length}\n`);
fs.writeFileSync(path.join(cache, 'missing-coverage.txt'), missing.join('\n') + '\n');
fs.writeFileSync(path.join(cache, 'skipped.txt'), skipped.join('\n') + '\n');
badRef.slice(0, 50).forEach(x => say('- bad ref ' + x)); say('');

// --- links outside the inventory, found in cached pages
const lf = path.join(cache, 'links.tsv');
if (fs.existsSync(lf)) {
  const extra = new Set();
  for (const l of fs.readFileSync(lf, 'utf8').split(/\r?\n/).slice(1)) { const t = norm(l.split('\t')[1] || ''); if (/\.html?$/i.test(t) && !invUrls.has(t)) extra.add(t); }
  fs.writeFileSync(path.join(cache, 'links-outside-inventory.txt'), [...extra].sort().join('\n') + '\n');
  say(`## Linked pages outside the inventory: ${extra.size} (links-outside-inventory.txt)\n`);
}

// --- per row: copy check (8 shared words) and fact check (specifics on the cited pages)
const sel = rows.filter(r => !only.length || only.some(p => r.f.startsWith(p)));
const copy = [], fact = [], nocache = new Set(); const pageWords = {};
const getText = u => { if (!textOf[u]) return null; if (!pageWords[u]) pageWords[u] = fs.readFileSync(textOf[u], 'utf8'); return pageWords[u]; };
for (const r of sel) {
  if (r.cells.length !== 7) continue;
  const urls = [...(r.cells[3].matchAll(/\]\((https?:[^()\s]*(?:\([^()\s]*\)[^()\s]*)*)\)/g))].map(m => norm(m[1]));
  const texts = urls.map(u => { const t = getText(u); if (t === null) nocache.add(u); return t; }).filter(Boolean);
  if (!texts.length) continue;
  const src = texts.join('\n');
  const srcW = words(src); const grams = new Set();
  for (let i = 0; i + 8 <= srcW.length; i++) grams.add(srcW.slice(i, i + 8).join(' '));
  const noLinks = s => s.replace(/\]\((?:[^()\s]*(?:\([^()\s]*\)[^()\s]*)*)\)/g, ']').replace(/https?:\/\/\S+/g, '');
  const mine = words(noLinks(r.cells[1] + ' ' + r.cells[2]));
  const hits = [];
  for (let i = 0; i + 8 <= mine.length; i++) { const g = mine.slice(i, i + 8).join(' '); if (grams.has(g)) hits.push(g); }
  if (hits.length) copy.push(`${r.f}:${r.line} ${r.id}: "${hits[0]}"${hits.length > 1 ? ` (+${hits.length - 1})` : ''}`);
  const how = noLinks(r.cells[2]).replace(/E-\d+[a-z]?-\d+/g, "");
  const specifics = new Set([...how.matchAll(/`([^`]+)`/g)].map(m => m[1]).concat(how.match(/\b\d{3,}\b/g) || []).concat(how.match(/\b[A-Z][a-z0-9]+(?:[A-Z][a-z0-9]+)+\b/g) || []).concat(how.match(/\b[A-Z0-9]+_[A-Z0-9_]+\b/g) || []));
  const srcFlat = src.replace(/\s+/g, ' ');
  const absent = [...specifics].filter(s => s.length > 2 && !srcFlat.includes(s));
  if (absent.length) fact.push(`${r.f}:${r.line} ${r.id}: not on cited pages: ${absent.slice(0, 6).join(', ')}${absent.length > 6 ? ' ...' : ''}`);
}
say(`## Copy check: ${copy.length} rows share 8 or more words in a row with a cited page\n`); copy.forEach(x => say('- ' + x)); say('');
say(`## Fact check: ${fact.length} rows with specifics not found on their cited pages\n`); fact.forEach(x => say('- ' + x)); say('');
say(`## Cited pages without cached text: ${nocache.size}\n`); [...nocache].slice(0, 100).forEach(x => say('- ' + x));
fs.writeFileSync(path.join(cache, 'check-report.md'), out.join('\n') + '\n');
console.log(`rows ${rows.length} | format ${fmt.length} | inventory ${invUrls.size} | no coverage ${missing.length} | skipped ${skipped.length} | copy ${copy.length} | fact ${fact.length} | uncached cited ${nocache.size}`);
