# EPLAN source inventory

Date read: 2026-11-28. All files are tab separated, with a header line. Every URL is
absolute on `https://www.eplan.help/en-us/Infoportal/Content/`. The pages were read
through the browser, and only titles, tree positions, names and URLs were kept. The
descriptions in `actions-2027.tsv` are our own short wording.

## Platform help (version 2027)

Source tree: `Plattform/2027/` (start page `Content/htm/EPLAN_Help_k_start.htm`), read from
its MadCap TOC (`Data/Tocs/EPLAN_Help.js` and its chunks): 2,645 nodes. Columns are
`depth`, `title`, `url`, and the rows are in tree order. Container nodes without a page have an
empty url (527 rows). The area is the file name. A container node that had no entry in the
topic map was given the area of its first child (depth-0 nodes without a match went to 23-ui).

| File | Rows |
| --- | --- |
| 01-project | 158 |
| 02-pages | 170 |
| 03-structure | 39 |
| 04-devices | 184 |
| 05-symbols | 88 |
| 06-connections | 97 |
| 07-cross-references | 23 |
| 08-terminals-plugs | 55 |
| 09-cables | 89 |
| 10-plc-bus | 103 |
| 11-properties | 69 |
| 12-macros | 56 |
| 13-parts | 132 |
| 14-reports-forms | 139 |
| 15-checks | 36 |
| 16-panel-layout | 326 |
| 17-fluid-process | 72 |
| 18-preplanning | 105 |
| 19-revisions | 57 |
| 20-collaboration | 11 |
| 21-import-export | 76 |
| 22-translation | 43 |
| 23-ui | 161 |
| 24-automation | 124 |
| 25-numbering | 83 |
| 26-manufacturing | 92 |
| news (News 2027) | 57 |

## Other help trees

Each has a MadCap TOC (`Data/HelpSystem.xml` names it). Whole tree in one file, same columns.

| File | Base | Version | TOC | Rows | Area |
| --- | --- | --- | --- | --- | --- |
| help-harness.tsv | `Harness/2027/` | 2027 | HarnessHelp | 675 | 09-cables |
| help-cable.tsv | `Cable/2027/` | 2027 | CableHelp | 438 | 09-cables |
| help-eecpro.tsv | `EECPro/2027/` | 2027 | main | 1382 | 24-automation |
| help-spc.tsv | `spc/2027/` | 2027 | SmartProductionCollection | 52 | 26-manufacturing |
| help-edp-cloud.tsv | `EDP_Cloud/` | unversioned | DataPortalCS | 33 | 13-parts |
| help-cloud.tsv | `Cloud/` | unversioned | cloud | 104 | 20-collaboration |
| help-eview.tsv | `eView/` | unversioned | eVIEWCloud | 35 | 20-collaboration |
| help-ebuild.tsv | `eBUILD/` | unversioned | eBUILD | 136 | 20-collaboration |
| help-estock.tsv | `eSTOCK/` | unversioned | eSTOCK | 51 | 20-collaboration |
| help-datamanagementcs.tsv | `datamanagementcs/` | unversioned | datamanagementcs | 50 | 20-collaboration |

## API (version 2027)

- `api-2027.tsv` (909 rows): columns `namespace kind name url area`. Source
  `api/2027/webindex.html`, 36 namespace pages, merged to 28 namespaces. The duplicate
  `...Netu` assembly pages were merged into the `...u` pages. A `Namespace` row per namespace
  lists its assemblies in the name column and links the non-Net page. Kinds: Class 550,
  Enumeration 268, Interface 37, Structure 11, Delegate 7, Namespace 28, plus 8 rows of kind
  `PropertyList classes` (name column holds the count: 119 classes in all that were left out).
  Enumerations nested in a class keep the dotted name (for example `Pin.SignalType`).
  The area follows the assignment guide and the owning object (a `Properties.X`
  enumeration takes the area of X); generic framework items default to 24-automation.
- `api-2027-other.tsv` (79 rows): the Harness proD and Cable proD API references
  (`HarnessAPI/2027`, `CableAPI/2027`, both compatible: 39 namespaces each, 1,616 classes,
  379 interfaces, 103 enumerations, 5 structures in each) with a count per namespace, plus the Smart
  Production admin API page, which names no namespaces (area 26-manufacturing).
- `actions-2027.tsv` (100 rows): `api/2027/API Actions.html`, the list of all official
  actions of 2027. The 2026 list is not needed. Names and urls are theirs, descriptions are ours.

## Failures and notes

- Nothing failed. Sample page fetches of the help trees and API items returned HTTP 200.
- The first area script run left 23 container nodes unassigned (depth-0 and depth-1 nodes with
  no map entry); they were assigned as described above.
- The EPLAN RAG index (`eplan_search`) holds the 2026 API reference only in practice: its
  category filter returns nothing and unfiltered searches return only Api chunks. This
  inventory is therefore the only complete source list for the platform help.
