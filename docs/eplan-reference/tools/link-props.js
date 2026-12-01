// Link property numbers in the area files to their official pages, using the generated catalog (properties/).
// A number is linked when it is in the catalog, is not already part of a link or URL, and the 40 characters before
// it mention a property, an ID or '#'. Usage: node link-props.js <reference-dir> [file-prefix-to-skip ...]
const fs = require('fs'), path = require('path');
const [ref, ...skip] = process.argv.slice(2);
const url = {};
for (const f of fs.readdirSync(path.join(ref, 'properties')).filter(f => /^\d/.test(f)))
  for (const m of fs.readFileSync(path.join(ref, 'properties', f), 'utf8').matchAll(/^\| \[(\d+)\]\((https?:[^\s)]*(?:\([^\s)]*\)[^\s)]*)*)\)/gm)) url[m[1]] = m[2];
let total = 0;
for (const f of fs.readdirSync(ref).filter(f => /^\d.*\.md$/.test(f) && !skip.some(s => f.startsWith(s)))) {
  const p = path.join(ref, f); const src = fs.readFileSync(p, 'utf8'); let n = 0;
  const out = src.split('\n').map(line => {
    // protect existing links and bare URLs
    const keep = []; let l = line.replace(/\[[^\]]*\]\((?:[^()\s]*(?:\([^()\s]*\)[^()\s]*)*)\)|https?:\/\/\S+|`[^`]*`/g, m => { keep.push(m); return '\u0000' + (keep.length - 1) + '\u0000'; });
    l = l.replace(/\b(\d{4,5})\b/g, (m, num, off, s) => {
      if (!url[num]) return m;
      const before = s.slice(Math.max(0, off - 40), off);
      if (!/propert|\bIDs?\b|#|number/i.test(before) || /\u0000\d+$/.test(before)) return m;
      n++; return `[${num}](${url[num]})`;
    });
    return l.replace(/\u0000(\d+)\u0000/g, (_, i) => keep[+i]);
  }).join('\n');
  if (n) { fs.writeFileSync(p, out); console.log(f, n); total += n; }
}
console.log('linked', total);
