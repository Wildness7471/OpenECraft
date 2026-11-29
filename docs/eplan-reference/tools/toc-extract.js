// Run in the browser pane (javascript_tool) on any https://www.eplan.help page.
// Builds window.__inv: TSV lines "file<TAB>depth<TAB>title<TAB>url" for a MadCap help tree.
// Set HELP before running: base of the help, ending in "/" (the folder that holds Data/Tocs/<TOCNAME>.js).
const HELP = window.__HELP || 'https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/';
const TOCNAME = window.__TOCNAME || 'EPLAN_Help';
const MAP = {
  'Basics > Notes for the Reader': '23-ui', 'Basics > Using the Help System': '23-ui',
  'Using Eplan > Starting and Exiting Eplan': '01-project', 'Using Eplan > User Interface': '23-ui',
  'Using Eplan > Schemes': '01-project', 'Using Eplan > Settings': '01-project',
  'Editing and Managing Projects > Projects': '01-project', 'Editing and Managing Projects > Project Management': '01-project',
  'Editing and Managing Projects > Project Structure': '03-structure', 'Editing and Managing Projects > Compressing the Project': '01-project',
  'Editing and Managing Projects > Cleaning up a Project': '01-project', 'Editing and Managing Projects > Data Backup': '01-project',
  'Editing and Managing Projects > Multi-user Operation': '20-collaboration', 'Editing and Managing Projects > External Editing': '21-import-export',
  'Editing and Managing Projects > Project Verification': '15-checks', 'Editing and Managing Projects > Comments': '19-revisions',
  'Editing and Managing Projects > Defined Working Sections': '01-project', 'Editing and Managing Projects > Subprojects': '01-project',
  'Managing Pages > Page Navigator': '02-pages', 'Managing Pages > DXF / DWG Interface': '21-import-export',
  'Managing Pages > Exporting image files': '21-import-export', 'Managing Pages > PDF File Export': '21-import-export', 'Managing Pages > Print': '21-import-export',
  'Using Graphical Editing > Graphical Editor': '02-pages', 'Using Graphical Editing > Path Function Texts': '02-pages',
  'Using Graphical Editing > Dimensions': '02-pages', 'Using Graphical Editing > Direct Editing': '02-pages',
  'Using Graphical Editing > 2D Panel Layout': '16-panel-layout', 'Using Graphical Editing > Operational Sequence Sheets': '02-pages',
  'Editing Schematics > Insert Center': '04-devices', 'Editing Schematics > Symbols': '05-symbols', 'Editing Schematics > Devices': '04-devices',
  'Editing Schematics > Change and Device Protection': '04-devices', 'Editing Schematics > DT syntax check': '04-devices',
  'Editing Schematics > Cross-references': '07-cross-references', 'Editing Schematics > Device Boxes': '04-devices',
  'Editing Schematics > Structure Boxes': '03-structure', 'Editing Schematics > Find and Replace': '11-properties',
  'Editing Schematics > Block Editing': '11-properties', 'Editing Schematics > Editing in Table': '11-properties',
  'Editing Schematics > Block Properties': '11-properties', 'Editing Schematics > User-defined Properties': '11-properties',
  'Editing Schematics > Global Editing': '11-properties', 'Editing Schematics > Synchronization and Correction Run': '06-connections',
  'Working with Connections > Connection symbols': '06-connections', 'Working with Connections > Connections': '06-connections',
  'Working with Connections > Net-based Connections': '06-connections', 'Working with Connections > Potentials and Signals': '06-connections',
  'Working with Connections > Cables': '09-cables', 'Working with Connections > Routing Paths (Topology)': '09-cables',
  'Working with Connections > Wire Harnesses': '09-cables',
  'Working with Macros > Macros': '12-macros', 'Using Project Options > Project Options': '12-macros',
  'Numbering Connections and Devices > Connection Numbering': '25-numbering', 'Numbering Connections and Devices > Numbering Devices Online': '25-numbering',
  'Numbering Connections and Devices > Connection Point Designations and Identifiers': '25-numbering',
  'Numbering Connections and Devices > Numbering the Devices Offline': '25-numbering', 'Numbering Connections and Devices > Numbering with PLC Data': '10-plc-bus',
  'Using Functions and Devices > Functions': '04-devices', 'Using Functions and Devices > Device navigator': '04-devices',
  'Using Functions and Devices > Devices': '04-devices', 'Using Functions and Devices > Part / Device Selection': '04-devices',
  'Using Functions and Devices > Spare Items': '04-devices',
  'Managing Project Data > Structure Identifier Management': '03-structure', 'Managing Project Data > Layer Management': '02-pages',
  'Managing Project Data > Bills of materials': '13-parts', 'Managing Project Data > Revision Control': '19-revisions',
  'Managing Master Data > Master Data': '13-parts', 'Managing Master Data > Symbol Editor': '05-symbols',
  'Managing Master Data > Form and Plot Frame Editor': '14-reports-forms', 'Managing Master Data > Form Functions': '14-reports-forms',
  'Managing Master Data > Outline Editor': '16-panel-layout', 'Managing Master Data > Parts Management': '13-parts',
  'Managing Master Data > Importing Parts Data to the ECLASS Standard': '13-parts', 'Managing Master Data > Rights Management': '01-project',
  'Understanding and Handling Messages': '15-checks',
  'Generating Reports and Outputting Labeling': '14-reports-forms',
  'Creating Automated Translations': '22-translation',
  'Exchanging Standards': '05-symbols',
  'Automating Project Actions': '24-automation',
  'Eplan View': '23-ui',
  'Editing Terminals and Plugs': '08-terminals-plugs', 'Editing PLC Information': '10-plc-bus',
  'Single-line Representation': '05-symbols', 'Eplan Fluid': '17-fluid-process', 'Eplan Fluid Hose Configurator': '17-fluid-process',
  '3D Mounting Layout': '16-panel-layout', 'Model Views': '16-panel-layout',
  'AutomationML manufacturing data export': '26-manufacturing', 'Manufacturing Data for Eplan Smart Production': '26-manufacturing',
  'Exporting Manufacturing Data for Machining': '26-manufacturing', 'Routing Connections (Layout Space)': '16-panel-layout',
  'Generating Manufacturing Data for Wire Fabrication Machines': '26-manufacturing', 'Enclosure Engineering with Copper Items': '16-panel-layout',
  'Master Data for Eplan Pro Panel': '16-panel-layout', 'Design Space Import and Export': '16-panel-layout',
  'Thermal Design of Switch Gears': '16-panel-layout', 'Total Weight Calculation of Enclosures': '16-panel-layout',
  'Pipings': '17-fluid-process',
  'Pre-planning': '18-preplanning', 'P&I Diagrams in Pre-planning': '18-preplanning', 'Connection Pre-planning': '18-preplanning',
  'Eplan Actions': '24-automation', 'XML Export / Import (Eplan Parts Management)': '13-parts',
  'Eplan Properties': '11-properties', 'Eplan Placeholder Elements': '14-reports-forms',
  'News 2027': 'news', 'Eplan Cloud': '20-collaboration',
};
async function loadToc(f) { const t = await (await fetch(HELP + 'Data/Tocs/' + f)).text(); let r; const define = (o) => { r = o; }; eval(t); return r; }
const main = await loadToc(TOCNAME + '.js');
const byId = {};
for (let i = 0; i < main.numchunks; i++) {
  const c = await loadToc(TOCNAME + '_Chunk' + i + '.js');
  for (const url in c) { const e = c[url]; e.i.forEach((id, k) => { byId[id] = { url, t: e.t[k] }; }); }
}
const lines = [];
function walk(nodes, d, path) {
  for (const x of nodes) {
    const m = byId[x.i] || {}; const p = path.concat([m.t]);
    // key: "<depth-1> > <depth-2>" in the Basics tree, otherwise the depth-1 title (or depth-0 for Cloud)
    const k2 = p.length >= 3 ? p[1] + ' > ' + p[2] : null;
    const file = window.__FILE || MAP[k2] || MAP[p[1]] || MAP[p[0]] || (p.length >= 3 ? MAP[p[2]] : null) || 'UNASSIGNED';
    const url = m.url && m.url !== '___' ? new URL(HELP.replace(/\/$/, '') + m.url.replace(/^\//, '/'), location.href).href : '';
    lines.push([file, d, m.t, url].join('\t'));
    if (x.n) walk(x.n, d + 1, p);
  }
}
walk(main.tree.n, 0, []);
window.__inv = lines;
({ count: lines.length, unassigned: lines.filter(l => l.startsWith('UNASSIGNED')).length });
