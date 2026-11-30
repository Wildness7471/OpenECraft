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
`nav` (a container or navigation page, or a page identical to another one) or `excluded` with the reason (a page that
no longer exists). No page is `skipped`. The summary in [README.md](README.md#summary) counts
them per area.

## Reading method

- First pass (2026-11-28 to 29): pages read with a web fetch that returns a summary of the page text.
- Full pass (2026-11-29 to 12-01): every page of the inventory, 215 help pages found through links but missing from the
  tables of contents, and every API page reachable from them (about 56,000) were fetched once into a local cache and
  turned into plain text (`tools/fetch.sh`, `tools/crawl-api.sh`, `tools/html2text.js`). The cache is EPLAN's text and is not
  part of the repository. Every page was then read in full from the cache, area by area, and every row checked against
  it. Pages identical to another page (Cable proD twins of Harness proD pages) were compared word for word and only
  their differences read.
- `tools/check.js` checks every row: format, source links, coverage of the inventory, runs of eight words shared with
  the cited pages, and numbers or identifiers missing from them.
- `api/` and `properties/` are generated from the cached pages by `tools/gen-api.js`; only names, signatures,
  numbers, the columns of the property overview without its descriptions, and links are taken.

## Not used

- No EPLAN installation, API access, sample project, decompiled code or third-party description of EPLAN.
- No statement from memory or general knowledge. Where the pages do not say something, the rows say `not confirmed`.
