# Sources of the EPLAN reference

Every statement in this folder cites one of the sources below. All were read from 2026-11-28 to 2026-11-29, through
public pages only.

| Source | Version | Where | How it was used |
| --- | --- | --- | --- |
| Eplan Platform user help (Electric P8, Pro Panel, Preplanning, Fluid, overviews, news) | 2027 | `https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/` | The table of contents (2,645 topics) is the inventory of areas 01 to 26; the topic pages were read one by one by area |
| Eplan Platform API reference | 2027 | `https://www.eplan.help/en-us/Infoportal/Content/api/2027/` | The namespace pages (28 namespaces, 909 items without the property list classes) and the action list (100 actions) are the inventory; class, enumeration and action pages were read where the area needed them |
| Eplan Harness proD and Cable proD help, and their APIs | 2027 | `.../Harness/2027/`, `.../Cable/2027/`, `.../HarnessAPI/2027/`, `.../CableAPI/2027/` | Area 27, chapter level |
| Eplan Engineering Configuration help | 2027 | `.../EECPro/2027/` | Area 28, chapter level |
| Eplan Smart Production help and admin API page | 2027 | `.../spc/2027/`, `.../SPC/2027/` | Area 26 |
| Eplan Cloud, eView, eBuild, eStock, data management and Data Portal help | not versioned in the URL | `.../Cloud/`, `.../eView/`, `.../eBUILD/`, `.../eSTOCK/`, `.../datamanagementcs/`, `.../EDP_Cloud/` | Areas 20 and 13, chapter level |
| EPLAN RAG index (`eplan_search`) | 2026 API reference | about 55,000 chunks | Property numbers and API facts where a 2027 page failed; cited as `API 2026`. In practice it holds only the API reference: its category filter returns nothing and no user-help chunks came back |

## How far each source was read

The per-topic record is in [inventory/](inventory/README.md): each area has a coverage map
(`inventory/<area>.coverage.tsv`) that gives, for every topic, API item and action of the area, the rows that cite it,
`nav` (a container or navigation page) or `skipped` (not read). The summary in [README.md](README.md#summary) counts
them per area.

## Reading method

- Help and API pages were read with a web fetch that returns the page text. Long pages were read in parts. Where a part
  was not read, the area file says so, for example for the property overview (area 11) and the placeholder overview
  (area 14).
- The inventory was taken from the tables of contents of the help trees (MadCap `Data/Tocs/*.js`) and from the
  namespace and action pages of the API reference, read in the browser. Only titles, tree positions, names and URLs
  were kept.
- Each area was written by a separate agent from the pages it read, and checked by the main session. The pilot area,
  [08-terminals-plugs.md](08-terminals-plugs.md), was checked fact by fact against its pages (nine facts, all
  confirmed, no copied wording).

## Not used

- No EPLAN installation, API access, sample project, decompiled code or third-party description of EPLAN.
- No statement from memory or general knowledge. Where the pages do not say something, the rows say `not confirmed`.
