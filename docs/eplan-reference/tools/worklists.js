// Build the work lists of the full pass: per area, every inventory URL with its title, kind and current coverage state,
// split into chunks of at most 150 pages in inventory order. Usage: node worklists.js <reference-dir> <work-dir>
const fs = require('fs'), path = require('path');
const [ref, work] = process.argv.slice(2);
const inv = path.join(ref, 'inventory');
const tsv = f => fs.readFileSync(path.join(inv, f), 'utf8').split(/\r?\n/).filter(Boolean).map(l => l.split('\t'));
const areas = {};
const add = (area, url, title, kind) => { if (!url || !/^https:/.test(url)) return; url = url.split('#')[0]; (areas[area] = areas[area] || new Map()); if (!areas[area].has(url)) areas[area].set(url, { title, kind }); };
const areaFiles = fs.readdirSync(inv).filter(f => /^\d\d-.*\.tsv$/.test(f) && !f.includes('coverage'));
for (const f of areaFiles) for (const [, title, url] of tsv(f).slice(1)) add(f.replace('.tsv', ''), url, title, 'help');
const areaName = n => areaFiles.map(f => f.replace('.tsv', '')).find(a => a.startsWith(n + '-')) || n;
const trees = { 'help-harness.tsv': '27-harness-cable-prod', 'help-cable.tsv': '27-harness-cable-prod', 'help-eecpro.tsv': '28-engineering-configuration',
  'help-spc.tsv': '26-manufacturing', 'help-edp-cloud.tsv': '13-parts', 'help-cloud.tsv': '20-collaboration', 'help-eview.tsv': '20-collaboration',
  'help-ebuild.tsv': '20-collaboration', 'help-estock.tsv': '20-collaboration', 'help-datamanagementcs.tsv': '20-collaboration' };
for (const [f, a] of Object.entries(trees)) for (const [, title, url] of tsv(f).slice(1)) add(a, url, title, 'help');
for (const [ns, kind, name, url, area] of tsv('api-2027.tsv').slice(1)) add(area === 'enumerations' ? '24-automation' : areaName(area.slice(0, 2)), url, ns + ' ' + name, 'api ' + kind);
for (const c of tsv('api-2027-other.tsv').slice(1)) { const url = c.find(x => /^https:/.test(x)); add(areaName((c[c.length - 1] || '27').slice(0, 2)), url, c.slice(0, 2).join(' '), 'api other'); }
for (const [name, , url, area] of tsv('actions-2027.tsv').slice(1)) add('24-automation', url, name, 'action (detail in ' + area + ')');
const news = { artikelverwaltung: '13', stammdaten: '13', artikelabgleich: '13', propanel: '16', preplanning: '18', einfuegezentrum: '04', projekte: '01', plattform: '01',
  rechteverwaltung: '01', einleitung: '23', verbindungsendebehandlung: '26', sps: '10', qvw: '07', makros: '12', filterschemata: '23', ebenen: '02', benutzeroberflaeche: '23', api: '24' };
for (const [, title, url] of tsv('news.tsv').slice(1)) { const k = ((url || '').match(/news_p_([a-z0-9]+)/) || [])[1]; add(areaName(news[k] || '23'), url, 'News 2027: ' + title, 'news'); }
// current coverage state
const state = {};
for (const f of fs.readdirSync(inv).filter(f => f.endsWith('.coverage.tsv')))
  for (const [u, v] of tsv(f).slice(1)) { if (!u) continue; const k = u.split('#')[0]; state[k] = state[k] && state[k] !== 'skipped' ? state[k] : (v || '').trim(); }
fs.mkdirSync(work, { recursive: true });
const summary = [];
for (const [a, m] of Object.entries(areas).sort()) {
  const d = path.join(work, a); fs.mkdirSync(d, { recursive: true });
  const list = [...m].map(([u, x]) => [u, x.title, x.kind, state[u] || 'none']);
  const chunks = Math.ceil(list.length / 150);
  for (let i = 0; i < chunks; i++) fs.writeFileSync(path.join(d, `chunk-${i + 1}.tsv`), 'url\ttitle\tkind\tcurrent\n' + list.slice(i * 150, (i + 1) * 150).map(r => r.join('\t')).join('\n') + '\n');
  const open = list.filter(r => r[3] === 'skipped' || r[3] === 'none').length;
  summary.push(`${a}\t${list.length}\t${chunks}\t${open}`);
}
fs.writeFileSync(path.join(work, 'summary.tsv'), 'area\turls\tchunks\topen\n' + summary.join('\n') + '\n');
console.log(summary.join('\n'));
