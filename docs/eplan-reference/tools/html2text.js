// Turn the cached EPLAN help HTML into plain text, one .txt per page, plus links.tsv of the eplan.help links found.
// Usage: node html2text.js <cache-dir>
const fs = require('fs'), path = require('path');
const cache = process.argv[2];
const htmlDir = path.join(cache, 'html'), txtDir = path.join(cache, 'text');
fs.mkdirSync(txtDir, { recursive: true });
const index = fs.readFileSync(path.join(cache, 'index.tsv'), 'utf8').split(/\r?\n/).slice(1).filter(Boolean)
  .map(l => l.split('\t')).filter(c => c[1] === '200');
const ent = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ', ndash: '-', mdash: '-', rsquo: "'", lsquo: "'", rdquo: '"', ldquo: '"', hellip: '...', times: 'x', deg: '°', micro: 'µ', copy: '(c)', reg: '(R)', trade: '(TM)' };
const decode = s => s.replace(/&#x([0-9a-f]+);/gi, (_, h) => String.fromCodePoint(parseInt(h, 16)))
  .replace(/&#(\d+);/g, (_, d) => String.fromCodePoint(+d)).replace(/&([a-z]+);/gi, (m, n) => ent[n.toLowerCase()] ?? m);
// Content start markers: MadCap topic body, Innovasys API topic, generic main.
const starts = [/<div[^>]*data-mc-content-body="True"[^>]*>/i, /<div[^>]*id="i-content"[^>]*>/i, /<div[^>]*class="[^"]*topic-content[^"]*"[^>]*>/i, /<main[^>]*>/i, /<body[^>]*>/i];
const ends = [/<div[^>]*class="[^"]*(footer|legal)[^"]*"/i, /<footer/i, /<\/body>/i];
const links = ['from\tto'];
let n = 0, chars = 0;
for (const [url, , , file] of index) {
  const p = path.join(htmlDir, file);
  if (!fs.existsSync(p)) continue;
  let h = fs.readFileSync(p, 'utf8');
  const title = decode(((h.match(/<title>([\s\S]*?)<\/title>/i) || [])[1] || '').trim());
  for (const re of starts) { const m = h.match(re); if (m) { h = h.slice(m.index + m[0].length); break; } }
  for (const re of ends) { const m = h.match(re); if (m && m.index > 200) { h = h.slice(0, m.index); break; } }
  for (const m of h.matchAll(/<a\s[^>]*href="([^"#]+)[^"]*"/gi)) {
    try { const u = new URL(decode(m[1]), url).href; if (u.includes('eplan.help')) links.push(url + '\t' + u.split('#')[0]); } catch {}
  }
  h = h.replace(/<(script|style|noscript)[\s\S]*?<\/\1>/gi, '').replace(/\s+/g, ' ')
    .replace(/<br\s*\/?>/gi, '\n').replace(/<li[^>]*>/gi, '\n- ').replace(/<\/(td|th)>/gi, ' | ')
    .replace(/<img[^>]*alt="([^"]*)"[^>]*>/gi, ' [image: $1] ')
    .replace(/<\/(p|div|h[1-6]|tr|li|table|ul|ol|pre|blockquote|dt|dd)>/gi, '\n')
    .replace(/<h([1-6])[^>]*>/gi, (_, l) => '\n' + '#'.repeat(+l) + ' ')
    .replace(/<[^>]+>/g, '');
  const text = decode(h).replace(/[ \t ]+/g, ' ').replace(/ *\n */g, '\n').replace(/\n{3,}/g, '\n\n').trim();
  fs.writeFileSync(path.join(txtDir, file.replace(/\.html?$/i, '') + '.txt'), 'URL: ' + url + '\nTITLE: ' + title + '\n\n' + text + '\n');
  n++; chars += text.length;
}
fs.writeFileSync(path.join(cache, 'links.tsv'), [...new Set(links)].join('\n') + '\n');
console.log(`${n} pages, ${chars} characters of text, ${links.length - 1} links`);
