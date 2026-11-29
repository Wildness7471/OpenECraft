# Tools of the EPLAN reference

Scripts that build and check the reference from a local cache of the public EPLAN help pages. The cache itself is EPLAN's
text and is never committed; keep it outside the repository (for example `~/eplan-help-cache`).

| Script | Does |
| --- | --- |
| `toc-extract.js` | Run in a browser on eplan.help: reads a help tree's table of contents and assigns every topic to an area (the inventory) |
| `fetch.sh <urls> <cache>` | Fetches the pages of a URL list into `<cache>/html`, one at a time, with `index.tsv` (url, status, bytes, file); resumable |
| `crawl-api.sh <cache>` | Fetches every API page reachable from the cached pages, in rounds, until none is new |
| `html2text.js <cache>` | Turns the cached HTML into plain text (`<cache>/text`) and collects the links (`links.tsv`) |
| `extra-pages.js <reference> <cache>` | Finds help pages linked from cached pages but missing from the inventory (`inventory/extra-pages.tsv`) |
| `worklists.js <reference> <work>` | Splits every area's pages into work chunks of at most 150 pages |
| `gen-api.js <cache> <reference>` | Generates `api/` and `properties/` from the cached API pages: names, kinds, C# signatures, property numbers, display names, value types and links only |
| `check.js <reference> <cache> [area]` | Checks rows (format, IDs, sources), coverage of the inventory, shared runs of eight words with the cited pages (copy check) and numbers or identifiers missing from them (fact check); writes `<cache>/check-report.md` |
