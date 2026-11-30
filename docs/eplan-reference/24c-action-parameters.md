# Parameters of the Eplan Actions

The parameters of each action, read from its page of the 2027 user help (`availableactions_o_<name>.htm`). One section
per action, in the order of the rows of [24b-actions.md](24b-actions.md); the row of the action there (same ID) gives its
purpose, place of use and OpenECraft command. Part of [24-automation.md](24-automation.md). Parameters are written
`/NAME:value` on the command line and as name / value pairs in a script
([E-24-017](24-automation.md#scripts)). Names and values are as the page spells them; their capital letters matter
([E-24-022](24-automation.md#actions-in-general)).

Rule shared by most actions: a `PROJECTNAME` parameter holds a project's full file path. When it is left out, the
project selected in the user interface is used if the action is started from the interface (script or ribbon). From the
Windows command line the parameter must be given, or the action `ProjectAction` must be run first; otherwise the program
shows a system message. Sections below say "project parameter as usual" for it.

The examples of the pages are not repeated. An example on a page shows only combinations of the parameters listed here.

## Actions

### EplApiModuleAction (E-24-054)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_eplapimoduleaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `register` | The add-in to load and register | complete file name of the DLL | not stated |
| `unregister` | The add-in to remove | file name of the add-in (the page's example gives it without path or extension) | not stated |
| `unregisterInternal` | Like `unregister`, but when the module cannot be unloaded because of an error it is only unregistered | file name of the add-in | not stated |

The help page does not list `registerModule`, which the API page names ([E-24-054](24b-actions.md)); the two pages differ
there (not confirmed which is complete).

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/EplApiModuleAction.html)) lists four parameters, including `registerModule` (registers an API module; the settings have to exist, then the services are created). A relative file name given to `register` is taken from the current system directory. `unregister` wants the assembly file title as the add-in dialog shows it. The page points .NET Core based add-ins to `EplApiModuleActionNet` ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/EplApiModuleActionNet.html)), which has the same four parameters.

### backup (E-24-062)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_backup.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | What is backed up | `PROJECT` the whole project, `MASTERDATA` master data | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `ARCHIVENAME` | Name of the file that receives the backup, without a path | file name | not stated |
| `DESTINATIONPATH` | Target directory | path | not stated |
| `COMMENT` | Text written into the matching property of the saved project | text | property not set |
| `AUTOCOPYREFDATA` | Copy referenced external documents and image files into the project's `DOC` and `Images` folders before the backup. Only with `TYPE` = `PROJECT`; documents and images already stored in the project are always backed up | 0 no, 1 yes | 0 |
| `INCLEXTDOCS` | Include external documents in the backup | 0 no, 1 yes | 0 |
| `INCLIMAGES` | Include image files in the backup | 0 no, 1 yes | 0 |
| `BACKUPMETHOD` | How the project is backed up | `BACKUP` saved, `SOURCEOUT` filed off, `ARCHIVE` archived | not stated |
| `MDTYPE` | Kind of master data to back up (with `TYPE` = `MASTERDATA`) | `SYMBOLS` symbol libraries, `MACROS`, `FORMS`, `ARTICLES` parts data, `LANGUAGES` dictionaries, `STANDARDSHEET` plot frames, `STATIONDATA` user and workstation data | not stated |
| `SOURCEPATH` | Source directory, only when backing up master data | path | not stated |
| `FILENAME` | File to back up, with or without full path; the extension is required and may hold a placeholder such as `*.*`. Master data only | file name or pattern | not stated |

The page marks `PROJECTNAME`, `COMMENT`, `AUTOCOPYREFDATA`, `INCLEXTDOCS` and `INCLIMAGES` as optional and does not
say which of the others are required for each `TYPE`; its two examples combine `TYPE`, `DESTINATIONPATH` and
`ARCHIVENAME` (not confirmed which parameters a master data backup needs beyond those it names).

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/backup.html)): archive names of the form name plus a dot and three digits are forbidden, because the program itself makes such names when it splits a backup into parts. `COMMENT` left out means the property stays unset. A failed backup raises a base exception.

### compress (E-24-063)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_compress.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `CONFIGSCHEME` | Configuration scheme of the compression | scheme name; an empty string also means the last scheme | the last configuration scheme |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/compress.html)) agrees; a failed compression raises a base exception.

### changelayer (E-24-077)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_changelayer.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `LAYER` | Layer whose properties change | layer name | none |
| `VISIBLE` | Whether the layer's Visible property is active | 0 or 1 | 1 |
| `PRINTED` | Whether the layer's Print property is active | 0 or 1 | 1 |
| `TEXTHEIGHT` | Font size of the layer | number (the page's example writes a decimal comma) | not stated |
| `COLORID` | Colour of the layer | colour number | not stated |
| `TRANSPARENCY` | Transparency of a 3D layer | 0.0 to 1.0 | not stated |

Several layers in one call: append the same running number to `LAYER` and to each parameter that belongs to it
(`LAYER1` with `VISIBLE1`, `LAYER2` with `VISIBLE2`, and so on). The page's example goes up to 15; a limit is not stated
(not confirmed).

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/changelayer.html)) differs from the help page: it names no default for `VISIBLE` and `PRINTED` (the help page says 1; not confirmed which holds), gives the colour index range 0 to 255 for `COLORID`, and says `TRANSPARENCY` is a number from 0.0 to 1.0 for 3D layers. Every per-layer parameter is optional except `LAYER`; the numbered form (`LAYER1`, `VISIBLE1` and so on) lets one call change several layers, and its sample goes to `LAYER15`.

### devicelist (E-24-080)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_devicelist.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | The task | `IMPORT`, `EXPORT`, `DELETE` | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `IMPORTFILE` | Directory and file name of the device list to read | path | none |
| `EXPORTFILE` | Directory and file name of the device list to write | path | none |
| `FORMAT` | File format | `XDLXmlExporter`, `XDLTxtImporterExporter`, `XDLCsvImporterExporter` or a user-defined format | `XDLXmlExporter` |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/devicelist.html)) agrees; a failed call raises a base exception.

### check (E-24-114)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_check.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | What is checked | `PROJECT`, `PAGES`, `INSTALLATIONSPACE` (layout space), `ONLYCOMPLETED` (only completed messages of a project), `PARTS` | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface); the examples show the most recent project when it is omitted |
| `VERIFICATIONSCHEME` | Check scheme for the run, by name without path | scheme name | the scheme used last |
| `USEPAGEFILTER` | Check only the pages passing the page navigator filter instead of all pages | 0 or 1 | 0 |
| `PAGENAME` | Pages to check | page names | none |
| `SELn` | Pages to check by object ID (n is a running number, for example one value written as three numbers separated by slashes). Alternative to `PAGENAME`; only has an effect with the page type | object ID | none |
| `INSTALLATIONSPACENAME` | Layout space to check; the value is stored in the layout space name property (ID 36452) | layout space name | none |

Rules: a page given by `PAGENAME` is the only one checked and `USEPAGEFILTER` is then ignored. Without a page name the
pages come from the project: with `USEPAGEFILTER` set to 1 (a navigator scheme is active) the filtered pages, otherwise
all of them.

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/check.html)) adds parameters and values that the help page lacks. `TYPE` also takes `PARTS` (check parts; no project name needed then). `VERIFYCOMPLETEDONLY` (1 checks completed messages only; default 0) acts for `PROJECT` and `PARTS`, and not when `PARTNUMBERn` is given. `PARTNUMBERn` names parts to check and `PARTVARIANTn` a variant of the part with the same n. `INSTALLATIONSPACENAMEn` with `STRUCTUREn` (and the unnumbered `STRUCTURE`) give structure identifiers of layout spaces, for the `INSTALLATIONSPACE` type only. `SELn` (page object IDs) acts only for the page type. `VERIFICATIONSCHEME` defaults to the scheme used last. A failed check raises a base exception.

### CleanWorkspaceAction (E-24-137)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xsvcleanworkspaceaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Workspacename` | Workspace to delete | string | the workspace used last |
| `Silent` | Switch quiet mode on or off for the call; in quiet mode all dialogs, error dialogs included, stay away | Boolean | not stated |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/CleanWorkspaceAction.html)): `Silent` defaults to 0 (dialogs allowed); an empty `Workspacename` cleans the workspace used last. The action needs a main window (not usable in a windowless run).

### edit (E-24-138)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_edit.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `PAGENAME` | Pages to open; required when `X` and `Y` are given | page names | none |
| `DEVICENAME` | An item (device) to open | name | none |
| `X`, `Y` | Cursor position on the page; valid only with `PAGENAME` | coordinates | none |
| `INSTALLATIONSPACE` | Layout space to open; cannot be combined with `PAGENAME` | name | none |
| `DEVICENAME3D` | An item inside a layout space | name | none |
| `IGNOREWHENOPEN` | With 1, no error message when the project is already open | 0 or 1 | not stated |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/edit.html)) states the order of operations when several parameters are given; the first applicable one runs: (1) page and device: open the page and select the device; if the device is not on the page, the page still opens, nothing is selected and a message is added; (2) page with X and Y; (3) page; (4) the page holding the first device found; (5) open the project. `IGNOREWHENOPEN` is described as ignoring the call when a project is already open, which differs from the help page wording (not confirmed). `INSTALLATIONSPACE` and `DEVICENAME3D` exclude each other; the first also excludes `PAGENAME`. A failed call raises a base exception.

### gedRedraw (E-24-139)

Source: [API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/gedRedraw.html). No parameters. The action redraws the graphical editor and works only interactively; if the editor interface cannot be created it raises an application exception.

### EsCorrectConnections (E-24-084)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_escorrectconnections.htm).

No parameters. The action merges the connection definition points of a signal into one potential definition point when
their graphical properties (colour, line type and so on) are the same along the whole signal. The page names an import
from EPLAN 5 as a typical use, because it leaves many such points. The new potential definition points get the signal
names `correction-1`, `correction-2` and so on, counting up; empty connection definition points are deleted.

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/EsCorrectConnections.html)) agrees.

### ExecuteScript (E-24-056)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_executescript.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `ScriptFile` | The script to run | file path | none |

Only a script with a function marked by the start attribute can run. The page's example passes further arguments as
`/Param1:` to `/Param3:` ([E-24-016](24-automation.md#scripts)).

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/ExecuteScript.html)): any parameter after `ScriptFile` is handed on to the function marked with the start attribute, so the call must supply what that function expects; an action calling context can be passed as one of them. The page's example runs a script with three text parameters `Param1` to `Param3`.

### export (E-24-124)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_export.htm).

`TYPE` values, with the formats they produce:

| `TYPE` | Output |
| --- | --- |
| `PXFPROJECT` | the project in the EPJ exchange format |
| `GRAPHICPROJECT`, `GRAPHICPAGE` | the project or pages as pictures (TIF, GIF, PNG, JPG; the format list below also names BMP) |
| `DXFPROJECT`, `DXFPAGE` | the project or pages as DXF |
| `DWGPROJECT`, `DWGPAGE` | the project or pages as DWG |
| `PDFPROJECTSCHEME` | the project as PDF, settings from a scheme |
| `PDFPAGESSCHEME` | pages as PDF, settings from a scheme; pages are given as `PAGENAMEn` |
| `DXFDWGPROJECTSCHEME` | the project as DXF or DWG; everything including the choice of DXF or DWG comes from the scheme |
| `DXFDWGPPAGESSCHEME` | pages as DXF or DWG from a scheme, pages given as `PAGENAMEn` (the page spells the name with two P) |
| `PDFPROJECT`, `PDFPAGE`, `PDFPAGES` | PDF output marked outdated by the page: use the two scheme types instead |

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `EXPORTFILE` | With `PXFPROJECT`: the name of the exported file; the program adds the extension. With the two PDF scheme types: the complete PDF path and name, required | name or path | project name (EPJ) |
| `EXPORTMASTERDATA` | Include master data; only with `PXFPROJECT` | 0 or 1 | 1 |
| `EXPORTCONNECTIONS` | Include connections; only with `PXFPROJECT` | 0 or 1 | 0 |
| `PAGENAME` | Page to export; effective with the DXF, DWG and graphic types | page name | none |
| `PAGENAMEn` | Several pages, n counting from 1; effective with `DXFPAGE`, `DWGPAGE`, `PDFPAGES`, `PDFPAGESSCHEME` | page names | none |
| `DESTINATIONPATH` | Target directory. Graphic types: created when missing, with a folder of the project's name below it for the files. DXF and DWG types: optional, project directory by default; ignored together with `PAGENAMEn` (the scheme gives it) | path | see left |
| `FORMAT` | Picture format; only for the graphic types | `BMP`, `TIF`, `GIF`, `PNG`, `JPG` | `TIF` |
| `COLORDEPTH` | Colour depth of the picture; only for the graphic types | 1, 8, 16, 24, 32 | 24 |
| `IMAGEWIDTH` | Width in pixels; the height follows from the page proportions; only for the graphic types | pixels | 80 |
| `IMAGECOMPRESSION` | Compression of TIFF output; no effect on other formats; CCITT3, CCITT4 and RLE force colour depth 1 (a binary picture) | `LZW`, `RLE`, `CCITT3`, `CCITT4`, `NONE` | `NONE` |
| `BLACKWHITE` | Colour handling. Graphic types: 0 colour, 1 black and white (file size does not change). For the two PDF scheme types: 1 black and white, 2 grey scale, 3 white inverted (black and white where white graphics with colour numbers 8, 255, 263, 264 and 266 are turned black) | see left | 1 |
| `USEPAGEFILTER` | Use only pages passing the navigator filter; with `GRAPHICPAGE`, `DXFPAGE`, `DWGPAGE` when no page name is given | 0 or 1 | 0 |
| `EXPORTSCHEME` | Scheme for DXF, DWG and PDF output; empty or missing means the one used last; effective with the DXF, DWG and PDF scheme types | scheme name | last scheme |
| `USEZOOM` | PDF only: use a zoom window when jumping from navigation pages to a component, centring it | 0 or 1 | not stated |
| `ZOOMLEVEL` | Height in mm of the section shown after the jump (smaller is a stronger zoom); no effect when `USEZOOM` is 0 | 1 to 3500 | not stated |
| `USESIMPLELINK` | PDF only: 1 creates a simple link, 0 gives three-way jumps for all components | 0 or 1 | not stated |
| `FASTWEBVIEW` | PDF only: 1 turns on fast web display | 0 or 1 | not stated |
| `READONLYEXPORT` | PDF only: 1 write-protects the file | 0 or 1 | not stated |
| `USEPRINTMARGINS` | Use print margins in the PDF; effective with `PDFPAGE`, `PDFPAGES`, `PDFPROJECT` | 0 or 1 | 0 |
| `TARGET` | Export medium; effective with the DXF and DWG types. `FromSettings` takes the output directory from the scheme, `Disk` takes it from `DESTINATIONPATH`; omitting it means a storage medium, kept only for compatibility. Page types with `PAGENAMEn` force `FromSettings`. Case is ignored | `Disk`, `FromSettings` | see left |
| `LANGUAGE` | Languages of the output, codes such as `en_US`, several separated by commas without blanks; case sensitive; effective with the DXF, DWG and PDF scheme types; has no effect on texts set to a single fixed language, nor do alternative PDF start languages of the project settings | language codes | not stated |
| `EXPORTMODEL` | Also export the 3D models of the project's layout spaces; only with the two PDF scheme types; further 3D settings are in the scheme | 0 or 1 | not stated |

Picture formats and the colour depths the page lists per format: BMP 1, 4, 8, 16, 24, 32; TIF 1, 4, 8, 24, 32; GIF
irrelevant; PNG 1, 4, 8, 16, 24, 32; JPG 1, 4, 8, 16, 24, 32. The separate list of `COLORDEPTH` values (1, 8, 16, 24, 32)
omits 4; the two lists differ (not confirmed which governs).

Page selection: a page named by `PAGENAME` is the only one exported and `USEPAGEFILTER` is ignored; without a page name a
set filter limits the output to the filtered navigator pages, otherwise every page is output. For the DXF and DWG types
without `TARGET`, the output target comes from the settings and `DESTINATIONPATH` is ignored.

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/export.html)) differs from the help page in places. It lists the `TYPE` values from `PXFPROJECT` to `DXFDWGPPAGESSCHEME` but not the outdated PDF types, and has no `USEPAGEFILTER`. It says `USEPRINTMARGINS` acts only with `PDFPAGESSCHEME` and `PDFPROJECTSCHEME` (the help page names other PDF types; conflict, not confirmed which holds). For DXF and DWG with `PAGENAMEn`, `TARGET` is forced to `FromSettings`; the page also says that without `TARGET` the target comes from the settings and `DESTINATIONPATH` is ignored, while the `TARGET` row says an omitted value means disk (the page contradicts itself). For DXF and DWG the page selection works in two steps: the export scheme filters first, then the page names may restrict further; names outside the scheme filter are not exported. The DXF and DWG types call the `ExportDataExchange` action internally with a request to clear the target folder and a file-finished notice. EPJ export includes master data and leaves out connections by default. To export several pages of one page type as pictures, use `exportToGraphics`. A failed export raises a base exception.

### export3D (E-24-115)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_export3d.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | Output format of the layout spaces | `STEP`, `JT` | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `INSTALLATIONSPACENAME` | Layout space to export | name | none |
| `INSTALLATIONSPACENAMEn` | Several layout spaces, n counting from 1 | names | none |
| `STRUCTURE`, `STRUCTUREn` | Structure identifier of the layout space (pairs with the numbered name) | structure identifier | none |
| `DESTINATIONPATH` | Target directory, created if missing | path | none |
| `EXPORTSCHEME` | Scheme of the STEP export; empty or missing means the last one | scheme name | last scheme |
| `SEPARATEFILES` | With `STEP`: 1 writes each layout space to its own file; 0 writes files named from the layout space name property | 0 or 1 | not stated |
| `FILENAME` | File name; only with `JT` | file name | none |

If the layout space name is not unique and no structure identifier is given, all spaces of that name are output under the
same name.

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/export3d.html)): when no layout space is given, the entire project is exported. `FILENAME` acts only with `JT`, `SEPARATEFILES` only with `STEP`.

### ExportNCData (E-24-150)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_exportncdata.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `MachineType` | Kind of machine, required | 1 Steinhauer NC, 2 Rittal Perforex BC, 3 NC DXF, 4 drilling template, 5 Rittal Perforex LC, 6 copper NC, 7 copper DXF, 8 pipe bending | none |
| `MachineName` | Name of the machine as set up in the settings, required | text | none |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `USESELECTION` | Honour the current selection of the interface; usable only when `PROJECTNAME` is not given | 0 or 1 | 0 |
| `TargetDirectory` | Output directory, replacing the one of the settings | path | settings |
| `MaterialName` | Only for the Perforex machines and copper NC: the material taken from the machine settings for the export | material name | none |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/ExportNCData.html)) adds `TargetFile`: the output file name, used only when `MachineType` is 6 (copper NC); otherwise the default name applies. `MachineName` must exist in the settings under the company NC log branch of the machine type scheme. If `ProjectName` (full path with extension) is given, the project is loaded when needed and made active. `MaterialName` acts only for the two Perforex kinds and copper NC.

### exportProductionWiring (E-24-151)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_exportProductionWiring.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `MachineType` | Kind of machine, required | 1 Komax, 2 CadCabel, 4 Steinhauer PWA, 5 Metzner, 7 general wire parts list, 9 Rittal wire terminal WT | none |
| `MachineName` | Name of the machine as set up in the settings, required | text | none |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `USESELECTION` | Honour the interface selection; usable only when `PROJECTNAME` is not given | 0 or 1 | 0 |
| `TargetDirectory` | Output directory, replacing the path of the settings | path | settings |
| `FileName` | Output file name, replacing the one of the settings | name | settings |
| `LANGUAGE` | Language of the output, for example `en_US` | language code | not stated |
| `MultipleConnections` | 1 exports wires again that were exported before; 0 only those not yet exported | 0 or 1 | 0 |

The numbers 3, 6 and 8 are missing from the machine list of the page (not confirmed whether those kinds exist).

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/ExportProductionWiring.html)) lists two more machine kinds than the help page: 3 Schleuniger and 8 Averex (the page marks 8 as no longer used); the full list is 1, 2, 3, 4, 5, 7, 8, 9. `Language` defaults to `de_DE`. `FileName` is ignored for Komax and Steinhauer PWA, which use fixed names. `UseSelection` takes the selection of 3D connections and acts only without `ProjectName`.

### ExportSegmentsTemplate (E-24-119)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_exportsegmentstemplate.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `FILENAME` | Target file with path; must not be empty | file path | none |
| `DESCRIPTION` | Description stored in the file, a multi-language string | text | none |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/ExportSegmentsTemplate.html)) agrees.

### exportToGraphics (E-24-125)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_exporttographics.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | What is exported | `GRAPHICPROJECT`, `GRAPHICPAGE` | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `PAGENAME` | Page to export; only with `GRAPHICPAGE` | page name | none |
| `EXPORTSCHEME` | Graphic export scheme that supplies the defaults of the other optional parameters; empty or missing means the last one | scheme name | last scheme |
| `DESTINATIONPATH` | Directory for the picture files, created when missing; a project export adds a folder of the project's name | path | none |
| `FORMAT` | Picture format; same list as for `export`: BMP, TIF, GIF, PNG, JPG | format | scheme |
| `COLORDEPTH` | Colour depth | 1, 8, 16, 24, 32 | scheme |
| `IMAGEWIDTH` | Width in pixels | pixels | scheme |
| `IMAGECOMPRESSION` | TIFF compression; CCITT3, CCITT4, RLE force colour depth 1 | `LZW`, `RLE`, `CCITT3`, `CCITT4`, `NONE` | scheme |
| `BLACKWHITE` | Black and white output; size and format unchanged | 0 or 1 | 1 |
| `USEPAGEFILTER` | Only pages passing the navigator filter | 0 or 1 | 0 |

A page named by `PAGENAME` is exported alone and `USEPAGEFILTER` is ignored; without a page name and with the filter on,
only the filtered navigator pages go out.

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/exportToGraphics.html)) agrees.

### generate (E-24-085)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_generate.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | What is generated | `CONNECTIONS`, `CABLES` | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `CREATIONSCHEME` | Cable generation scheme; cables only | scheme name | last scheme |
| `NUMBERINGSCHEME` | Cable numbering scheme; cables only | scheme name | last scheme |
| `AUTOSELECTSCHEME` | Scheme for automatic cable selection; cables only | scheme name | last scheme |
| `REGENERATECONNS` | Regenerate the connections first; cables only | 0 or 1 | 1 |
| `KEEPOLDNAMES` | Keep the names of existing cables; cables only | 0 or 1 | 1 |
| `STARTVALUE` | Start value of the device tag counter; cables only | number | 1 |
| `STEPVALUE` | Step of that counter; cables only | number | 1 |
| `ONLYAUTOCABLES` | Select cables only for automatically generated ones; cables only | 0 or 1 | 1 |
| `REBUILDALLCONNECTIONS` | 1 rebuilds every connection, otherwise the existing ones are updated | 0 or 1 | not stated |
| `PAGENAME` | Page to update; connections only | page name | none |
| `USEPAGEFILTER` | Only pages passing the navigator filter, like switching the filter on in the interface; connections only | 0 or 1 | 0 |
| `PAGEFILTERNAME` | Name of the page filter; only connections on pages that filter lets through are updated; connections only | filter name | none |
| `PAGENAMEn` | Several pages to update, n counting from 1; connections only | page names | none |
| `SELn` | The same pages given by object ID; alternative to `PAGENAMEn`; connections only | object IDs | none |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/generate.html)) agrees with the above except that it does not list `REGENERATECONNS`.

### generatemacros (E-24-101)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_generatemacros.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `PAGENAMEn` | Pages to consider, n counting from 1 | page names | none |
| `INSTALLATIONSPACENAMEn` | Layout spaces to consider | names | none |
| `STRUCTUREn` | Structure identifier of each layout space (pairs with the numbered name) | structure identifier | none |
| `WINDOWMACRODIR` | Directory for window macros | path | none |
| `PAGEMACRODIR` | Directory for page macros | path | none |
| `FILTERSCHEME` | Filter scheme; an empty string means the last one | scheme name | last scheme |
| `OVERWRITE` | Overwrite mode; the values are not listed (not confirmed) | not stated | not stated |

Only projects whose project type property is "macro project" are taken into account.

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/generatemacros.html)): describes `OVERWRITE` only as overwriting existing files (values not stated). For preparing macros the page points to the action `PrepareMacros`.

### GraphicalLayerTable (E-24-078)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_GraphicalLayerTable.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | Direction | `IMPORT`, `EXPORT` | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `IMPORTFILE` | Layer configuration file to read (the page's example has the extension `.elc`) | file path | none |
| `EXPORTFILE` | Layer configuration file to write | file path | none |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/graphicallayertable.html)) agrees.

### import (E-24-126)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_import.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | What is imported | `PXFPROJECT` an EPJ project, `DXFDWGFILES` DXF or DWG drawings into macros, `DXFPAGE` a DXF drawing onto a page, `DWGPAGE` a DWG drawing onto a page, `PDFCOMMENTS` PDF comments into a project | not stated |
| `PROJECTNAME` | Project: required for `PDFCOMMENTS`, optional for the others (usual rule when omitted) | full file path | selected project (interface) |
| `IMPORTFILE` | The file to read (for `PXFPROJECT`, `DXFPAGE`, `DWGPAGE`, `PDFCOMMENTS`) | file path | none |
| `SOURCEPATH` | Directory holding the DXF or DWG files; only with `DXFDWGFILES` | path | none |
| `DESTINATIONPATH` | Directory that receives the imported projects and macros, created when missing; only with `DXFDWGFILES` | path | none |
| `IMPORTSCHEME` | DXF or DWG import scheme by name; empty or missing means the last one; with `DXFPAGE`, `DWGPAGE`, `DXFDWGFILES` | scheme name | last scheme |
| `PAGENAME` | Page that receives the drawing; with `DXFPAGE`, `DWGPAGE` | page name | none |
| `XSCALE`, `YSCALE` | Scale of the inserted drawing in X and Y; with `DXFPAGE`, `DWGPAGE` | number | 1 |
| `XOFFSET`, `YOFFSET` | Shift of the inserted drawing in X and Y; with `DXFPAGE`, `DWGPAGE` | number | 0 |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/import.html)) lists parameters the help page lacks, without saying for which `TYPE` they apply (not confirmed): `MACROPROJECT` (full path of a new macro project, extension `.elk`), `ONLYMACROPROJECT` (1 creates only macro projects, 0 also exports all macros of the created project to the macro folder; default 0), `CODEPAGE` (default 437), `DRIVE` (no description), `SOURCEMACROPATH` (uppercase; the macro lies below a drive path with the folders `EPLAN4` and `M`), `BALANCEARTICLES` (synchronise imported part data with the database; default 0), `GENERATEAUTOMATICCABLES` (default 0), `DESTINATIONFILE` (destination path with file name), `VERIFY` (run a project check after the import; default 0). `DESTINATIONPATH` for `DXFDWGFILES`: a value containing the folders `EPLAN4` and `P` creates that folder and imports the project there; any other value is the full project path and must end in the project file (`.elk`). A failed import raises a base exception.

### import3d (E-24-116)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_import3d.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | Kind of 3D data | `STEP` 3D data in STEP format, `DESIGNSPACE` design spaces as a STEP file, `JT` 3D data in JT format | not stated |
| `PROJECTNAME` | Project with full file path (the page does not mark it optional) | full file path | not stated |
| `IMPORTFILE` | The file to read | file path | none |
| `SCHEME` | Import scheme; empty or missing means the last one | scheme name | last scheme |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/import3d.html)) agrees.

### ImportPrePlanningData (E-24-120)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_importpreplanningdata.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `FILENAME` | The file to read | file path | none |
| `SCHEMENAME` | Scheme that assigns the external data fields to properties; required | scheme name | none |
| `TABLENAME` | For Excel: the sheet or data area to read | name | none |
| `DELIMITER` | For a text file: the column separator | character | none |
| `HEADER` | Excel only: 1 shows the sheet's column headings in the "external field" column of the assignment table | 0 or 1 | 0 |
| `TARGETNAME` | Object (full designation, property ID 44009) under which the data is inserted; empty means below the project name | designation | project name |
| `SKIPERRORS` | 1 does not abort on faults and messages | 0 or 1 | 1 |
| `OVERWRITE` | 1 overwrites pre-planning data of the same name | 0 or 1 | 1 |
| `UPDATEONLY` | 1 only updates existing structure segments and planning data | 0 or 1 | 0 |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/ImportPrePlanningData.html)) agrees; it calls `FILENAME` the target file though it is the file read, and names the property of `TARGETNAME` as `DMPLAOBJECT_FULLDESIGNATION`.

### ImportSegmentsTemplate (E-24-121)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_importsegmentstemplate.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `FILENAME` | Source file with path; must not be empty | file path | none |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/ImportSegmentsTemplate.html)) agrees.

### InsertModelViewAction (E-24-117)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_InsertModelViewAction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `LAYOUTSPACE` | Layout space the view is made for; required | name | none |
| `STRUCTURE` | Structure identifier; required when the layout space name is not unique in the project | structure identifier | none |
| `PAGENAME` | Complete name of the page that receives the view; required | page name | none |
| `X`, `Y` | Lower left corner of the view; required | coordinates | none |
| `DX`, `DY` | Width and height of the view; required | size | none |
| `VIEWNAME` | Name of the model view; required | text | none |
| `DESCRIPTION` | Description, a multi-language string | text | none |
| `ANGLE` | Rotation of the content | 1 quarter turn counterclockwise, 2 quarter turn clockwise | none |
| `SELECTIONSCHEME` | Selection scheme | name | none |
| `STYLE` | Display style | 0 wire frame, 1 hidden lines, 2 shaded, 3 hidden lines simplified, 4 shaded simplified | not stated |
| `ITEMLABELING` | Scheme for item labelling in the view | name | none |
| `VIEWPOINT` | Direction of view | 0 default, 1 below, 2 above, 3 left, 4 right, 5 front, 6 back, 7 SE isometric, 8 SW isometric, 9 NE isometric, 10 NW isometric | not stated |
| `ROOTELEMENTS` | Basic item of the view | not described | none |
| `SCALESETTING` | How the scale is set | 0 automatic, 1 fit, 2 manual | not stated |
| `SCALE` | The scale; needed when `SCALESETTING` is 2 | number | none |
| `OBJECTID` | Identifying name given to the new view | text | none |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/InsertModelViewAction.html)) adds `VIEWTYPE` (0 undefined, 1 cabinet, 2 EMI, 3 unfolding, 4 drill view) and states that `SELECTIONSCHEME` is used with the cabinet view type. `ROOTELEMENTS` is a list of values of the 3D function ID property (`FUNCTION3D_ID_RELATIVE`) of the 3D placements that become root elements, separated by a hash sign. `OBJECTID` is an output parameter: it returns the ID of the new view. The page marks `LAYOUTSPACE`, `PAGENAME`, `X`, `Y`, `DX`, `DY` mandatory and `STRUCTURE` mandatory when the layout space name is not unique; it does not mark `VIEWNAME` (the section above says required; not confirmed).

### label (E-24-112)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_label.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `CONFIGSCHEME` | Configuration scheme | scheme name | last configuration scheme |
| `FILTERSCHEME` | Filter scheme; when absent nothing is filtered | scheme name | last filter scheme |
| `SORTSCHEME` | Sorting scheme; when absent nothing is sorted | scheme name | the one named in the configuration scheme |
| `LANGUAGE` | Output language, for example `en_US` | language code | not stated |
| `DESTINATIONFILE` | File receiving the result, as `txt`, `xls` or `xml`; the format must match the extension set in the configuration scheme | file path | none |
| `RECREPEAT` | Repetitions per label, at least 1 | number | 1 |
| `TASKREPEAT` | Repetitions of the whole output, at least 1 | number | 1 |
| `SHOWOUTPUT` | Display the output file afterwards | 0 or 1 | 0 |
| `USESELECTION` | Respect the current selection of the interface | 0 or 1 | 0 |

Unlike the menu command, the action outputs the entire project and ignores the selection unless `USESELECTION` is set.

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/label.html)) differs: `RECREPEAT` and `TASKREPEAT` default to 0 (the section above says 1; not confirmed), `FILTERSCHEME` and `SORTSCHEME` default to the names in the configuration scheme (without them no filtering or sorting happens), `LANGUAGE` may be a pattern for all display languages, `DESTINATIONFILE` accepts `txt`, `xls`, `xlsx` and `xml` and project-property variables, and Excel must be installed for `.xls` output.

### masterdata (E-24-105)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_masterdata.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | The task | `UPDATEPROJECT` updates the master data of the project | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |

API page ([API 2027](https://www.eplan.help/en-us/Infoportal/Content/api/2027/masterdata.html)) agrees.

### MfExportRibbonBarAction (E-24-140)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_mfexportribbonbaraction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `FileName` | XML file to write, with path (marked optional by the page) | file path | not stated |

### MfImportRibbonBarAction (E-24-141)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_mfimportribbonbaraction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `FileName` | XML file to read, with path | file path | none |

### OpenWorkspaceAction (E-24-142)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xsvopenworkspaceaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Workspacename` | Workspace to open | string | none |
| `Silent` | Quiet mode for the call: no dialogs, error dialogs included | Boolean | not stated |

### partslist (E-24-106)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_partslist.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | The task | `IMPORT` bills of materials in, `EXPORT` bills of materials out, `IMPORTTOSYSTEM` into the parts management, `EXPORTFROMSYSTEM` out of the parts management, `DELETESTOREDPROPERTIES` remove saved properties from the project | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `IMPORTFILE` | File to read; `IMPORT` only | file path | none |
| `EXPORTFILE` | File to write, the extension is added; `EXPORT` only | file path | none |
| `FORMAT` | File format. For `IMPORT` and `EXPORT`: `XPalXmlExporter` or `XPalCSVConverter`; for `IMPORTTOSYSTEM`: `XPamImportXml`; for `EXPORTFROMSYSTEM`: `XPamExportXml` | see left | `XPalXmlExporter`, `XPamImportXml`, `XPamExportXml` respectively |
| `FIELDASSIGNMENTSCHEME` | Field assignment scheme for importing parts | scheme name | none |
| `MODE` | Import mode: 0 add new records only, 1 update existing records only, 2 update existing and add new; an invalid value falls back to 0 | 0, 1, 2 | 0 |
| `ADDITIONAL_LANGUAGE` | Only with `IMPORTTOSYSTEM`: 1 adds the file's values as further languages of multi-language properties; left out, the file replaces those values | 1 | left out |
| `CONFIGSCHEME` | Configuration scheme for deleting saved properties | scheme name | last configuration scheme |

### partsmanagementapi (E-24-107)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_partsmanagementapi.htm).

| `TYPE` value | Effect |
| --- | --- |
| `IMPORT` | import parts and other record kinds |
| `EXPORT` | export parts and other record kinds |
| `EXPORTPARTS` | list of parts with the requested properties |
| `EXPORTMANUFACTURERS` | list of manufacturers with the requested properties |
| `EXPORTCONSTRUCTIONS` | list of drilling patterns with the requested properties |
| `EXPORTCONNECTIONPATTERNS` | list of connection point patterns with the requested properties |
| `EXPORTACCESSORYLISTS` | accessory lists with the requested properties |
| `EXPORTACCESSORYPLACEMENTS` | accessory placements with the requested properties |

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `IMPORTFILE` | File to read; `IMPORT` only | file path | none |
| `EXPORTFILE` | File to write, extension added; `EXPORT` only | file path | none |
| `FORMAT` | File format: `XPamImportXml`, `XPamExportXml`, a user-defined format, or `IXPartsImportExportEdz` for `.edz` export and import | see left | `XPamExportXml` for `EXPORT`, `XPamImportXml` for `IMPORT` |
| `PARTNUMBER` | Part to export, by part number | text | none |
| `MANUFACTURER` | Address to export, by full name | text | none |
| `CONSTRUCTION` | Drilling pattern to export, by name | text | none |
| `CONNECTIONPOINTPATTERN` | Connection point pattern to export, by name | text | none |
| `ACCESSORYLIST` | Accessory list to export, by name | text | none |
| `ACCESSORYPLACEMENT` | Accessory placement to export, by name | text | none |
| `MODE` | Import mode, as in `partslist` | 0, 1, 2 | 0 |
| `ADDITIONAL_LANGUAGE` | Only with `IMPORT`; same meaning as in `partslist` | 1 | left out |
| `FILTERSCHEME` | Filter scheme that selects the parts to export | scheme name | empty |
| `PROPERTYIDn` | Property number of the nth filter pair | property ID | none |
| `PROPERTYVALUEn` | Value of the nth filter pair | value | none |

To export several records of one kind, number the parameter of that kind (`PARTNUMBER1`, `PARTNUMBER2`, and so on). The
property pairs let `EXPORTPARTS` select by property values; the page's example selects by two property numbers and their
values. Property numbers: [properties/](properties/).

### plcservice (E-24-091)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_plcservice.htm).

`TYPE` values: `BUSDATAEXPORT` (export PLC data), `BUSDATAIMPORT` (import PLC data), `GENERATEPLCSCHEMATIC` (generate a
schematic), `EXPORTADDRESSOVERVIEW` (address space assignment), `EXPORTASSIGNMENTLIST` (assignment list).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project with full file path (the page does not mark it optional) | file path | not stated |
| `LANGUAGE` | Language code; with `BUSDATAEXPORT`, `BUSDATAIMPORT`, `EXPORTASSIGNMENTLIST` | code | not stated |
| `CONVERTERID` | The PLC configuration program (converter); with `BUSDATAEXPORT`, `BUSDATAIMPORT`. List below | identifier | none |
| `CONFIGURATIONPROJECT` | Name of the PLC configuration project to export; with `BUSDATAEXPORT`, `EXPORTADDRESSOVERVIEW`, `EXPORTASSIGNMENTLIST` | name | none |
| `DESTINATIONFILE` | Target file of the export; same three types | file path | none |
| `SOURCEFILE` | Source file of the import; `BUSDATAIMPORT` only | file path | none |
| `OVERWRITE` | Overwrite an existing target file; `BUSDATAEXPORT` only | 0 or 1 | 0 |
| `FORMAT` | Format of the export file, optional; `BUSDATAEXPORT` only; values not listed | not stated | not stated |
| `EXPORTPORTSPECIFICINTERCONNECTION` | Export port-specific interconnection; `BUSDATAEXPORT` only | 0 or 1 | the current setting of the interface |
| `EXPORTACCESSORIES` | Export accessories; `BUSDATAEXPORT` only | 0 or 1 | the current setting of the interface |
| `EXPORTDRIVES` | Export drives; `BUSDATAEXPORT` only | 0 or 1 | the current setting of the interface |
| `EXPORTDEVICESPECIFICCONFIGURATIONVALUES` | Export device-specific configuration values; `BUSDATAEXPORT` only | 0 or 1 | the current setting of the interface |
| `IMPORTMATCH` | How imported objects are matched with project objects: 0 by internal object ID, 1 by identifying name (a comparison dialog may open to pick the function to update), 2 no matching, new functions for every object. A matched function has its properties updated; the rest become new functions. `BUSDATAIMPORT` only | 0, 1, 2 | not stated |
| `CONFIGFILE` | Configuration file for generating the schematic; `GENERATEPLCSCHEMATIC` only | file path | none |
| `SINGLELINEPAGES` | Generate single-line pages; `GENERATEPLCSCHEMATIC` only | 0 or 1 | 0 |
| `MULTILINEPAGES` | Generate multi-line pages; `GENERATEPLCSCHEMATIC` only | 0 or 1 | 0 |
| `OVERVIEWS` | Generate overview pages; `GENERATEPLCSCHEMATIC` only | 0 or 1 | 0 |
| `RACKOVERVIEWS` | Generate rack overview pages; `GENERATEPLCSCHEMATIC` only | 0 or 1 | 0 |
| `PLCSTATION` | PLC station to export; `EXPORTADDRESSOVERVIEW`, `EXPORTASSIGNMENTLIST` | name | none |
| `PLCCPU` | CPU to export; same two types | name | none |

The assignment-list example of the page also uses `ASSIGNMENTLISTFILENAME`, which the parameter table does not list
(not confirmed).

Converter identifiers of `CONVERTERID` (the program and the interface version the page states for each):

| Identifier | Program |
| --- | --- |
| `PlcDcExchangerBeckhoffTC3AML` | Beckhoff TwinCAT 3 (AR APC 1.1.0) |
| `PlcDcExchangerBoschAML` | Bosch Nexeed Automation (AR APC 1.0.0) |
| `PlcDcExchangerLogiCals3AML` | logi.cals logi.CAD 3 (AR APC 1.1.0) |
| `PlcDcExchangerMitsubishiAML` | Mitsubishi iQ Works (AR APC 1.0.0) |
| `PlcDcExchangerMitsubishi110AML` | Mitsubishi iQ Works (AR APC 1.1.0) |
| `PlcDcExchangerPhoenixContactAML` | Phoenix Contact PLCnext Engineer 2019 (AR APC 1.0.0) |
| `PlcDcExchangerRockwellArchitectAML` | Rockwell Automation Studio 5000 (AR APC 1.0.0) |
| `PlcDcExchangerSiemensTIA19AML` | Siemens SIMATIC STEP 7 TIA Portal 19 (AR APC 1.4.0) |
| `PlcDcExchangerSiemensTIA20AML` | Siemens SIMATIC STEP 7 TIA Portal 20 and, as the page lists it with the same identifier, 21 (AR APC 1.4.0); a typo on the page is likely (not confirmed) |
| `PlcDcExchangerSiemensTSTAML` | Siemens TIA Selection Tool (AR APC 1.1.0) |
| `PlcDcAMLExchangerGeneral` | PLC standard exchange format (AutomationML) |
| `PlcDcXMLExchangerABB` | ABB Automation Builder |
| `PlcDcXMLExchangerBandR` | B and R Automation Studio |
| `PlcDcXMLExchangerRexroth` | Bosch Rexroth Indra Works |
| `PlcDcXMLExchangerSchneider` | Schneider Unity Pro XL |
| `PlcDcXMLExchangerSiemens` | Siemens SIMATIC STEP 7 5.6 |
| `PlcDcXMLExchangerUniversal` | PLC standard exchange format |

### preparemacros (E-24-102)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_preparemacros.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `PAGENAMEn` | Pages to consider, n counting from 1 | page names | none |
| `GroupMacroBoxes` | Group macro boxes with their content | 0 or 1 | 1 |
| `GroupPageMacros` | Group the content of a page macro | 0 or 1 | 0 |
| `SetHandleActive` | Turn on the "activate handles" option of each macro | 0 or 1 | 0 |

Only projects whose project type property is "macro project" are taken into account.

### print (E-24-079)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_print.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | What is printed | `PROJECT`, `PAGES` | not stated |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `PRINTERNAME` | Printer | name | the computer's default printer |
| `PAGENAME` | Page to print | page name | none |
| `PRINTCOLLATE` | Collate copies | 0 or 1 | 1 |
| `PRINTREVERSE` | Reverse page order | 0 or 1 | 0 |
| `NUMBER` | Number of copies | number | 1 |
| `DESTINATIONFILE` | Print to a file with this path and name | file path | the printer |
| `USEPAGEFILTER` | Only pages passing the navigator filter | 0 or 1 | 0 |
| `PRINTCHANGEDPAGES` | Print changed pages only; values not listed | not stated | not stated |

A page named by `PAGENAME` is the only one printed and `USEPAGEFILTER` is ignored; otherwise the filter, when on, limits
the output to the filtered navigator pages and all pages print when it is off.

### ProjectAction (E-24-065)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xesprojectaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Project` | The project to use. The API page of [24b](24b-actions.md) calls this parameter `PROJECTNAME`; the two pages differ in the name (not confirmed which is right) | file path | none |
| `Action` | The action to run, its own parameters follow | action name | none |
| `NOCLOSE` | 1 leaves the project open afterwards | 1 | the project is closed |
| `OpenMode` | How the project is opened | `STANDARD` editable, several users may edit at once in multi-user operation; `READONLY`; `EXCLUSIVE` only for you, others cannot open it | not stated |

### projectmanagement (E-24-066)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_projectmanagement.htm).

| `TYPE` value | Effect |
| --- | --- |
| `READPROJECTINFO` | load project information from an XML file into the project |
| `PUBLISHSMARTPRODUCTION` | publish the project for the Smart Production product |
| `CREATESNAPSHOTCOPY` | make a snapshot copy of the project |
| `EXPORTPROPERTYPLACEMENTSSCHEMAS` | export the property arrangements of the project |
| `IMPORTPROPERTYPLACEMENTSSCHEMAS` | import property arrangements into the project |
| `REORGANIZE` | reorganise the project (also repairs many database faults, per the overview page) |
| `CORRECTPROJECTITEMS` | correct the project |
| `LOADDIRECTORY` | scan a directory for projects and read them into project management; alone or with the two directory parameters |

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | full file path | selected project (interface) |
| `FILENAME` | XML file to import, or the target of a Smart Production publication, or the target project of a snapshot copy; full path | file path | none |
| `SCHEME` | Scheme; only with `CREATESNAPSHOTCOPY`, `CORRECTPROJECTITEMS` | scheme name | none |
| `OVERWRITE` | Overwrite an existing arrangement scheme on import; only with `IMPORTPROPERTYPLACEMENTSSCHEMAS` | 0 or 1 | 0 |
| `EXTENDEDMODE` | Extended mode of the reorganisation; only with `REORGANIZE` | 0 or 1 | 0 |
| `PROJECTSDIRECTORY` | Directory to scan; empty or zero means the normal project directory | path | normal project directory |
| `SCANSUBDIRECTORIES` | Also scan subdirectories | 0 or 1 | 1 |

### ProjectOpen (E-24-067)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_projectopen.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Project` | The project to open (the page's example passes a full path) | file path | none |
| `OpenMode` | Editing mode, optional | `STANDARD` editable, several users may edit at once in multi-user operation; `READONLY`; `EXCLUSIVE` only for you, others cannot open it | not stated |

### RegisterCustomPropertyEditorAction (E-24-092)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_registercustompropertyeditoraction.htm).

Changes what happens when a property is edited in a property table: instead of the standard control, a `...` button
appears, and clicking it starts the registered action so that you can edit the value in your own dialog.

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PropertyId` | Property number of the property | property ID | none |
| `PropertyIndex` | Index of the property | number | none |
| `PropertyIdentName` | Identifying name of a user-defined property (used instead of the number) | text | none |
| `Action` | The action started to edit the property | action name | none |
| `Editable` | Whether the field itself can still be edited | 1 yes, 0 no | not stated |
| `Register` | Register or unregister | 1 registers, 0 unregisters | not stated |

The registered action receives a calling context with `PropertyId`, `PropertyIndex`, `PropertyIdentName`, `DbObjectId`
(object ID of the object that owns the property; for a multiple selection only the first) and `Value` (the shown string
or multi-language string). It returns `DialogModalResult` (1 for OK), `DialogModified` (1 for changed) and `Value` (the
new display value or multi-language string). Property numbers: [properties/](properties/).

### RegisterScript (E-24-058)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_registerscript.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `ScriptFile` | Script with full path, C# (`.cs`) or VB.NET (`.vb`) | file path | none |
| `RegisterAgain` | Allow registering the script again | 0 or 1 | not stated |
| `ShowDecider` | Ask whether to register again; ignored when `RegisterAgain` is 1 | 0 or 1 | not stated |

### Renumber (E-24-149)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_renumber.htm).

`TYPE` values: `DEVICES`, `PAGES`, `TERMINALS`, `CABLES`, `CONNECTIONS`. Most parameters copy a setting of the numbering
dialog of the same name; each applies only to the types named in the third column.

| Parameter | Meaning | Applies to | Values | Default |
| --- | --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | all | file path | selected project (interface) |
| `USESELECTION` | Respect the current selection of the interface; usable only when `PROJECTNAME` is not given | all | 0 or 1 | 0 |
| `FILTERSCHEME` | Filter scheme; when the parameter is absent no filtering takes place | `DEVICES` | name | last filter scheme |
| `CONFIGSCHEME` | Numbering scheme | `DEVICES`, `TERMINALS`, `CABLES`, `CONNECTIONS` | name | last numbering scheme |
| `STARTVALUE` | Start value | `DEVICES`, `PAGES`, `TERMINALS`, `CABLES` | number | 1 |
| `STEPVALUE` | Increment | `DEVICES`, `PAGES`, `TERMINALS`, `CABLES` | number | 1 |
| `POSTNUMERATE` | Renumber the devices flagged with a question mark | `DEVICES`, `TERMINALS` | 0 or 1 | 0 for devices, 1 for terminals |
| `ALSONUMERATEDBYPLC` | Also number those controlled by a PLC | `DEVICES`, `TERMINALS` | 0 or 1 | 0 |
| `PERMITSORTCHANGE` | Allow the sort order to change | `TERMINALS` | 0 or 1 | 0 |
| `FILLGAPS` | Fill gaps | `TERMINALS` | 0 or 1 | 0 |
| `IDENTIFIER` | Identifier pattern such as one with a trailing star; every device of the project that matches is renumbered, whether or not `USESELECTION` is set | `DEVICES` | text | none |
| `NUMERATECABLES` | Also number cables whose device tag contains source or target | `DEVICES` | 0 or 1 | 0 |
| `STRUCTUREORIENTED` | Number per structure identifier; off numbers the pages consecutively | `PAGES` | 0 or 1 | 0 |
| `KEEPINTERVAL` | With `STARTVALUE`: keep the spacing between the selected pages so the block moves by a shift; the step cannot be entered then | `PAGES` | 0 or 1 | 0 |
| `KEEPTEXT` | Keep the alphabetic part of the page name (off deletes it) | `PAGES` | 0 or 1 | 0 |
| `SUBPAGES` | Treatment of subpages | `PAGES` | 0 keep as they are, 1 renumber consecutively from 1 with step 1, restarting at every new main page, 2 turn into main pages and renumber | not stated |
| `PREFIX` | Prefix setting | `TERMINALS` | 0 or 1 | 0 |
| `SUFFIX` | Suffix setting | `TERMINALS` | 0 or 1 | 0 |
| `SEQUENCE` | Order of numbering | `TERMINALS` | 0 as the sorting of the terminal strip or plug navigator, 1 by page, 2 by cable, 3 by level | not stated |
| `EXTENT` | What is numbered | `TERMINALS` | 0 only the selected terminals or pins, 1 all of the selected strips or plugs | not stated |
| `POTENTIAL_N` | Handling of N terminals or pins | `TERMINALS` | 0 leave alone, 1 leave alone but count them in the sequence, 2 number them | not stated |
| `POTENTIAL_PE` | Handling of PE and PEN terminals or pins | `TERMINALS` | 0, 1, 2 as for N | not stated |
| `POTENTIAL_SH` | Handling of SH (shield) terminals or pins | `TERMINALS` | 0, 1, 2 as for N | not stated |
| `MULTIPLETERMINALS` | Terminals allowed to share a designation | `TERMINALS` | 0 leave alone, 1 give equal designations the same number, 2 give each its own number | not stated |
| `KEEPALPHA` | Terminals with letters in the designation | `TERMINALS` | 0 ignore them, 1 keep the letters and renumber the first numeric part (a purely alphabetic designation gets the new number appended), 2 renumber all and overwrite the old designation | not stated |
| `KEEPEXISTING` | Keep existing cable device tags: off renumbers all cables, on only newly generated or copied cables (those with the question mark in the identifier) | `CABLES` | 0 or 1 | 0 |
| `KEEPIDENTIFIER` | Off overwrites cable identifiers with those of the numbering identifier set; on renumbers existing cables and reassigns only the counters, dropping a leading question mark | `CABLES` | 0 or 1 | 0 |
| `STARTVALUE_n` | Start value of connection group n | `CONNECTIONS` | number | 1 |
| `STEPVALUE_n` | Increment of connection group n | `CONNECTIONS` | number | 1 |
| `GROUP_n` | Connection group n; the meaning of the value is not explained (not confirmed) | `CONNECTIONS` | not stated | none |
| `OVERWRITE` | Overwrite mode | `CONNECTIONS` | 0 all connection definition points that can carry a designation, 1 all except those marked as set manually, 2 none (already designated connections stay) | not stated |
| `AVOIDIDENTICALDESIGNATIONS` | Where identical designations are avoided | `CONNECTIONS` | 0 in the whole project, 1 within the selection, 2 nowhere, 3 within a counter reset range (structure or page; affects counters, not subcounters) | not stated |
| `VISIBILITY` | Visibility of the designations | `CONNECTIONS` | 0 all visible (also hidden ones), 1 unchanged, 2 visible once per page and range (first graphically, others off) | 1 |
| `MARKASMANUAL` | Mark designations as set manually; values not listed | `CONNECTIONS` | not stated | not stated |

### reports (E-24-113)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_reports.htm).

| Parameter | Meaning | Applies to `TYPE` | Values | Default |
| --- | --- | --- | --- | --- |
| `TYPE` | The task: `PROJECT` generate all project reports, `UPDATEPROJECT` update the whole project, `PAGES` update all reports of the same type as the pages given (only that report type), `UPDATEMODELVIEWPAGES` update model views on the given pages, `CREATEMODELVIEWS`, `CREATECOPPERUNFOLDS`, `CREATEDRILLINGVIEWS` generate those views | | see left | not stated |
| `PROJECTNAME` | Project, as usual | all | file path | selected project (interface) |
| `PAGENAME` | One report page to update | `PAGES`, `UPDATEMODELVIEWPAGES` | page name | none |
| `USEPAGEFILTER` | Use only pages passing the navigator filter, as switching the filter on in the interface | same two | 0 or 1 | 0 |
| `PAGEFILTERNAME` | Name of the page filter | same two | name | none |
| `PAGENAMEn` | Several pages, n counting from 1 | same two | page names | none |
| `SELn` | The same pages by object ID; alternative to `PAGENAMEn` | same two | object IDs | none |
| `TEMPLATEn` | Templates used to generate report pages | `CREATEMODELVIEWS`, `CREATECOPPERUNFOLDS`, `CREATEDRILLINGVIEWS` | names | none |
| `REPLACEEXISTING` | Replace existing model views, copper unfolds or drilling views | same three | 0 or 1 | not stated |

### restore (E-24-068)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_restore.htm).

| Parameter | Meaning | Applies to | Values | Default |
| --- | --- | --- | --- | --- |
| `TYPE` | What is restored | | `PROJECT`, `MASTERDATA` | not stated |
| `PROJECTNAME` | Project to restore, with path | `PROJECT` | file path | not stated |
| `ARCHIVENAME` | Archive to restore | both | file path (the examples give full paths) | none |
| `DESTINATIONPATH` | Where the data is restored | `MASTERDATA` | path | none |
| `UNPACKPROJECT` | Unzip a zipped project; set to 1 only for zipped projects | `PROJECT` | 0 or 1 | 0 |
| `MODE` | 0 restores without the project information file, 1 includes it | `PROJECT` | 0 or 1 | 0 |

### SaveWorkspaceAction (E-24-143)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xsvsaveworkspaceaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Workspacename` | Name under which the workspace is saved | string | none |
| `Silent` | Quiet mode for the call, all dialogs suppressed | Boolean | not stated |

### search (E-24-144)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_search.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | Search range | `DEVICETAG` by device, `ALLPROPERTIES`, `TEXTS`, `PAGEDATA`, `PROJECTDATA` | not stated |
| `PROJECTNAME` | Project, as usual | file path | selected project (interface) |
| `SEARCHITEM` | The text searched for | text | none |
| `CASESENSITIVE` | Match case | 0 or 1 | last value set in the interface |
| `WHOLETEXT` | Whole texts only | 0 or 1 | last value set in the interface |
| `LOGICPAGES` | Search logic pages | 0 or 1 | last value set in the interface |
| `GRAPHICPAGES` | Search graphical pages | 0 or 1 | last value set in the interface |
| `EVALUATIONPAGES` | Search report pages | 0 or 1 | last value set in the interface |
| `NOTPLACEDFUNCTIONS` | Search unplaced functions | 0 or 1 | last value set in the interface |
| `FILTERSCHEME` | Function filter scheme; only data matching it is searched | scheme name | no filter |

The results appear in the search results dialog only when the searched project is the one currently open.

### selectionset (E-24-145)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_selectionset.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | What to read | `PROJECT` the current project, `PROJECTS` the selected projects, `PAGES` the selected pages, `LAYOUTSPACES` the selected layout spaces | not stated |

The answer comes back in the calling context under the parameter named `PROJECT`, `PROJECTS`, `PAGES` or `LAYOUTSPACES`.
Projects are full paths with extension, several separated by a semicolon; pages and layout spaces are names separated by
a semicolon.

### SetProjectLanguage (E-24-135)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xessetprojectlanguageaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Full project name; the project must be open (from the Windows command line run `ProjectAction` first) | file path | none |
| `DISPLAY` | Displayed languages, several separated by a semicolon | language codes such as `en_US` | none |
| `VARIABLE` | The single (variable) displayed language, by language code or by index of the displayed language such as `03_03`; the index form only works for the first five displayed languages (`05_05` is the highest) | code or index | none |
| `SOURCE` | Source language | language code | none |

The action does not translate texts; it only changes which languages are shown. For a write-protected project the change
is temporary and not saved.

### subprojects (E-24-069)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_subprojects.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | The task | `FILEOFF` file off a subproject, `STORE` store a subproject | not stated |
| `PROJECTNAME` | Project, as usual; it must be open in exclusive mode for filing off or storing | file path | selected project (interface) |
| `DESTINATIONPATH` | Target directory | path | `$(MD_PROJECTS)` |
| `SPNR` | Subproject number | number | none |
| `EXPANDONLY` | Only expand the subproject | not stated | no |

### SwitchProjectType (E-24-070)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_switchprojecttype.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | file path | selected project (interface) |
| `PROJECTTYPE` | New value of the project type property | 1 schematic project, 2 macro project | the other of the two types |

### synchronize (E-24-123)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_synchronize.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `TYPE` | The task | `MULTILINE`, `SINGLELINE`, `OVERVIEW` (synchronise the data of that representation), `SYSTEMPARTSTOPROJECT` (add system parts to the project), `PARTSTOSYSTEM` (add the project's parts to the system master data) | not stated |
| `PROJECTNAME` | Project, as usual | file path | selected project (interface) |
| `STOREMODE` | Only with `SYSTEMPARTSTOPROJECT`: 0 adds new parts only, 1 overwrites existing parts only, 2 overwrites existing parts and adds new ones | 0, 1, 2 | 0 |

### Topology (E-24-088)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_Topology.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | file path | selected project (interface) |
| `TYPE` | The task | `RouteConnections` routes the selected topology connections, `CreateFunctions` generates topology functions automatically | not stated |

### translate (E-24-136)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_translate.htm).

| Parameter | Meaning | Applies to `TYPE` | Values | Default |
| --- | --- | --- | --- | --- |
| `TYPE` | The task: `TRANSLATEPROJECT`, `TRANSLATEPAGES`, `REMOVELANGUAGE` (remove a language entry), `EXPORTMISSINGTRANSLATIONS` (missing-word list), `IMPORTTOTRANSDB` (dictionary in), `EXPORTFROMTRANSDB` (dictionary out) | | see left | not stated |
| `PROJECTNAME` | Project, as usual | all | file path | selected project (interface) |
| `IMPORTFILE` | Dictionary file to read | `IMPORTTOTRANSDB` | file path | none |
| `EXPORTFILE` | File for the missing-word list | `EXPORTMISSINGTRANSLATIONS` | file path | none |
| `CONVERTER` | Converter used as input and output format | `EXPORTMISSINGTRANSLATIONS`, `IMPORTTOTRANSDB`, `EXPORTFROMTRANSDB` | converter name | `XTrLanguageDbXmlConverterImpl` (native XML) for `EXPORTFROMTRANSDB`; `XTrLanguageDbXml2TabConverterImpl` for the other two |
| `LANGUAGE` | Translation language such as `fr_FR`; several for removal separated by commas | all language tasks | code | none |
| `USEPAGEFILTER` | Only pages passing the filter, as switching the filter on in the interface | `TRANSLATEPAGES` | 0 or 1 | 0 |
| `PAGEFILTERNAME` | Name of the page filter | `TRANSLATEPAGES` | name | none |
| `PAGENAME` | One page to translate | `TRANSLATEPAGES` | page name | none |
| `PAGENAMEn` | Several pages, n counting from 1 | `TRANSLATEPAGES` | page names | none |
| `SELn` | The same pages by object ID; alternative to `PAGENAMEn` | `TRANSLATEPAGES` | object IDs | none |

The source language of a project cannot be removed. The page's missing-word example names a converter `XE5LanguageDbXmlConverterImpl`
that is not among the defaults above (not confirmed what it is).

### UnregisterScript (E-24-059)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_unregisterscript.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `ScriptFile` | Script with full path, `.cs` or `.vb` | file path | none |

### UpdateSegmentsFilling (E-24-089)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_UpdateSegmentsFilling.htm), [overview](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_eplanaktionen.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project, as usual | file path | selected project (interface) |

The overview page says the action fills the fill capacity property (ID 20332) of all manual routing paths of the project,
which tells you how much room is left in them.

### XAfActionSetting (E-24-071)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xafactionsetting.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `set` | Name of the setting (user, station or company setting) | setting path such as `USER.SYSTEM.GUI.SHOW_PROPERTY_NR` | none |
| `Index` | Index of the setting | number | 0 |
| `value` | New value | the setting's type | none |

### XAfActionSettingProject (E-24-072)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xafactionsettingproject.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Project` | Target project | file path | the selected project |
| `set` | Name of the project setting, for example `MacrosGui.InsertMacrobox` | setting path | none |
| `Index` | Index of the setting | number | 0 |
| `value` | New value | the setting's type | none |

### XAMlExportProductionData2RASCenterAction (E-24-152)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xamlexportproductiondata2rascenteraction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `ProjectPath` | Project to export; it must already be open in the installed solution | file path | the current project |
| `FileName` | Full path and name of the file to write | file path | a dialog asks |
| `DatabaseId` | Project ID, optional; when empty `ProjectPath` counts | number | none |
| `WholeProject` | Export the whole project or only the selected objects; values not listed | not stated | not stated |
| `ConfigScheme` | Configuration scheme | scheme name | last configuration scheme |

If the target file exists, a dialog asks whether to overwrite it.

### XCabCalculateEnclosureTotalWeightAction (E-24-118)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xcabcalculateenclosuretotalweightaction.htm), [overview](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_eplanaktionen.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `ProjectName` | Project; if it is not open it is opened for the run and closed again | file path | the open project |
| `DatabaseId` | Project ID; the project must be open first; ignored when `ProjectName` is given | number | the open project |
| `CabinetTotalWeight` | Total weight of one enclosure | number | none |

The overview page says the result goes into the total weight property (ID 36108) of the part placement of each enclosure.

### XCCreateGravingtextAction (E-24-090)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xccreategravingtextaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Complete` | 0 or absent shortens the text to the VASS convention, dropping leading structure identifiers that source and target share (starting at the left); 1 keeps the shared location designations | 0 or 1 | 0 |

The text is built from the device tags of the cable's source and target.

### XCMRemoveUnnecessaryNDPsAction (E-24-086)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_XCMRemoveUnnecessaryNDPsAction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Quiet` | 1 shows no messages | 1 | not stated |

### XCMUserToolAction (E-24-154)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_XCMUserToolAction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `command` | The executable with full path | file path | none |
| `arguments` | Arguments handed to the program, for example the file it should open | text | none |
| `ExecuteInFolder` | Working directory of the program | path | none |

### XDLInsertDeviceAction (E-24-081)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xdlinsertdeviceaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PartNr` | Part number | text | none |
| `PartVariant` | Part variant | number | none |
| `ProjectId` | Project ID | number | none |
| `PropertyIndex` | Index of the project parts, to be reduced to 1 to 50; 0 shows no project part | 0 to 50 | none |

### XEGActionInsertSymRef (E-24-083)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xegactioninsertsymref.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `SymbolLibName` | Symbol library holding the symbol | name | none |
| `SymbolId` | Number of the symbol | number | none |
| `VariantId` | Variant number, if the symbol has variants | number | none |
| `FctDefTag` | Identifier of the function definition used to find the symbol | text | none |
| `Placementmode` | Representation type used to find the symbol | `all` multi-line, `single` single-line, `paircrossreference`, `overview`, `graphics`, `processandinstdiagram` P and I diagram, `cabling` topology, `functional` | none |
| `SymbolType` | Symbol type used to find the symbol | identifier | none |
| `CustomSymbols` | Name of the project setting that loads a customer-specific symbol | text | none |

The action needs a main window. When the symbol is not found, the symbol selection dialog opens.

### Property actions (E-24-093 to E-24-098)

Sources: [XEsGetPagePropertyAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xesgetpagepropertyaction.htm),
[XEsGetProjectPropertyAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xesgetprojectpropertyaction.htm),
[XEsGetPropertyAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xesgetpropertyaction.htm),
[XEsSetPagePropertyAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xessetpagepropertyaction.htm),
[XEsSetProjectPropertyAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xessetprojectpropertyaction.htm),
[XEsSetPropertyAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xessetpropertyaction.htm).

The six pages carry the same four parameters. The get actions work on the selected page, the selected project or the
selected object of the graphical editor (E-24-093, E-24-094, E-24-095); the set actions write to the selected pages, the
selected project or the selected objects (E-24-096, E-24-097, E-24-098).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PropertyId` | Property number of the property | property ID, see [properties/](properties/) | none |
| `PropertyIdentName` | Identifying name of a user-defined property, as its author assigned it (used instead of the number) | text | none |
| `PropertyIndex` | Index of the property | number, usually 0 | none |
| `PropertyValue` | For the get actions the value read (an output); for the set actions the new value | text | none |

### XEsUserPropertiesExportAction (E-24-099)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xesuserpropertiesexportaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `XMLFile` | XML file to write, with full path | file path | none |
| `Project` | Project whose user-defined properties are exported, complete name | file path | none |

### XEsUserPropertiesImportAction (E-24-100)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xesuserpropertiesimportaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `XMLFile` | XML file to read, with full path | file path | a file selection dialog opens |
| `Project` | Project that receives the properties | file path | the current project, or a file dialog |
| `Overwrite` | Per the page, 0 overwrites user-defined properties of the same name; the stated default is 1, which opens a query dialog | 0 or 1 | 1 (query dialog) |

### XGedStartInteractionAction (E-24-147)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xgedstartinteractionaction.htm).

The one parameter of the action itself is `Name`, the interaction to start; everything else is a parameter of that
interaction, written `/name:value`. A value of `?` on a line means "leave this property as it is", and such parameters may
be left out. Interactions:

| `Name` | What it does |
| --- | --- |
| `XGedIaFormatDefPoints` | set the graphic format of connection definition points and potential definition points |
| `XGedIaFormatGraphic` | set the format of graphical elements |
| `XGedIaFormatSymbol` | set the format of components (device symbols) |
| `XGedIaFormatText` | set the format of texts |
| `XMIaInsertMacro` | insert a macro into the current project |

The format interactions set exactly the properties a user would set on the Display, Format and Connection graphic tabs of
the property dialogs. The help suggests assigning them as commands of a user-made ribbon group. Lengths are in mm or in
inches; a comma may serve as decimal sign in the page's example.

Shared value lists:

- Colour (`color`): 0 black, 1 red, 2 yellow, 3 green, 4 cyan, 5 blue, 6 magenta, 7 black, 8 white, 9 light grey, 252 dark
  grey, 253 grey, -16002 from layer; other values from 0 to 256 are possible and show in the colour dialog's tooltip.
- Line type (`type`): 0 solid, 1 dashed, 2 dotted, 3 dash-dot, 4 dash-dot-dot, 5 dash with two short dashes, 26 long
  dash-dot, -16002 from layer.
- The value -16002 means "from layer" for widths, pattern lengths and font sizes too.
- Visibility (`visible`): 0 invisible, 1 visible, 2 from layer.
- Text alignment (`justification`): 1 upper left, 2 upper centre, 3 upper right, 4 centre left, 5 middle, 6 centre right,
  7 bottom left, 8 bottom centre, 9 bottom right, 10 baseline left, 11 baseline centre, 12 baseline right, 13 special left
  and 15 special right (path function texts in DIN and USA projects), 14 special centred (kept only for compatibility
  with EPLAN 5), 16 JIC special left, 17 JIC special centre (compatibility only), 18 JIC special right (path function
  texts in JIC projects).
- Angle (`angle`): counterclockwise degrees from the X axis, one of 0, 45, 90, 135, 180, -45, -90, -135; the degree sign
  is optional.
- Font (`font`): 0 to 9 stand for fonts 1 to 10 of the company settings (graphical editing, fonts).
- Language (`language`): `AllLanguagesColumn` all displayed languages side by side, `AllLanguagesRow` one under another,
  `OneLanguageVariable` one variable language, or a code such as `de_DE`.
- Text box (`showtextbox`): 0 none, 1 rectangle, 2 ellipse, 3 from layer; the text interaction adds 4 for an oval.
- Fit to alignment box (`adjustframe`): 1 do not fit, 16 fixed width and never hyphenate, 32 fixed height and never
  hyphenate, 64 hyphenate, 80 fixed width and hyphenate, 128 remove breaks, 144 fixed width, never hyphenate, remove
  breaks, 208 fixed width, hyphenate, remove breaks.

Parameters per interaction:

| Interaction | Parameters |
| --- | --- |
| `XGedIaFormatDefPoints` | `width` line thickness; `color`; `type` line type; `patternlength` |
| `XGedIaFormatGraphic` | `width`; `color`; `type`; `patternlength`; `lineendstyle` (0 round, 1 rectangular, 2 flat, 32 from layer); `visible`; `filled` (0 no, 1 yes); `rounded` (rectangles only, 0 no, 1 yes); `radius` (corner radius of a rounded rectangle); `transparency` (3D object in a layout space, 0.0 to 1.0 where 1.0 is fully transparent, or `bylayer`) |
| `XGedIaFormatSymbol` | `language` (the page lists it twice, once as on the Format tab and once as on the Display tab); `height` font size; `color`; `justification`; `angle`; `font`; `visible`; `bold`, `italic`, `underline` (0 normal, 1 on); `showtextbox`; `sizefromsettings` (0 off, 1 on); `leaderline` (0 off, 1 on); `setframeactive` (alignment box settings, 0 off, 1 on); `showframe` (0 hide, 1 show); `framewidth`, `frameheight`; `adjustframe`; `propertyId` (5-digit property number: limits the changes to the texts of that one property, otherwise all placed property texts change); `propertyIndex` (usually 0); `linespacing` (1 single, 2 double); `paragraphspacing`; `layer` (layer name) |
| `XGedIaFormatText` | `language`; `height`; `color`; `justification`; `angle`; `font`; `visible`; `bold`; `italic`; `underline`; `showtextbox`; `setframeactive`; `showframe`; `framewidth`; `frameheight`; `adjustframe`; `sizefromsettings`; `leaderline`; `donttranslate` (1 do not translate automatically, 0 translate); `linespacing`; `layer` |
| `XMIaInsertMacro` | `filename` (macro to insert; a macro selection dialog opens when empty); `variant` (0 to 15 for variants A to P); `RepresentationType` (1 multi-line, 2 single-line, 3 pair cross-reference, 4 overview, 5 graphic, 6 panel layout, 7 P and I diagram, 8 multi-line fluid, 9 topology, 10 3D mounting layout, 11 functional, 12 pre-planning, 13 function overview of fluid power) |

### XGedUpdateMacroAction (E-24-103)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xgedupdatemacroaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `ProjectName` | Project with full path; if it is not open, the action opens it and closes it afterwards | file path | none |
| `AutoAssignLastUsedRecord` | Automatically give several placeholders the last value set used | not stated | not stated |

Without a project the action works on the object selected in the graphical editor, which must be a macro box or an object
that belongs to one.

### XMActionDCCommonExport (E-24-127)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_XMActionDCCommonExport.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `DATABASEID` | Project ID; when empty `PROJECTNAME` counts | number | none |
| `PROJECTNAME` | Project with full path | file path | none |
| `COMPLETEPROJECT` | Export the whole project, not just the selection | 0 or 1 | not stated |
| `CONFIGSCHEME` | Configuration scheme; without one a query dialog opens | scheme name | last scheme (dialog if none given) |
| `LANGUAGE` | Output language such as `en_US` | code | not stated |
| `DESTINATION` | Target file, `txt`, `xls` or `xml`, matching the extension set in the scheme | file path | none |
| `EXECUTIONMODE` | Output type | 0 export, 1 export and start the application, 2 edit in an external application and reload | not stated |
| `IMMEDIATEIMPORT` | Skip the question whether to import after editing; only with `EXECUTIONMODE` 2 | 0 or 1 | 0 |

### XMActionDCImport (E-24-128)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xmactiondcimport.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `ProjectLink` | Project with full path | file path | none |
| `DataConfigurationFile` | The data configuration file, extension `.edc` | file path | none |
| `ProgressTitle` | Title of the progress bar, optional | text | not stated |

The import changes properties of functions, pages or connections. The page names the export under File, Export, project
data, external editing, properties as a way to produce such a file.

### XMDeleteReprTypeAction (E-24-104)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xmdeletereprtypeaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `RepresentationType` | The representation type to remove | 0 neutral, 1 multi-line, 2 single-line, 3 pair cross-reference, 4 overview, 5 graphic, 6 panel layout, 7 P and I diagram, 8 multi-line fluid, 9 topology, 10 3D mounting layout, 11 functional | none |
| `Source` | Files to change, name with or without path; the extension may hold placeholders | file name or pattern | none |
| `Destination` | Directory the changed macros are saved to | path | none |

With only `RepresentationType` given, a dialog first selects the macros and a second one the target directory.

### XMExportConnectionsAction (E-24-129)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xmexportconnectionsaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `DatabaseId` | Project ID; when empty `ProjectName` counts | number | none |
| `ProjectName` | Project with full path | file path | none |
| `CompleteProject` | Export all connections, not just the selected ones | 0 or 1 | not stated |
| `ConfigScheme` | Configuration scheme | scheme name | last configuration scheme |
| `Language` | Output language such as `en_US` | code | not stated |
| `Destination` | Target file, `txt`, `xls` or `xml`, matching the extension set in the scheme | file path | none |
| `ExecutionMode` | 0 export, 1 export and start the application, 2 edit in an external application and reload | 0, 1, 2 | not stated |
| `ImmediateImport` | After editing, a query asks whether to import; only with `ExecutionMode` 2 | 0 or 1 | 0 |
| `IncludeGraphicalConnections` | Output graphical connections too | 0 or 1 | 0 |

### XMExportDCArticleDataAction (E-24-108)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xmexportdcarticledataaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `COMPLETEPROJECT` | Export the whole parts database, not just the selection | 0 or 1 | 0 |
| `CONFIGSCHEME` | Configuration scheme; without one a query dialog opens | scheme name | dialog |
| `LANGUAGE` | Output language such as `en_US` | code | not stated |
| `DESTINATION` | Target file, `txt`, `xls` or `xml`, matching the extension set in the scheme | file path | none |
| `EXECUTIONMODE` | 0 export, 1 export and start the application, 2 edit in an external application and reload | 0, 1, 2 | not stated |
| `IMMEDIATEIMPORT` | Skip the question whether to import after editing; only with `EXECUTIONMODE` 2 | 0 or 1 | 0 |

### XMExportFunctionAction (E-24-130) and XMExportPagesAction (E-24-132)

Sources: [XMExportFunctionAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xmexportfunctionaction.htm),
[XMExportPagesAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xmexportpagesaction.htm).

The two actions have the same parameters as `XMExportConnectionsAction` ([E-24-129](#xmexportconnectionsaction-e-24-129))
except the last one: they export functions or pages, and `IncludeGraphicalConnections` does not appear. `CompleteProject`
exports all functions or all pages of the project instead of the selected ones. The other parameters are `DatabaseId`,
`ProjectName`, `ConfigScheme`, `Language`, `Destination`, `ExecutionMode` and `ImmediateImport`, with the same values and
defaults.

### XMImportDCArticleDataAction (E-24-109)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xmimportdcarticledataaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `DATACONFIGURATIONFILE` | File to import (the page's example spells the name `DataConfigurationFile`) | file path | none |
| `PROGRESSTITLE` | Title of the progress bar | text | not stated |
| `SHOWIMPORTMESSAGES` | Show the import message with the number of added parts | 0 no dialog, 1 dialog | dialog |
| `IMPORTMODE` | 0 add new records only, 1 update existing records only, 2 update existing and add new | 0, 1, 2 | records are updated; a query asks whether to create new ones if the file has any |
| `IDENTIFYBYNAMEINSTEADOFID` | How records are matched | 0 by object ID, 1 by name | 0 |

Identification: matching by object ID suits data exported from the parts management, edited and imported into the same
database; identifying names such as the part number may then change as long as they stay unique. Matching by name suits
data from another system, which has no object IDs; the spreadsheet must still carry an object ID in its first column,
because that number says what kind of record the row is.

Record types of the first column: 117 part, 156 drilling pattern, 157 connection point pattern, 213 accessory list,
226 accessory placement, 135 address. Sub-records have no identifying name and are named in the second column:

| Owner | Sub-record types |
| --- | --- |
| part (117) | 99 function template, 85 module or assembly item, 224 drilling pattern (manufacturing), 215 accessories, 242 safety-related values |
| drilling pattern (156) | 158 drilling pattern position |
| connection point pattern (157) | 159 connection point pattern position |
| accessory list (213) | 214 accessory list position |
| accessory placement (226) | 227 accessory placement position |

A sub-record is written as its own type number followed by the owner type and the index in brackets, for example a
function template in the first line of a part's function template tab; sub-records follow their owner directly in the file.

### XPamsDeviceSelectionAction (E-24-082)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xpamsdeviceselectionaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project; opened for the run and closed again when not open | file path | none |
| `MODE` | `selectDevice` picks a new device for the existing objects, deleting all device and part reference data and assigning it again; `updateDevice` only updates the device data of the parts, keeping part numbers and part reference data (same as the update device data item of the bill of materials navigator) | `selectDevice`, `updateDevice` | `selectDevice` |
| `KeepSwappedConnPointInformation` | During an update, keep connection point designations or cable connection colours that differ in order from the part's function templates; only effective when all designations of the function, or all colours of the cable connection, match those templates | 0 or 1 | 0 |

### XPamSelectPart (E-24-110)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_XPamSelectPart.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `DatabaseId` | ID of the database | number | none |
| `SelectedPartsCount` | Returns how many parts were selected | number (output) | |
| `PartNo(no)` | Returns the part number of selected part no (1, 2, ...) | text (output) | |
| `Variant(no)` | Returns the part variant of selected part no | number (output) | |
| `PartType(no)` | Returns the part type of selected part no | value (output) | |

### XPartsSetDataSourceAction (E-24-111)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xpartssetdatasourceaction.htm).

| Parameter | Meaning | Applies to `DataSourceType` | Values | Default |
| --- | --- | --- | --- | --- |
| `DataSourceType` | Kind of parts database | | 0 Eplan database, 1 SQL Server, 3 Eplan Cloud database | 0 |
| `DataBaseFileName` | Database file with full path | 0 | file path | none |
| `SqlServer` | Name of the SQL Server | 1 | text | none |
| `SqlCatalog` | Name of the SQL database | 1 | text | none |
| `SqlUserName` | User name | 1 | text | none |
| `SqlPassword` | Password of that user | 1 | text | none |
| `SqlLogin` | How to sign in | 1 | 0 Windows login, 1 SQL Server login with user name and password | 0 |
| `SqlFullName` | Full name of the server as one string; not combinable with `SqlServer`, `SqlCatalog`, `SqlUserName`, `SqlPassword`; used only with `SqlLogin` 1 | 1 | text | none |
| `ContainerName` | Name of the cloud database | 3 | text | none |
| `ContainerId` | ID of the cloud database | 3 | text | none |

### XPlaUpdateDetailAction (E-24-122)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_XPlaUpdateDetailAction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project with full path | file path | not stated |
| `UpdateMacros` | 1 deletes the macro placements of the marked planning objects or loops and places the macros again | 1 | not stated |
| `UpdateIdentifier` | 1 updates device tags of functions placed in detailed planning, structure identifiers and symbolic addresses | 1 | not stated |
| `UpdatePlaceholder` | 1 passes changed pre-planning data to the placeholder objects placed in detailed planning | 1 | not stated |
| `UpdatePipedata` | 1 passes piping data from the piping planning objects to the matching pipings of the P and I diagram: pipe class, its properties and the substance to placed piping definition points and connections; on functions in the pipings only pipe class and its properties | 1 | not stated |

### XPrjActionUpgradeProjects (E-24-073)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_XPrjActionUpgradeProjects.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Project` | One project with full path | file path | none |
| `Folder` | A folder whose projects are all upgraded (`.elk`, `.ell`, `.elp`), subfolders included | path | none |
| `Archive` | Also upgrade `.zw1` projects and zip them again | 1 | not stated |
| `BaseProject` | Also upgrade `.zw9` and `.zx1` projects and zip them again | 1 | not stated |
| `UpgradeWriteProtectedProjects` | Also upgrade write-protected projects (`.elr`, `.elt`, `.els`, `.elx`) | 1 | not stated |
| `UpgradeXMLProjects` | Also upgrade projects and basic projects in XML format (`.ept`, `.epj`, `.zx2`) | 1 | not stated |
| `FileTypes` | Restrict to file types; `*.*` upgrades everything. Values: `*.elk`, `*.ell`, `*.elp`, `*.elr`, `*.elt`, `*.els`, `*.elx`, `*.zw1`, `*.zw9`, `*.zx1`, `*.ept`, `*.epj`, `*.zx2` | pattern | not stated |
| `PackOriginalProject` | Zip the original projects after the upgrade into a 7-Zip file | 1 | on (the page calls it the default) |
| `UpdateConnections` | Update the connections in the project; ignored when `DoDataModelUpgrades` is 0 | 0 or 1 | 0 |
| `NoBackup` | Make no backup copy of the old version | 0 or 1 | 0 |
| `IgnoreUpgradeBackups` | Skip backup projects when a whole folder is converted; their names follow project name, `_V` version and backup time | 0 or 1 | 0 |
| `DoDataModelUpgrades` | Carry out the data model customisations; with 0, `UpdateConnections` is ignored | 0 or 1 | 1 |
| `FileDescription` | 0 appends a new text to the backup description, 1 leaves the description, 2 replaces it | 0, 1, 2 | 0 |

Rules from the page: nothing happens when no upgrade is needed (XML formats excepted); a `.zw1` project is upgraded and
zipped back to `.zw1`; every project of a given folder is upgraded recursively and a `.zw1` backup of each is made first;
basic projects change only on a main version change; every upgraded project writes a system message with the result; with
`FileTypes` given, `Archive`, `BaseProject` and `UpgradeWriteProtectedProjects` are ignored.

### XPrjConvertBaseProjectsAction (E-24-074)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xprjconvertbaseprojectsaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `ProjectTemplate` | One project template, `.ept` or `.epb`, full path | file path | none |
| `Folder` | Directory whose templates are converted into basic projects (`.zw9`), subdirectories included | path | none |
| `FileTypes` | Which templates to convert | `*.*` all, `*.ept`, `*.epb` | not stated |

### XSDPreviewAction (E-24-148)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xsdpreviewaction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `PROJECTNAME` | Project; a name without path is looked up in the projects directory variable (`$(MD_PROJECTS)`) | name or path | none |
| `PAGENAME` | Page to preview | page name | none |
| `MACRONAME` | Window or page macro with extension; without a path the macros directory variable (`$(MD_MACROS)`) is used | file name or path | none |
| `SHOW` | 1 opens the preview, 0 closes it | 0 or 1 | not stated |

### XSettingsExport (E-24-075)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xsettingsexport.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `Node` | Node of the settings to export. Only `PROJECT` exports all project settings; no node exports every setting. The node name can be read from the start of the exported XML file | node name | all settings |
| `XMLFile` | Target file with path; path variables allowed | file path | none |
| `prj` | Name of the project whose settings are exported; the project must be open | project name | none |

### XSettingsImport (E-24-076)

Source: [help 2027](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_xsettingsimport.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `XMLFile` | File to import; it must have been produced by the export item of the settings dialog; path variables allowed | file path | none |
| `Node` | What to import. No node: all user, workstation and company settings. `USER`, `STATION` or `COMPANY` (the category name in the file): all settings of that category. Category, a dot and the name of a settings block: just that block. For project settings: no node imports all of them, a node is only the block name without category; a target project is needed in both cases | node name | none |
| `Project` | Target project; required for, and used only for, importing project settings | file path | none |
| `Option` | How the import treats existing values: `INSERT` adds settings not yet present, `OVERWRITE` overwrites settings and default values, `UPDATE` overwrites settings | `INSERT`, `OVERWRITE`, `UPDATE` | not stated |

### XSettingsRegisterAction (E-24-060) and XSettingsUnregisterAction (E-24-061)

Sources: [XSettingsRegisterAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_XSettingsRegisterAction.htm),
[XSettingsUnregisterAction](https://www.eplan.help/en-us/Infoportal/Content/Plattform/2027/Content/htm/availableactions_o_XSettingsUnregisterAction.htm).

| Parameter | Meaning | Values | Default |
| --- | --- | --- | --- |
| `path` | Folder holding the add-on | path | none |
| `installFile` | Instead of `path`: the full path of the `install.xml` file | file path | none |

Register adds the add-on and unregister removes it; the parameters are the same. The parameter tables spell the names
with a lower-case first letter while the examples of both pages write `Path` and `InstallFile`, so the capitals are not
consistent on the pages (not confirmed which spelling the program accepts).

