// Generate the API member reference and the property catalog of the EPLAN reference from the cached API pages.
// Only interface facts are taken: names, kinds, C# signatures, property numbers, display names, value types, links.
// No description text is copied. Usage: node gen-api.js <cache-dir> <reference-dir>
const fs = require('fs'), path = require('path');
const [cache, ref] = process.argv.slice(2);
const MAXL = 1400;
const esc = s => String(s).replace(/\|/g, '\\|');
const index = fs.readFileSync(path.join(cache, 'index.tsv'), 'utf8').split(/\r?\n/).slice(1).map(l => l.split('\t'))
  .filter(c => c[1] === '200' && /\/(api|HarnessAPI|CableAPI)\/2027\//.test(c[0]));
const seen = new Set(); const pages = [];
for (const [url, , , file] of index) {
  const u = url.replace('/en-US/', '/en-us/'); if (seen.has(u)) continue; seen.add(u);
  const t = path.join(cache, 'text', file.replace(/\.html?$/i, '') + '.txt'); if (!fs.existsSync(t)) continue;
  pages.push([u, t]);
}
const product = u => /\/HarnessAPI\//.test(u) ? 'harness' : /\/CableAPI\//.test(u) ? 'cable' : 'platform';
const KINDS = 'Namespace|Class|Interface|Structure|Enumeration|Delegate|Property|Method|Constructor|Event|Field|Operator|Members|Methods|Properties|Events|Fields|Overload List';
const crumbRe = new RegExp(`^((?:[\\w.]+ Namespace)(?: / [^/]+ (?:${KINDS}))*)$`);
const types = {}; const props = {}; let parsed = 0;
for (const [url, file] of pages) {
  const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/).map(s => s.trim());
  const crumb = lines.find(l => crumbRe.test(l)); if (!crumb) continue;
  const parts = crumb.split(' / ');
  const ns = parts[0].replace(/ Namespace$/, '');
  if (parts.length < 2) continue;
  const tm = parts[1].match(/^(.+) (Class|Interface|Structure|Enumeration|Delegate)$/); if (!tm) continue;
  const [, typeName, typeKind] = tm;
  const key = product(url) + '|' + ns + '|' + typeName;
  const T = types[key] = types[key] || { product: product(url), ns, name: typeName, kind: typeKind, url: null, base: null, members: [] };
  const si = lines.findIndex(l => l === 'Syntax');
  let sig = '';
  if (si >= 0) {
    const k = lines.slice(si + 1, si + 12).findIndex(l => /^(public|protected|internal)\b/.test(l));
    if (k >= 0) {
      let j = si + 1 + k; sig = lines[j];
      const depth = s => (s.match(/\(/g) || []).length - (s.match(/\)/g) || []).length;
      while (depth(sig) > 0 && j < si + 40) { j++; sig += ' ' + lines[j]; }
      sig = sig.replace(/\s+/g, ' ').replace(/\( /g, '(').replace(/ \)/g, ')');
    }
  }
  if (parts.length === 2) {
    const listPage = /_(members|methods|properties|events|fields)\.html$/i.test(url);
    if (!T.url || (!listPage && T.urlIsList)) { T.url = url; T.urlIsList = listPage; }
    const hi = lines.findIndex(l => l === 'Inheritance Hierarchy');
    if (hi >= 0) { const chain = lines.slice(hi + 1, hi + 12).filter(l => /^[\w.]+$/.test(l)); const me = chain.findIndex(c => c.endsWith('.' + typeName)); if (me > 0) T.base = chain[me - 1]; }
    if (typeKind === 'Enumeration') {
      const mi = lines.findIndex(l => l === 'Members' || /^\| Member \|/.test(l));
      T.enumMembers = [];
      for (const l of lines.slice(mi + 1)) { const m = l.match(/^([A-Za-z_]\w*) \| (-?\d+|0x[0-9A-Fa-f]+) \|/); if (m) T.enumMembers.push([m[1], m[2]]); if (/^(Remarks|Inheritance Hierarchy|See Also|Requirements)$/.test(l)) break; }
    }
    parsed++; continue;
  }
  const mm = parts[2].match(/^(.+) (Property|Method|Constructor|Event|Field|Operator)$/);
  if (!mm) continue;
  const [, memberName, memberKind] = mm;
  if (/PropertyList(Complete)?$/.test(typeName) && memberKind === 'Property') {
    const nl = lines.find(l => /# \d+\.?$/.test(l));
    if (!nl) continue;
    const m = nl.match(/^(.*?)\s*# (\d+)\.?$/); const num = +m[2];
    const vt = (lines.find(l => /^Returns property value of type /.test(l)) || '').replace(/^Returns property value of type /, '').replace(/\.$/, '');
    const indexed = /\(Int32\)\.html$/.test(url) || /\[\s*int/i.test(sig) || /\(int /.test(sig);
    const P = props[num] = props[num] || { num, ids: new Set(), names: new Set(), types: new Set(), indexed: false, classes: new Set(), url: null };
    P.ids.add(memberName.replace(/\s.*$/, '')); if (m[1]) P.names.add(m[1].replace(/^Overloaded\.\s*/, '')); if (vt) P.types.add(vt); P.indexed = P.indexed || indexed;
    P.classes.add(typeName.replace(/PropertyList(Complete)?$/, ''));
    if (!P.url || /\.(StorableObject|Function)PropertyList~/.test(url)) P.url = url;
    parsed++; continue;
  }
  if (/Overload List/.test(lines.join(' ').slice(0, 600)) && !sig) continue;
  T.members.push({ name: memberName, kind: memberKind, sig, url });
  parsed++;
}
// --- write api/
const apiDir = path.join(ref, 'api'); fs.rmSync(apiDir, { recursive: true, force: true }); fs.mkdirSync(apiDir, { recursive: true });
const byFile = {};
for (const T of Object.values(types)) {
  if (/PropertyList(Complete)?$/.test(T.name)) continue;
  const f = (T.product === 'platform' ? '' : T.product + '-') + T.ns.replace(/^Eplan\.EplApi\.|^EPLAN\.ProD\.API\.?/, '').replace(/\./g, '-').toLowerCase() || 'root';
  const fname = f.endsWith('-') ? f + 'root' : f;
  (byFile[fname] = byFile[fname] || []).push(T);
}
const indexRows = [];
for (const [f, list] of Object.entries(byFile).sort()) {
  list.sort((a, b) => a.name.localeCompare(b.name));
  let part = 1, buf = [], lines = 0; const files = [];
  const head = p => [`# ${list[0].ns}${p > 1 ? ` (part ${p})` : ''}`, '', `API ${list[0].product === 'platform' ? 'of the Eplan Platform' : 'of Eplan ' + (list[0].product === 'harness' ? 'Harness' : 'Cable') + ' proD'} 2027: every type of the namespace with its members and C# signatures, each linked to its official page. Names and signatures are interface facts; meanings are in the area files. Generated by \`gen-api.js\` from the cached pages; do not edit by hand.`, ''];
  const flush = () => { const name = f + (part > 1 ? '-' + part : '') + '.md'; fs.writeFileSync(path.join(apiDir, name), head(part).concat(buf).join('\n') + '\n'); files.push(name); part++; buf = []; lines = 0; };
  for (const T of list) {
    const block = [`## ${T.name} ${T.kind.toLowerCase()}`, '', `[${T.name} on eplan.help](${T.url || T.members[0]?.url || ''})${T.base ? ` · base: \`${T.base}\`` : ''}`, ''];
    if (T.enumMembers?.length) { block.push('| Member | Value |', '| --- | ---: |'); for (const [n, v] of T.enumMembers) block.push(`| \`${n}\` | ${v} |`); block.push(''); }
    const signed = new Set(T.members.filter(m => m.sig).map(m => m.kind + m.name));
    T.members = T.members.filter(m => m.sig || !signed.has(m.kind + m.name));
    if (T.members.length) {
      block.push('| Member | Kind | C# signature |', '| --- | --- | --- |');
      for (const m of T.members.sort((a, b) => a.kind.localeCompare(b.kind) || a.name.localeCompare(b.name))) block.push(`| [${esc(m.name)}](${m.url}) | ${m.kind.toLowerCase()} | ${m.sig ? '`' + esc(m.sig) + '`' : ''} |`);
      block.push('');
    }
    if (lines + block.length > MAXL && buf.length) flush();
    buf.push(...block); lines += block.length;
    indexRows.push([T.product, T.ns, T.name, T.kind, T.members.length + (T.enumMembers?.length || 0), f + (part > 1 ? '-' + part : '') + '.md']);
  }
  if (buf.length) flush();
}
const idx = ['# EPLAN API reference', '', 'Every namespace and type of the 2027 APIs of the Eplan Platform, Harness proD and Cable proD, generated from the official pages. Each file lists the types of one namespace with their members and C# signatures; every name links to its page on eplan.help. What a class or member does is described in our own words in the area files. Property-list classes are in [../properties/](../properties/README.md). Generated by `gen-api.js`; do not edit by hand.', '',
  '| Product | Namespace | Types | Members | File |', '| --- | --- | ---: | ---: | --- |'];
const agg = {}; for (const r of indexRows) { const k = r[0] + '|' + r[1] + '|' + r[5]; (agg[k] = agg[k] || [r[0], r[1], 0, 0, r[5]]); agg[k][2]++; agg[k][3] += r[4]; }
for (const a of Object.values(agg).sort((x, y) => (x[0] + x[1] + x[4]).localeCompare(y[0] + y[1] + y[4]))) idx.push(`| ${a[0]} | ${a[1]} | ${a[2]} | ${a[3]} | [${a[4]}](${a[4]}) |`);
fs.writeFileSync(path.join(apiDir, 'README.md'), idx.join('\n') + '\n');
// --- the property overview of the user help: every column except EPLAN's description text
const OVERVIEW = 'https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/properties_o_main.htm';
const ovFile = path.join(cache, 'text', 'Plattform_2027_Content_htm_properties_o_main.txt');
if (fs.existsSync(ovFile)) {
  const t = fs.readFileSync(ovFile, 'utf8'); const body = t.slice(t.indexOf('ID | Designation |'));
  const recs = body.split(/\n(?=\d{3,6} \| )/).slice(1);
  for (const r of recs) {
    const c = r.replace(/\s*\|\s*$/, '').split('|').map(s => s.replace(/\s*\n\s*/g, ', ').trim());
    if (c.length < 10) continue;
    const num = +c[0]; const P = props[num] = props[num] || { num, ids: new Set(), names: new Set(), types: new Set(), indexed: false, classes: new Set(), url: null };
    P.ov = { name: c[1], objects: c[2], category: c[4], field: c[5], unit: c[6], index: c[7], ro: c[8] };
    if (c[9]) P.ids.add(c[9]); if (c[1]) P.names.add(c[1]);
  }
}
// --- write properties/
const pDir = path.join(ref, 'properties'); fs.rmSync(pDir, { recursive: true, force: true }); fs.mkdirSync(pDir, { recursive: true });
const plist = Object.values(props).sort((a, b) => a.num - b.num);
const pfiles = []; let cur = [], start = null;
const pflush = () => { if (!cur.length) return; const lo = cur[0].num, hi = cur[cur.length - 1].num; const name = `${lo}-${hi}.md`;
  const out = [`# Properties ${lo} to ${hi}`, '', `Every property of Eplan Platform 2027 in this number range, from the [property overview of the user help](${OVERVIEW}) and the property-list classes of the API: number, API identifier, display name, category, field type, unit group, index, read-only, the object classes of the overview and the API classes that carry it. A number links to the property's API page where one exists, otherwise to the overview, which also holds EPLAN's explanation. Generated by \`gen-api.js\`; do not edit by hand.`, '',
    '| Number | Identifier | Display name | Category | Field type | Unit group | Index | Read-only | Object classes | API value type | API classes |', '| ---: | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |'];
  for (const P of cur) { const cls = [...P.classes].sort(); const o = P.ov || {};
    out.push(`| [${P.num}](${P.url || OVERVIEW}) | ${[...P.ids].map(i => '`' + esc(i) + '`').join(', ')} | ${esc(o.name || [...P.names].join(' / '))} | ${esc(o.category || '')} | ${esc(o.field || '')} | ${esc(o.unit || '')} | ${esc(o.index || (P.indexed ? 'yes' : ''))} | ${esc(o.ro || '')} | ${esc(o.objects || '')} | ${esc([...P.types].join(', '))} | ${esc(cls.length > 12 ? cls.slice(0, 12).join(', ') + ` and ${cls.length - 12} more` : cls.join(', '))} |`); }
  fs.writeFileSync(path.join(pDir, name), out.join('\n') + '\n'); pfiles.push([name, lo, hi, cur.length]); cur = []; };
for (const P of plist) { if (cur.length >= MAXL - 10 || (cur.length && Math.floor(P.num / 10000) !== Math.floor(cur[0].num / 10000))) pflush(); cur.push(P); }
pflush();
fs.writeFileSync(path.join(pDir, 'README.md'), ['# EPLAN property catalog', '', `All ${plist.length} properties of the Eplan Platform 2027 API, by number, generated from the pages of the property-list classes. Number, identifier, display name, value type and the object kinds that carry a property are interface facts; each number links to its official page, which also holds EPLAN's explanation. What the properties mean for OpenECraft is described in the area files. Generated by \`gen-api.js\`; do not edit by hand.`, '',
  '| File | From | To | Properties |', '| --- | ---: | ---: | ---: |', ...pfiles.map(([n, lo, hi, c]) => `| [${n}](${n}) | ${lo} | ${hi} | ${c} |`)].join('\n') + '\n');
console.log(`pages ${pages.length}, parsed ${parsed}, types ${Object.keys(types).length}, api files ${fs.readdirSync(apiDir).length}, properties ${plist.length} in ${pfiles.length} files`);
