# OpenECraft target architecture

| | |
| --- | --- |
| **Status** | Proposal for discussion. Comments, questions and changes are welcome as GitHub issues or pull requests against this file |
| **Scope** | The storage and software architecture OpenECraft is moving to; what is built when is in the [roadmap](roadmap.md) |
| **Open points** | Listed in [Open questions](#open-questions) at the end |

The storage and software architecture the platform items of the [roadmap](roadmap.md) build. How EPLAN structures
the same things is collected in [eplan-reference/structure.md](eplan-reference/structure.md).

## Principles

| Principle | Meaning |
| --- | --- |
| AI first | Everything people can do, agents can do: through the API, the command line, MCP and the files, with or without the editor open, and side by side with people |
| Local-first | Everything works on one computer, offline; a server adds sharing, not speed |
| One engine | The same Rust engine runs natively, in the browser and on the server |
| EPLAN's behaviour, better storage | Users work as in EPLAN; hidden IDs, operations and readable files sit below |
| Everything is an operation | Every change, from any front end, is a typed, versioned and logged operation |
| IDs, not strings | Every row has a hidden, permanent ID; names are editable values |
| Readable files | Library items are one JSON file each; the project is a folder people can look into |
| Compute only what changed | Every derived value is an incremental, cached query |
| The UI thread only draws | Analysis, routing, exports and plugins run as background jobs |
| Forward only | Versions only move forward; old files are upgraded |
| Measured | Speed budgets are enforced in CI |
| Clean room | EPLAN informs concepts only ([CONTRIBUTING.md](../CONTRIBUTING.md)) |

Not planned: CRDTs (a host or server orders edits), Postgres before an enterprise needs it, and instant
whole-project studies (they run as background jobs).

The target has three layers. Front ends send **operations** to the engine. The engine applies them to the **object
store**, recomputes only what they affect and sends the results back. Everything is saved through one **storage**
interface.

```text
 Front ends   editor (desktop / web) · CLI · MCP agents · plugins · server clients
                  │ operations                                          ▲ results
                  ▼                                                     │
 Engine       operation log ──► object store ──► incremental queries ──► jobs
                                (IDs, snapshots)  (recompute changes)    (threads or server)
                  │
                  ▼
 Storage      ProjectStore: project folder with .oecdb (SQLite) · Postgres (optional) · results cache · files
```

| Section | Answers |
| --- | --- |
| [Principles](#principles) | What every part of the design follows |
| [Design rationale](#design-rationale) | Where the design follows EPLAN on purpose and where it changes it, and why |
| [Object model](#object-model) | How objects are identified and named; standards; structure identifiers; manual order |
| [Properties](#properties) | How properties are defined, computed and placed |
| [Operations and history](#operations-and-history) | How every change is made, undone and shared |
| [Storage](#storage) | How a project folder, its database and its library items are saved |
| [Drawing output](#drawing-output) | How revisions are marked and how layers and plot styles colour the output |
| [Computation and extensibility](#computation-and-extensibility) | How results stay fast and up to date |
| [Editing speed](#editing-speed) | The speed budgets and how the canvas meets them |
| [Windows](#windows) | How pages, panes and projects open in windows of their own |
| [Collaboration](#collaboration) | How several people work on one project; mark-up through the server |
| [Agents and automation](#agents-and-automation) | How AI agents and scripts create and change projects, with or without the editor |
| [Schema evolution and versions](#schema-evolution-and-versions) | How the model changes without breaking files |
| [Open questions](#open-questions) | What is still to be decided |

## Design rationale

EPLAN made many of its choices for good reasons of engineering, and some because of its age and its database. This
design keeps the first and replaces the second.

**Kept on purpose**

| EPLAN does | Why it is right | Here |
| --- | --- | --- |
| A device is the set of functions that share a device tag | Engineers think and talk in tags (IEC 81346); a contact on page 12 belongs to the coil on page 3 | Same, with hidden IDs below ([Object model](#object-model)) |
| Function definitions are kept apart from symbols | The logic of a function does not depend on how a standard draws it, so symbols can be exchanged | Same; definitions are shared by all standards ([Standards](#standards)) |
| The main function carries the part; overview and pair cross-reference symbols cannot be main functions | Those only repeat a function that is placed elsewhere | Same, but every other representation, including 3D, can be main |
| Symbols have drawn variants A to H | Texts stay readable in every orientation | Same, beside free rotation and mirroring |
| Some characters are reserved in device tags | PLC programs, labels and ERP systems downstream cannot take them | Same for tags, but configurable and not for other identifiers ([Structure identifiers](#structure-identifiers)) |
| Master data is copied into the project | A project must open years later, without the company's libraries | Same ([Storage](#storage)) |
| Connections follow from the geometry of the page | Drawing is how electricians work | Same |
| Pages with plot frames, paths and columns | The deliverable is paper or PDF, and cross references point to columns | Same |
| Layers per kind of object | One look for all projects of a company | Same, with plot styles ([Drawing output](#drawing-output)) |

**Changed, and why**

| EPLAN does | Why it changes | Here |
| --- | --- | --- |
| A proprietary project database | Nothing can read it without EPLAN; agents and git cannot work with it | A readable project folder: JSON library items and a documented SQLite database |
| Up-to-date checks by date stamps | Copies keep or change their dates, so an older item can replace a newer one | Content hashes with revision history and dates ([Storage](#storage)) |
| Block property formats as lists of elements | Hard to read, no nesting, no variables, not reviewable | One expression language with a visual editor ([Properties](#properties)) |
| Fixed report kinds with configurable forms | Custom summaries are hard or impossible | Every report is a definition people can write ([Reports](#reports)) |
| Multi-user by sharing the database file | Locks, slow networks and damaged files | One host orders all edits; guests join it ([Collaboration](#collaboration)) |
| Revisions marked by clouds drawn by hand | Slow and easy to miss | Changes are known exactly, and a revision style says what happens to each kind of change ([Revision marking](#revision-marking)) |
| Mark-up in a separate viewer | The marked-up drawing is soon out of date | Mark-ups are made on the latest project, through the server, on any device ([Mark-up and review](#mark-up-and-review)) |
| Fixed structure prefixes | `+` and `-` cannot be used freely | Configurable prefixes and separators |
| The main function must be on a schematic page | Devices drawn only in the cabinet need a page for nothing | Any representation that places the function, including 3D |
| Function definitions numbered without a usable structure | New items have no obvious place | Structured item numbers with manual order ([IDs](#ids)) |
| A script interface beside the program | Automation can do less than the user | Every command is available to agents ([Agents and automation](#agents-and-automation)) |

## Object model

**In short:** objects keep EPLAN's behaviour: people work with names such as the device tag. Below the names, every
object gets a hidden ID as an extra layer for the software.

This applies to every named object: device, function, page, cable, strip, PLC card, symbol, form, part, property,
layer and so on.

| Field | Example | Rules |
| --- | --- | --- |
| ID | `5231` | Hidden and permanent; all references point to it. Made of a client number and a counter, so two offline computers never create the same ID (section [IDs](#ids)) |
| Name | `-K1` | The readable identity, such as the device tag. Editable. Duplicates are not blocked: functions with the same device tag belong to the same device, as in EPLAN |

**Names behave as in EPLAN.**

- Entering a device tag that already exists adds the function to that device.
- Renaming one function to another device's tag moves the function to that device.
- Renaming a device renames all its functions.
- The project check reports real conflicts, such as two main functions of one device.

**Main functions.** A device has exactly one main function, which carries its part and its device data, and the main
function must be placed:

- **Any representation that places the function itself** can hold it: multi-line, single-line, fluid, P&I diagram,
  functional diagram, topology, 2D panel layout and the 3D layout space. Overview and pair cross-reference symbols
  cannot, because they only repeat a function placed elsewhere, and graphics have no function.
- **3D placements are functions.** A part placed in the layout space is a function of its device, like a symbol on a
  page, so a device drawn only in the cabinet is complete, and a cabinet copied between projects brings its devices
  with their main functions.
- **Checked:** the project check reports a device whose main function is not placed.
- **Moving the role** to another function of the device is one operation, so a project never has to be redrawn
  because the wrong function was main.
- **Shown in the device navigator** with where it is placed: on which page, or in which enclosure.

**Symbol and function definition are separate,** as in EPLAN. A symbol brings a default function definition, but a
placed function can carry another one, for example a normally open contact drawn with the general symbol but defined
as a power contact. The new definition must fit the symbol: the same category and the same number of connection
points, or a definition that takes any number. Changing the definition keeps the drawing; changing the symbol keeps
the definition.

**Devices with the same tag are one device.** When two devices end up with the same tag, through a rename, a paste
or edits made offline by two people, they are merged into one device, as EPLAN treats them. The merge is an operation
of its own, so it is logged and can be undone, and the project check reports what does not fit, such as two main
functions.

**What the IDs add.**

- **Co-authoring:** edits point to IDs, not names. One user can rename `-K1` while another edits its properties, and
  neither edit is lost.
- **Rename log:** every rename is an operation with its old and new name, its author and its time.
- **Speed:** references are numbers resolved through indexes, so a rename changes one value instead of every text
  that mentions the name.

Each view chooses how to show the name: the full tag `=A1+CAB1-K1` or the short tag `-K1`.

### IDs

Objects inside a project and items that travel between projects get different kinds of ID.

**Objects inside a project** (devices, functions, pages, connections and so on) have a 64-bit integer ID:

```text
ID = client × 2⁴⁷ + counter      (16-bit client number in the high bits, 47-bit counter)
```

- **Local install:** the project has one client, number 0, so its IDs are simply 1, 2, 3 … Nothing needs
  coordinating, and the IDs are as small on disk as they can be, because SQLite stores small integers in fewer bytes.
- **Why the client number comes first:** client 0 gets the smallest possible IDs, and the IDs of each client form one
  continuous range, so new rows are always appended at the end of their range, which keeps SQLite's tables compact.
  Other clients' IDs take 8 bytes, which costs nothing measurable.
- **Server:** each user, device, agent or branch that joins a project gets the next client number from the project's
  client table and keeps it. It can then create objects offline without ever colliding with another client.
- **The client table** records who each client is, so every ID shows who created the object. The rename and audit
  logs use this.
- **Limits:** 65,536 clients over a project's whole life, each creating up to about 140 trillion objects. A client
  that ran out would get a new number. IDs are never reused.
- **Speed:** the ID is SQLite's own row key (`INTEGER PRIMARY KEY`), its fastest lookup. In memory the engine refers
  to objects by dense 32-bit slot indexes.

**Items that travel between projects** (symbols, macros, plot frames, forms, parts, property definitions and so on)
have two identifiers:

| Identifier | Example | Rules |
| --- | --- | --- |
| Hidden ID | UUIDv7 | Identifies this exact item and its history, unique worldwide without coordination. Used for hashes, revisions and updates |
| Item number | `1.10.20.10.2.0.1.A` | Structured (below), set by the user and kept the same across libraries: the normally open contact has the same number in the IEC library, in the NFPA library and in every customer's standard. Unique within its kind and library |

**Structured item numbers.** An item number is not a running count. It is a text of segments joined by dots, which
place the item in a tree, so related items sit together and a new item's number follows from where it belongs.

**Function definitions are library items too,** numbered down to the definition level; a symbol's number is the
number of its default definition followed by the symbol and its variant. Definitions describe logic, not drawings,
so they are the same for every standard and live in the General standard ([Standards](#standards)); a company can add
definitions of its own.

**The default scheme for symbols** follows the levels of EPLAN's function definitions: trade, area, category, group
and definition, with one more level for the number of connection points ([eplan-reference/structure.md](eplan-reference/structure.md) lists EPLAN's trades and categories and maps each
category to an area here). The names and numbers of OpenECraft's tree are its own. Below the definition come the
symbol and its variant:

| Segment | Example | Meaning |
| --- | --- | --- |
| Trade | `1` | Electrical engineering |
| Area | `10` | Coils and contacts |
| Category | `20` | Normally open contacts |
| Group | `10` | Normally open contacts: the basic function |
| Points | `2` | The number of connection points; `n` for definitions that take any number |
| Definition | `0` | The general definition; exact ones follow, such as `10` for a power contact and `20` for an auxiliary contact |
| Symbol | `1` | The drawing of this definition; further drawings of the same function get further numbers |
| Variant | `A` | A drawn orientation (A to H, as in EPLAN); symbols can also be rotated and mirrored freely |

The general normally open contact with two connection points is then `1.10.20.10.2.0.1.A`, and the power contact
`1.10.20.10.2.10.1.A`.

| Trade | Areas, for example |
| --- | --- |
| `1` Electrical engineering | Coils and contacts; switches and push buttons; protective devices; motors and drives; signal devices; measuring devices; power supply and converters; passive components; semiconductors; sensors; terminals; plugs; PLC; cables and connections; potentials and interruption points; black boxes and device boxes; single-line; building installation |
| `2` Fluid power | Hydraulics; pneumatics; cooling and lubrication |
| `3` Process engineering | P&ID equipment, valves, instruments and lines |
| `4` Mechanics and panel layout | Enclosures, rails, ducts, busbars, mounting parts |
| `9` General | Graphics, frames, symbols without a function |

What each level does:

- **Trade, area and category** sort the tree and decide the behaviour of the function: a contact is evaluated as a
  contact, a terminal as a terminal.
- **The points level fixes the connection points.** A symbol always has a fixed number of connection points; only a
  function definition can be variable.
  - Under a number such as `2`, every definition and symbol has two connection points, so switching standards is
    safe: items with the same number connect the same way.
  - Under `n`, as in EPLAN for black boxes, device boxes, PLC cards, plugs and multi-pole devices, one definition
    serves symbols with 2, 3 or more connection points, optionally within a minimum and maximum.
  - On a switch of standard, connection points are matched by their designations. A point the new symbol does not
    have is kept with the old symbol and reported.
- **General and exact definitions.** The general definition (`0`) stands for any function of its group, for a project
  whose parts are not chosen yet; on device selection it matches every exact definition of the same group. Parts use
  exact definitions only.
- **The definition carries the function data:** identifying letter, default properties, connection point
  designations and the property arrangement.

**Default schemes of other kinds**

| Kind | Default scheme |
| --- | --- |
| Function definitions | Trade, area, category, group, points and definition: `1.10.20.10.2.10` |
| Parts | The product groups of `openecraft-parts`, which follow EPLAN's product group numbering, then the part number |
| Plot frames | Paper size, orientation, frame number: `A3.landscape.1` |
| Forms | Report kind, form number: `terminal_diagram.2` |
| Property definitions | Their dotted names: `core.device.rated_voltage` |
| Report definitions, replacement tables, schemes, rule sets, dictionaries, layers, workspaces | Kind, then a name or number: `scheme.numbering.2` |

Every kind of library item in EPLAN's master data and in OpenECraft's library (section [Storage](#storage)) has an
item number in this form, so the scheme is general enough for all of them; only the default segments differ. Macros
are the one exception: they are named, not numbered (below).

- **No limits:** a number can have any number of segments, and a segment any number of digits or letters. There is
  always room for another item, group or level.
- **Sorted by segment:** segments compare as numbers where they are numbers, so `1.20.9` comes before `1.20.10`.
  Numbers are given in steps of 10, so a new item fits between two existing ones; where there is no gap, a further
  segment does (`1.10.20.10.15.1`).
- **No cost in speed:** item numbers are never row keys. Placed objects refer to the hidden ID of the project's
  library key row, and numbers are compared only when an item is resolved, for example on opening or when the
  standard is switched.
- **Schemes describe, they do not limit:** a numbering scheme per kind (symbols, macros, plot frames, forms, parts
  …) is a library item that names the segments, translates those names and suggests the steps. A company can add a
  segment, such as a sub-group, without a change to the software. OpenECraft ships a default scheme for every kind.
- **Sort order apart from the number.** Every item and every node of the tree has a sort key (section
  [Manual order](#manual-order)). Dragging an item or a whole group to another place in the Insert center or a library
  changes only its sort key, never its number, so a tree that was not planned ahead can still be put in the right
  order. Without a sort key, items sort by number.
- **Browsable:** the Insert center and the libraries show items as a tree by these segments, in sort order.
- **Checked:** a number used twice in a library, or with an empty segment, is reported.

### Standards

A **standard** is a library of every kind of item drawn or written one way: IEC, NFPA, GB, GOST, JIS, a client's
standard, a company's own. The **General** standard holds what is the same everywhere: the function definitions,
black boxes, graphics, and every item no standard needs to change.

**A project lists its standards in order,** as a project setting; new projects take the list from the user's
settings or from their project template. For example:

1. `ACME` (the client's standard)
2. `NFPA`
3. `General`

**Resolving.** A placed item refers to its key, never to a file: the item number, or the name for a macro. The engine
looks the key up in the first standard, then in the next, down to General; the first standard that has it wins. So
the client's standard only has to hold what differs, NFPA supplies the rest, and General catches everything else.

- **The same for every kind:** symbols, macros, plot frames, forms, title blocks, report definitions, tables,
  schemes, property arrangements and parts all resolve the same way. A kind can have a list of its own, for example
  the client's plot frames with IEC symbols; otherwise it uses the project's list.
- **Macros work like symbols.** A macro belongs to a standard and is found by its name, a path such as
  `motors/direct_on_line/3_kw`. Where a standard needs a different circuit, its library has a macro of the same name;
  a macro in General is drawn with whatever symbols the project's standards give it.
- **Switching standards** is editing the list. Every placed item resolves again at once: symbols are redrawn, macros
  are replaced by the macro of the same name, plot frames and forms change. Connection points are matched by their
  designations, so wires stay connected (below); an item whose connection points differ is kept as it was and
  reported.
- **Mixing is visible.** The project check lists items that came from a standard further down the list than the
  first, other than General, so an IEC symbol in an NFPA project is never there unnoticed. Each can be accepted.
- **Pinning.** A placed object can be pinned to one standard, for example a supplier's drawing that must stay as it
  is, and then does not change when the list does.
- **Inside the project.** The project keeps a copy of every item it resolved, in the folder of its standard
  (section [Storage](#storage)), so it opens and draws without the company's libraries. Adding a standard to the list
  copies the items it is needed for.
- **Library keys.** Each key in use is a row of the project's table of library keys (kind, key) with a hidden ID.
  Placed objects refer to that row, so the rule that no user-facing value is a reference still holds, and
  renumbering or renaming an item changes one row.

**Keeping connections when connection points move.** When a new symbol, a changed symbol or an edit puts a
connection point slightly off its wire:

- The engine reconnects it: it moves the wire's end and adds or moves corners so that the wire stays square and
  avoids other symbols.
- Where it cannot do so cleanly, the connection is kept as it was and listed as a warning, with the old and new
  position, so the user can review each one, accept the proposal or fix it by hand.
- A project setting chooses between reconnecting automatically and always asking.

**Copying objects between projects.** Pasting pages from one project into another gives the copies new IDs in the
target project; a mapping of old to new IDs keeps the references inside the pasted pages intact. The same happens
when two projects are merged, because both may have used client 0. Library items keep their hidden ID and key when
copied.

Because placed items refer to keys, pasted pages take on the target project's standards: a page copied from a
project on NFPA into a project on IEC is drawn with IEC's symbols, macros and plot frame at once. Items none of the
target's standards has are copied along with the page, into its standard's folder, and reported.

**Copying a whole project.** Every project has its own project ID. "Save as new project" gives the copy a new one;
a project folder copied by hand is recognised by its ID at another path, and the user is asked whether it is a new
project or the same one moved, so two projects never share an ID.

### Structure identifiers

Structure identifiers work as in EPLAN by default (`==` functional assignment, `=` higher-level function, `++`
installation site, `+` mounting location, `&` document type, `#` user-defined, `-` device tag;
[eplan-reference/structure.md](eplan-reference/structure.md)), but every prefix and every sub-identifier separator can be changed per
project.

**Stored as parts, not as text.** A structure identifier is stored as its aspect (by hidden ID) and its segments,
never as the written text. Prefixes and separators are only how it is written, so changing one rewrites every tag on
every page at once and breaks nothing.

**Rules for prefixes and separators.** They must keep every written tag readable in exactly one way:

| Rule | Why |
| --- | --- |
| A prefix is 1 to 4 characters; a separator is 1 or 2 | Short enough to read |
| Neither contains letters, digits or white space | Those belong to the identifiers themselves |
| Every aspect has its own prefix | Each aspect must be recognisable |
| One prefix may start another (`=` and `==`); the longest one that matches wins | EPLAN's defaults work this way |
| An aspect appears at most once in a tag | So a repeated prefix can only mean the next level |
| A separator may be its own aspect's prefix | `=A1=B2` is then sub-identifier `B2` of `=A1`, the way IEC 81346 writes levels, since a second `=` aspect is not allowed |
| A separator never equals the prefix of another aspect | Under `=` a `+` separator would make `=A1+B2` either a sub-identifier or a mounting location, so it is refused |
| Where a separator and another prefix start alike (`=` and `==`), the longest match wins | `=A1==B2` is then a functional assignment after `=A1`; a sub-identifier cannot start with `=` anyway |
| Several aspects may share a separator, such as `.` | The aspect it follows tells them apart |
| Characters used by prefixes and separators cannot appear inside an identifier | So `A.1` is never read as two segments by accident |

- A setting that breaks a rule is refused with the conflict and an example of a tag that would read two ways.
- **Reserved characters only where they are read.** The characters of prefixes and separators are reserved only in
  texts that are read as tags: device tags and structure identifiers. Other identifiers, such as potential names
  (`48+`, `48-`), wire numbers, terminal and connection point designations, may use them freely and are never
  flagged.
- **Telling where a character is used.** When a reserved character is typed into a tag, the editor says which
  aspect uses it, as prefix or separator, and offers to open the setting that changes it.
- A user-defined aspect gets its own prefix and separator under the same rules.
- Import maps EPLAN's prefixes and separators to the project's; export writes them in the target's form.
- **Downstream systems.** PLC programs, labelling printers and ERP systems accept fewer characters than tags may
  hold. Each exporter declares what its target accepts and maps the rest, for example a space to `_`, and lists every
  tag it had to change, so nothing is changed silently.

**White space in identifiers.** Spaces are allowed inside every identifier (`-K1 A`), but not at the start or end, and
never two in a row; the editor refuses such a value and says why. Other white space, such as a line break or a tab,
is allowed where a multi-line value makes sense and is shown with a visible mark (`¶` for a line break, `→` for a
tab), so it can never be mistaken for a space.

### Manual order

Wherever people put things in an order of their own, the order is a hidden **sort key**, not a number they have to
plan ahead. EPLAN orders terminals by a sort code and the function templates of a part by their position; sort keys
do the same everywhere, without renumbering:

- library trees and the Insert center; terminals in a strip; pins of a plug; cores of a cable; channels of a PLC card;
  the function templates of a part, which decide how its functions are assigned on device selection;
  structure identifiers in the structure management; pages beside their page numbers; layers; property categories and
  properties in dialogs; columns of reports and tables; workspaces and favourites.
- **How it works:** a sort key is a short text that sorts between its neighbours, so moving one item gives it a key
  between the two it was dropped between and changes nothing else. Keys are rebalanced in the background when they
  grow long.
- **Under the hood:** the user only drags and drops; the sort key is an ordinary property and every move is an
  operation, so it is undone, logged and shared like any other edit. Two people moving different items never
  conflict.
- **Automatic orders stay automatic:** where an order follows from the data, such as terminals sorted by number or by
  target, it is a sort rule, and a manual order replaces the rule only where the user asks for it.

## Properties

**In short:** every property, built-in or custom, is a definition in the schema registry. A property either holds a
value that people enter, or it is a **block property**: its value is computed by a **format** from other properties.
A custom property is a named property that a user or a company defines; it can be either kind, so a custom block
property is a named, reusable format. Where and how a property appears on a page is a separate **property
arrangement**.

### Property definitions

Built-in and custom properties have the same definition. Custom properties have the same powers as built-in ones.

| Field | Meaning |
| --- | --- |
| ID | Hidden and permanent, as for every object |
| Name | Readable and namespaced with dots, for example `core.device.rated_voltage` or `acme.motor.duty_cycle`. The dots form the levels of the property tree. Editable, because references use the ID |
| Displayed name | Translatable |
| Description | Translatable; shown in selection dialogs and the property catalog |
| Object kinds | The kinds it applies to: project, page, device, function, terminal, connection, cable, PLC point, part, part reference, segment, interruption point and so on. A property on part references is also indexed on every object that can carry parts |
| Value type | Boolean, integer, decimal, date, date and time, single-language text, multilingual text, value with unit, link |
| Unit group | For values with unit: the quantity, such as power or length. Values are stored in SI units and shown in the unit the view asks for |
| Input | Free input, selection list, free input with selection list, self-extending selection list (new entries join the list), or block property (computed by a format) |
| Choices | The entries of a selection list, translatable, in a set order |
| Default | The value while none is set |
| Index | Number of indexed values `[1]` to `[n]`; `[0]` addresses all of them |
| Category | The group the property is shown in |
| Read-only | Values that are computed or taken from the model |
| Translate | Multilingual values that the translation tools should translate |
| Override | The levels at which the value or the format may be changed, from the most general to the most specific: library, project, function category, symbol, single object. An override is marked where it is shown and can be reset to the inherited one |
| Deprecated | Hidden from new use; removed only once no object uses it |

Rules:

- The value type and the object kinds change only through an upgrade step that converts the stored values (section
  [Schema evolution and versions](#schema-evolution-and-versions)).
- Custom properties travel with macros and library items. A project setting decides whether property definitions
  that arrive with a macro are accepted.
- Definitions are exported and imported as library items.
- **Formats refer to properties by ID.** A format is written with names, so it stays readable, but every name in
  it is bound to the hidden ID of its property when the format is saved: the file keeps the text and, beside it, the
  list of names with their IDs. When a property is renamed, the format still finds it by ID and its text is shown
  with the new name, also in master libraries and projects that are not open. The same holds for report
  definitions, filters and every other place that names a property, a function definition or a library item.
- **Short names.** A short name such as `rated_voltage` is found among the properties of the object's kind; the full
  name is needed only where two namespaces use the same short name.

### Block properties and formats

A block property's value is computed by its format. A format is one readable expression in a small format language,
the same language and paths the API, the command line and MCP use to read the project. The format dialog is a visual
editor of that expression, so users who prefer forms never have to type it, and both always show the same thing.

```text
join(" / ", target(2).name, function_text)
if(rated_current > 10 A, "high", "low")
sum(connection_points.target.cross_section)
pad(page.column, 2, "0")
```

Formats can be as small as one line or written out over several, with variables and nested conditions:

```text
let voltage = coalesce(rated_voltage, device.part.rated_voltage)
let kind = match voltage {
  < 50 V  => "SELV",
  < 400 V => "LV",
  _       => "MV",
}
if kind = "SELV" {
  join(" ", name, voltage)
} else {
  join(" ", name, voltage, if(phases = 3, "3~", "1~"), kind)
}
```

The result is one text, or one value with unit.

**Why expressions instead of a list of elements**

- They are readable, can be compared in git and reviewed in pull requests, and agents write them through MCP.
- The editor checks them against the schema registry while typing, completes paths and shows hover help.
- They are not slower: a dialog list and an expression both become the same parsed tree, evaluated and tracked the
  same way.

**Navigation.** Paths step from the object to related objects. From a function, for example: its main function, its
device and the device's other functions, a superior or subordinate device, its other representations, the target
behind connection point *n*, the connection, the cable, the PLC card, a bus port, the pre-planning segment, the page
and the project.

```text
self.representation(multi_line).connection_point(2).connection.target.name
```

reads as "the name of whatever connection point 2 of my multi-line symbol is wired to". Paths support filters, such
as `connection_points[kind = "PE"]`, and aggregates.

**The language.**

- **Variables:** `let` names a value once, for use anywhere later in the format.
- **Nesting:** every function and condition can be nested in any other, to any depth.
- **Conditions:** `if … else if … else`, `match` over values and ranges, and conditional expressions inside any
  function call.
- **Sets:** `filter`, `map`, `sort`, `distinct`, `first`, `last` and `nth` over navigated sets, such as all connection
  points of a device. Sets are bounded by the project, so there are no loops that can run away.
- **Separators with more control:** `join` drops separators next to hidden values; `sep(text, before: 2, after: 1)`
  shows a separator only when, for example, one of the two values before it and the value after it are shown.
- **Comments:** `--` to the end of the line.

**Text functions.** These cover everything a format element can do in a list-based format, and more:

| Function | What it does |
| --- | --- |
| `join(separator, …)` | Joins the values that are shown, with the separator only between them; a line break is `"\n"` |
| `lang(value, language)` | One language of a multilingual value; also all displayed languages or language-neutral |
| `pad(value, digits, fill)` | Minimum number of digits with a fill character |
| `round(value, digits)`, `digits(value, n)` | Fixed decimal places, or at most *n* without padding |
| `text(value)` | A number or boolean shown as text |
| `replace(value, table)` | Maps values to other texts, from a global, project or local replacement table (below) |
| `hide_if(value, condition)` | Hides a value when it is empty, equals or differs from a value; `join` then drops its separator too |
| `function_text(page_column)` | The path function text of the page column the object stands in |
| `upper`, `lower`, `title`, `part(value, start, length)`, `left`, `right` | Case and parts of a text |
| `trim`, `pad_left`, `pad_right`, `repeat`, `length` | Spacing and length |
| `starts_with`, `ends_with`, `contains`, `index_of`, `split`, `count_of` | Searching in a text |
| `format(value, pattern)` | Numbers, dates and units in a chosen form, such as `0.00` or thousands separators |
| `regex_match`, `regex_find`, `regex_find_all`, `regex_replace`, `regex_split`, `regex_captures` | Regular expressions (below) |

**Replacement tables.** A table maps values to other texts, such as `PE` to `green-yellow`. Tables exist at three
levels: global (a library item shared by every project that uses the library), project and local (written in the
format). The most specific one wins, and a table can fall back to the next level for values it does not list.

**Regular expressions.** Full regular expressions: character classes, Unicode categories, anchors, alternatives,
repetition with limits, groups, named groups, case-insensitive and multi-line flags, and replacements that use the
groups (`regex_replace(name, "^(\D+)(\d+)$", "$1-$2")`). Expressions are compiled once and run in linear time, so
no input can make them slow. Backreferences and look-arounds, which need backtracking, are allowed within the step
budget of the evaluation, never a time limit, so the result is the same on every computer.

**Calculations**

| Kind | Operators and functions |
| --- | --- |
| Arithmetic | `+ - * / ^`, `mod`, `rem`, integer division and parentheses |
| Rounding | `round` (half up, half even, to a step such as 0.5), `floor`, `ceil`, `trunc`, `frac`, `clamp`, `sign` |
| Functions | `abs`, `sqrt`, `cbrt`, `exp`, `ln`, `log10`, `log2`, `log(x, base)`, `hypot`, `min`, `max`, `gcd`, `lcm`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `deg`, `rad`; constants `pi`, `e` |
| Comparisons | `= <> < <= > >=`, `between`, equality within a tolerance, wildcard match (`*`, `?`), regular expressions, `in` a list |
| Logic | `and`, `or`, `xor`, `not`, `nand`, `nor`, `xnor`, `implies`; `any`, `all`, `none` over sets |
| Empty values | `is_empty`, `coalesce` (the first value that is set), `default(value, fallback)` |
| Aggregates | `count`, `sum`, `avg`, `min`, `max`, `median`, `mode`, `stddev`, `distinct_count` over indexed values and navigated sets |
| Conditions | `if`, `match`, and `on_error(value, fallback)` when a calculation fails |
| Lookups | `lookup(table, key)` in a table of values, `step(x, limit, value, …)` for the first band `x` falls in, such as a cable size for a current |
| Dates | Differences, adding days, months and years, parts of a date, formatting; from project and revision dates, never from the clock, so results stay cached and the same everywhere |
| Units | Values carry their unit (`10 A`, `2.5 mm²`); `convert(value, unit)`, `unit_of`, `value_of`; values are converted to SI before calculating and the result keeps its unit |
| Plugins | Plugins add functions through the registry, declaring that they are pure and how costly they are |

**Keeping it fast.** More power must not make block properties slow:

- The language has no loops and no access to files, the network or the clock, so every format ends and gives the
  same result on every platform. It is code, but not a general programming language.
- A format is compiled once to compact byte code, with constants folded and variables computed once.
- Every format gets a cost estimate when it is compiled, from its steps and the sizes of the sets it reads; the
  editor shows formats that are expensive, and CI checks the shipped ones.
- Every evaluation has a step budget; a format that exceeds it gives an error value instead of holding up the
  others.
- Only the paths a format really reads are recorded as its dependencies, so a large format does not get
  recomputed for edits it does not depend on.
- Mathematical functions come from one portable library, not from the platform, so `sin`, `exp` and the others give
  the same last digit natively, in the browser and on the server.
- The date of printing is not a block property; it is a placeholder filled when a page is output, so it never makes
  cached results stale.

**Where a format is defined.** In a library, in the project, per function category, on the symbol or on the object
itself; the most specific one wins, at the levels the property's override field allows. Defining a format once and
changing it for one object is therefore a normal edit, not a copy of the property. An object can carry several indexed block properties, each with its own
format.

**Evaluation.**

- A format is parsed once. It is recomputed only when something it read changes, and block properties it reads are
  computed first (section [Evaluating block properties](#evaluating-block-properties)).
- A cycle between block properties is reported as an error, not looped.
- Block properties are read-only where they are shown, unless the property allows an override at that object.
- Unlike EPLAN, block properties also work on parts and part references, and a result can be multilingual.

The same formats drive symbol labels, report columns, filters, checks, numbering, labels for marking and exports.

### Property arrangements

A property arrangement says which properties a placed object shows and how each one is drawn. Every placed property
text has these settings:

| Group | Settings |
| --- | --- |
| Text | Font, size, width factor, bold, italic, underline, colour, layer, visible or hidden, property name shown or not |
| Format | Alignment in 12 positions (top, middle, baseline, bottom, each left, centre or right); angle; line spacing; spacing between docked texts; languages stacked or side by side, one language, or language-neutral |
| Text box | Size from the project setting or fitted to the text; frame and fill; leader line to the object |
| Alignment box | Fixed width, fixed height, line breaks removed, no hyphenation, text shrunk to fit |
| Value and unit | Displayed unit; decimal places; zero shown as blank; date and time format |
| Position | Docked to another text (above, below, left, right) so that docked texts move together and never overlap; centring of the first one, two or three docked texts; base point (insertion point, connection point and so on); X and Y offset; X or Y taken from the page path (column or row) |

**Width factor.** Every text, in arrangements, on pages, in symbols, forms and plot frames, has a width factor as in
AutoCAD: 1 is normal, 0.8 draws the text narrower, 1.2 wider. It is drawn through the `Draw` trait, so screen, SVG,
PDF (horizontal scaling) and DXF (the text's width factor) all show the same width.

Arrangements themselves:

- An arrangement has a name and belongs to a symbol variant, or to a function definition for 3D placements. One
  arrangement is the default of its variant.
- Each placed object chooses an arrangement or changes it for itself.
- Connection point designations and descriptions and the contact image have arrangement entries of their own.
- Several arrangements with the same settings can be edited together.
- Arrangements are library items: versioned, shared and updated like symbols. Unused ones can be found and removed.

### Property catalog

Every property, built-in and custom, is listed in the registry and published as a reference page with its ID, name,
displayed name, description, object kinds, value type, unit group, index count, category, read-only flag and, for
block properties, its format. The built-in properties are written from the standards and our own model, never
copied from a vendor's property list. A separate table maps them to EPLAN property numbers where import needs it,
built only from public sources.

## Operations and history

**In short:** every change is a small, typed record. The log of these records gives undo, history, branches, sync and
revisions.

An operation reads like "set property 812 of object 5,231 to 16 A". It is typed, invertible (it can be undone) and
versioned.

- **Grouping:** a high-level operation, such as inserting a macro, is one transaction. A drag is one undo step.
- **Saved on every operation:** each operation is written to the database in its own transaction the moment it is
  made. There is no Save command, and a crash of the app loses nothing that was done. A drag is written once, when it
  ends.
- **Fast opening:** the current state is saved with every operation, so opening a project never replays the log. A
  long log costs disk space, not speed.
- **Snapshots** mark revisions and branch points. A snapshot stores only the rows that changed since the one before,
  so a project with many revisions stays small.
- **Branches** are forked operation streams, merged after review. Agents work on branches.
- **Batches.** A script, the command line or an MCP agent can open a batch: its operations are applied and saved as
  usual, but recomputing and redrawing wait until the batch ends, and then run once. The editor shows that a batch is
  running and stays responsive. A batch can be one undo step or many, and it ends by itself if its caller goes
  away.

**Full history.** The operation log keeps every operation for the whole life of the project, so people and AI agents
can later see exactly how the project was made. The engine never reads it in normal work; it needs only the current
state.

- Each operation records its author (the client), its time, the front end it came from (editor, command line, MCP
  agent, plugin) and the command that produced it.
- Recent operations stay in `project.oecdb`, for undo and sync. Every operation is also appended, as it is made, to
  the open segment in `history/`; a segment is closed and compressed with zstd after a month or 50 MB. Each segment
  records the hash of the one before it, so a missing or changed segment is noticed.
- Because the history is kept apart from the database, a damaged database can be rebuilt from the daily backup and
  the history (section [Backups and integrity](#backups-and-integrity)).
- Segments rather than one growing file: a finished segment is never written again, so it cannot be damaged by a
  later write, a backup or sync copies only the new one, and clean-up deletes whole segments. One file would have to
  be decompressed and compressed again each time it grows.
- It costs no speed: every operation is written anyway to save it, moving segments runs in the background, and
  opening a project reads none of them. Compressed, an operation takes a few tens of bytes.
- The command line and MCP read it: operations by object, author, front end or time, and the project as it was at
  any moment.
- Cleaning up is the user's choice: a command removes or condenses the history before a date or revision and keeps
  the revision snapshots. The history holds deleted content and the names of its authors, so an export or `.oecz`
  archive can leave it out.
- Audit views (who changed what, per object, page or revision) and the rename log read the same history.

## Storage

**In short:** a project is a folder. It holds a small project file that people open, a SQLite database with the
project data, and the project's library items and documents as ordinary files. Copying the folder copies the whole
project.

```text
Plant A/
  Plant A.oecproj            the file people open: name, format version, state, the project's ID and the master
                             libraries it uses, in order
  project.oecdb              objects, recent operations and revision snapshots (SQLite)
  library/                   the library items the project uses, one folder per standard, one JSON file per item
    general/                   function definitions and items that are the same in every standard
      function-definitions/    one folder per trade
      symbols/
      macros/
        window/  page/  3d/  pre-planning/
      plot-frames/
      plot-styles/             colour-dependent and named plot style tables
      forms/                   one folder per report kind
      title-blocks/
      reports/                 report definitions (section [Reports](#reports))
      templates/
        pages/  projects/  structures/
      properties/              property definitions, with their formats
      arrangements/            property arrangements shared by several symbols
      tables/                  replacement and lookup tables
      schemes/
        numbering/  cross-references/  checks/  reports/  filters/  structure/  settings/  item-numbers/
      rules/                   rule sets
      dictionaries/
      layers/
      parts/                   one folder per manufacturer
    iec/                       the same folders, holding only what this standard has
    nfpa/
    acme/                      a client's standard
  documents/                 embedded documents: datasheets, PDFs, pictures, DWG pages
  models/                    3D models of the parts, one folder per manufacturer
  output/                    exports made from the project: PDF, DXF, reports; can be deleted
  history/                   older operations in compressed segments: the full history of the project
  backup.oecdb               one daily backup of the database (section [Backups and integrity](#backups-and-integrity))
  .cache/                    results cache and search indexes; can always be deleted and rebuilt
  .session                   the host of a shared session (section [Collaboration on a network share](#collaboration-on-a-network-share))
  .lock                      who has the project open, while it is open
```

Pictures and models that belong to one library item sit in a folder of the same name beside its JSON file.

The same folder serves local projects, server projects, client copies and archives. For sending by email, a project
is packed into one archive file (`.oecz`) and unpacked again.

**The project file.** EPLAN keeps a small link file beside its database folder. Its benefits are kept here:

- It is the one item people double-click, with a file type and icon of its own, so a project looks like one file in
  the file manager and in file dialogs.
- It marks the folder as a project, so tools and searches find projects without opening databases.
- It holds what can be shown without opening the project: name, format version, state (open, read-only, archived).

Unlike EPLAN's, it sits inside the folder, so copying the folder can never separate the project file from its data.

**One readable JSON file per item.** Every reusable item is a file of its own in the folder of its standard and
its kind, written as readable JSON. Every standard folder can hold every kind:

| Folder | One file per |
| --- | --- |
| `function-definitions/` | Function definition: category, connection points, identifying letter, default properties |
| `symbols/` | Symbol, with its graphics, connection points, variants and property arrangements |
| `macros/` | Window, page, 3D or pre-planning macro, with its value sets and representation types |
| `plot-frames/` | Plot frame |
| `plot-styles/` | Plot style table, colour-dependent or named (section [Layers and plot styles](#layers-and-plot-styles)) |
| `forms/` | Report form |
| `title-blocks/` | Title block |
| `reports/` | Report definition |
| `templates/` | Page, project or structure template |
| `properties/` | Property definition, including its format for a block property |
| `arrangements/` | Property arrangement shared by several symbols |
| `tables/` | Replacement or lookup table |
| `schemes/` | Scheme: numbering, cross references, checks, reports, filters, structure, settings, item numbers |
| `rules/` | Rule set |
| `dictionaries/` | Translation dictionary |
| `layers/` | Layer definition: colour, line type, line weight, text style, plot style |
| `parts/` | Part, with its technical, commercial and mounting data |

- Every file has the same envelope: hidden ID, key (the item number, or the name of a macro), kind, standard,
  format version, displayed name, revision, hash, previous hash, changed date and content. Keys are written in a fixed order with one value per line, so a change
  shows as a small diff in git.
- Pictures and 3D models an item needs are files beside it, referred to by name and hash.
- Users can look into the folder, copy items from other projects into it, or replace items in bulk, for example
  every plot frame at once.
- The engine watches the folder. A new or changed file is validated and applied as an operation, so it is logged and
  can be undone, and the user sees a list of what changed. A file that is not valid is reported and not applied.
  File notifications are unreliable on network shares, so the engine also compares the hashes of the files when a
  project opens, every few minutes and on request.
- In a shared session only the host writes the files; the others change items through operations, which the host
  writes.
- **Master libraries.** A company keeps its standards in master libraries: folders of the same layout anywhere, on
  a share, in git or on the parts server, one folder per standard. A project's list of standards names where each
  one comes from, and the project keeps a copy of each item it uses, so it opens and works without them.
- **Updating from them is the project's choice:** per library or per item, an item can follow the master (updates
  are offered with a diff, or applied automatically), stay pinned at its revision, or be changed in the project and
  sent back to the master.
- Library JSON files are always written to a temporary file first and then renamed over the old one, so a file is
  never left half written.
- Large sets, such as a parts catalog with a hundred thousand parts, stay one file per item. A search index in
  SQLite is built from the files and can always be rebuilt.

**Documents and models** are ordinary files with readable names. The database refers to each by its hidden ID.

**In the browser** the project folder lives in the browser's private file system (OPFS). It is opened from and saved
to a `.oecz` archive, or, in browsers that allow it, a folder on the computer.

**Hash and date together.** The hash (BLAKE3) says whether two copies differ. The item's history and its date say
which copy is newer, so an older version is never taken over a newer one.

- Every library item, document, model and cached result records the hash of its content.
- Every library item also records its revision number, the hash of the revision it was made from (previous hash) and
  the date it was changed. The engine writes the date into the file; the file system's date is not used, because
  copying can keep it, change it or set it back.
- Comparing the project's copy with a library copy:

| Case | Result |
| --- | --- |
| Same hash | Same item; nothing to do |
| The project's hash is in the library copy's history | The library copy is newer; the update is offered with a diff |
| The library copy's hash is in the project's history | The project's copy is newer; nothing is taken, and the project's copy can be sent back to the library |
| Neither hash is in the other's history | Both were changed. The diff is shown with both dates, the newer date is proposed, and the user decides |
| No history, for example an item from outside | The newer changed date is proposed, with a warning, and the user decides |

- Hashing is fast enough to check every file on open: BLAKE3 reads several gigabytes per second, so a library of
  thousands of items takes milliseconds.
- A cached result is valid only while the hashes of its inputs match.

**Tables.** Each object kind has a table of its own: devices, functions, pages, connections, cables and so on.

| Part | Design |
| --- | --- |
| Shipped properties | One typed column per single-value property that OpenECraft ships for that kind. Empty means not set, so inherited values still apply. A kind is kept below about 1,000 columns; rarely used shipped properties go to the JSON column instead |
| Custom and indexed properties | One binary JSON column per table (JSONB in SQLite and in Postgres), keyed by property ID: custom properties, and shipped properties with indexed values (`[1]` to `[n]`) |
| Multilingual values | A small JSON value per column, one entry per language |
| Large or rarely read values | A side table keyed by object ID: long texts, notes, translations beyond the displayed languages |
| Geometry and connectivity | Typed tables of their own |
| Relations | One links table |

**One JSONB column per table, not several.** SQLite reads and rewrites a whole row at a time, so splitting the
custom properties over several JSONB columns makes nothing faster: an edit still rewrites the row, and the engine
reads every row once when the project opens. What does help is keeping rows small, which is why large or rarely read
values go to a side table instead of another column.

**Every row is keyed by a hidden ID.** No user-facing value is ever a key or a reference.

- Every row in every table has a hidden ID as its primary key: objects, geometry, connectivity, links, operations,
  snapshots, library items, documents and models.
- Rows refer to each other only by these IDs. A function points to its device by the device's ID; a connection points
  to its connection points by their IDs.
- Device tags, page numbers, terminal numbers and other names are stored as properties. Renaming one changes a
  value, never a key, so no other row changes.
- Exports and interchange files keep the IDs, so an export can be imported again without breaking references.

**Backends**

- A small `ProjectStore` interface: SQLite first, Postgres later, with the same tables and columns.
- The document process assigns sequence numbers. The engine uses no backend-specific features.
- One test suite runs on both backends. Projects convert both ways and keep their IDs.

**Interchange**

- `.oec` and the split JSON format stay, for export and git.
- A project folder can live on a network share. Only one app ever writes its database there, the host of the
  session (section [Collaboration on a network share](#collaboration-on-a-network-share)), because SQLite's locking
  is unreliable when several computers write to a share.

### Backups and integrity

**Can a project be damaged?** A half-finished write cannot damage it. Every operation is one SQLite transaction, and
SQLite either finishes a transaction completely or, after a crash or power cut, rolls it back from its journal.
Library files are written to a temporary file and renamed, which is also all or nothing. What can still damage a
project is outside the software: a failing disk, a disk or network share that reports a write as done before it is,
or a project copied while it is open. Against these:

- **Integrity check on open:** a quick check of the database (`PRAGMA quick_check`) and of the hashes of the library
  files; a full check can be run by hand.
- **One daily backup:** once a day while the project is edited, `backup.oecdb` is replaced by a fresh copy of the
  database, made with SQLite's online backup while people keep working. Only this one backup is kept in the project
  folder; keeping older copies is left to the storage the project sits on (file history, snapshots of the share,
  the server's backups).
- **Before an upgrade** the backup is refreshed, and it is then not replaced for seven days, so the state before the
  upgrade stays at hand.
- **Repair:** if the database is damaged, the backup is restored and the operations made since are replayed from the
  open history segment, so at most the last moment of work is lost.
- **Copying safely:** copying or archiving a project from the app first finishes all writes; the `.lock` file warns
  when a project is copied while it is open.

### Speed of the storage layer

| Decision | Why |
| --- | --- |
| Small integer IDs (section [IDs](#ids)) | They are SQLite's own row key, the fastest lookup it has; small numbers take fewer bytes on disk |
| WAL journal, normal sync | A commit takes well under a millisecond. A crash of the app loses nothing; a power cut can lose the last moment of work but never damages the file |
| One writer thread | An operation is applied in memory first, so the screen shows it at once; the writer commits it in order within milliseconds. The UI never waits for the disk |
| Bulk operations in one transaction | Inserting a macro or renaming a thousand devices is one commit, not a thousand |
| Few indexes | Only parent, kind and both ends of a link, plus an index on a JSON value for a property that is filtered often. Every index costs time on every write |
| Small rows | An edit rewrites its row, so large and rarely read values live in side tables |
| Bulk load on open | Tables are read in ID order into memory, using memory-mapped reads; pages that are not shown are loaded on demand |
| Compact memory model | Objects sit in arrays indexed through their ID; property IDs are small integers; numbers are stored in SI units; repeated texts are stored once |
| Navigation indexes in memory | Device to functions, connection point to target, page to objects, cable to cores. Each operation updates them, so a path step is a lookup, not a search |
| Browser | SQLite compiled to WASM, on the browser's private file system (OPFS), in a worker |

**Objects with hundreds of properties.** A placed function may have 600 to 1,000 properties. It stays fast because:

- An empty column costs one byte in the row.
- Inherited values (from device, part, symbol, page or default) are resolved when read.
- Computed values live in the results cache.
- Rows are decoded once into the in-memory model, so an edit is one update in memory and one small row write.
- Children are rows, not arrays; geometry is separate; CI warns when a value exceeds its size budget.

## Drawing output

### Revision marking

Every change since a revision is known exactly, per object and per property, by comparing the project with the
snapshot of that revision, which clean-up of the history always keeps. Revised content therefore never has to be
marked by hand; a **revision style** says what happens to it.

**A revision style** is a library item of a standard, so a company or a client sets it once. It has one rule per kind
of change, and the rules can differ per kind of object:

| Kind of change | What a rule can do |
| --- | --- |
| Added objects | Colour, line type, line weight, layer, plot style; a cloud around them; a revision marker (a triangle with the revision index) beside them |
| Changed objects | The same, for the whole object or only for the changed property texts |
| Deleted objects | Show them as outlines where they were, struck through, or not at all |
| Moved objects | Treat as changed, or ignore when only the position changed |
| Changed pages | A marker in the title block or the page margin, an entry in the revision overview |

- **Per kind of object:** a rule can apply to all objects or only to some kinds, such as connections, device tags or
  property texts, so a style can, for example, colour changed wires red, cloud changed devices and only mark pages
  whose plot frame changed.
- **Examples it covers:** everything revised in red; clouds and revision triangles as on paper drawings; only a
  marker per page; or nothing at all for internal releases.
- **Against which revision** is chosen per output: the last released revision by default, or any other.
- It applies to the screen, PDF, print and DXF alike, because it is drawn through the `Draw` trait, and a plot style
  can keep the revision colours when everything else is printed black.
- Releasing a revision starts the marking anew; the revision overview and the title block list the revisions as
  today.

### Layers and plot styles

A layer manager as in AutoCAD decides how objects look, and plot styles decide how they come out on paper:

- **Layers** have a colour, line type, line weight, text style, transparency and plot style, and can be visible,
  printed or locked. Every object takes its look from its layer unless it sets its own.
- **A default layer per kind,** as in EPLAN: symbol graphics, connections, each kind of property text, cross
  references, plot frames and so on each have one, so all projects of a company look the same. Layers are library
  items of a standard.
- **Plot style tables** are library items of two kinds: colour-dependent tables (like AutoCAD's CTB), which map
  each colour to the colour, grey level and line weight on output, and named tables (like STB), whose styles are
  assigned to layers or objects.
- **Colour, grey or black and white per output:** a table chooses what keeps its colour and what does not, for
  example everything black except the revision marking and the safety circuits, or everything grey except the new
  work.
- AutoCAD `.ctb` and `.stb` files can be imported. The screen can preview the plot style, and PDF, print and DXF
  use it.

## Computation and extensibility

**In short:** derived results such as nets, checks and reports are cached, recomputed only when their inputs change,
and computed off the UI thread.

| Piece | What it does |
| --- | --- |
| Incremental queries | Compute nets, cross references, checks, reports, routing and computed properties, in the style of `salsa`. Each query depends on individual properties. Libraries are marked durable, so page edits skip them |
| Immutable snapshots | Let workers, plugins and servers read the project without copying or locking it |
| Jobs | Run heavy work locally or on a server through one API. They can be cancelled and report progress and partial results |
| Results cache | `.cache/` in the project folder, keyed by the hashes of its inputs and the engine version. Filled in the background; can always be rebuilt. The visible page is always computed locally first |
| Determinism | Shared results are identical on native, WASM and server |
| Analyses and plugins | Incremental queries in Rust or sandboxed WASM. Units are part of the schema. New properties appear in tables, reports, filters and MCP without code |

### Evaluating block properties

Block properties are the largest computed workload: thousands of formats, each reading several objects. They are
evaluated like this:

1. **Compile once per format.** A format is parsed and type-checked into a small evaluation tree once. All objects
   that use the same format share it, found by the hash of its text.
2. **Record what was read.** Evaluating a format for an object records every property and every set (such as "all
   functions of this device") it read.
3. **Reverse index.** From each property and set to the block properties that read it. An operation marks exactly
   those as out of date, nothing else.
4. **Visible first.** Out-of-date block properties on the visible page are recomputed at once; the rest follow in the
   background, on several threads.
5. **Large changes as a job.** When one change makes more than a few thousand results out of date, for example a
   changed project property, they are recomputed as a background job with progress. The visible page still comes
   first.
6. **Kept across sessions.** Results are stored in the results cache with the hash of their inputs, so opening a
   project does not compute them again.
7. **Superseded work is dropped.** Being out of date is a mark, not a queue: changing a property ten times marks its
   dependents once. Every computation records the revision it started from; when a newer edit changes one of its
   inputs, it is cancelled and its result discarded, and only the latest state is computed.
8. **Early cut-off.** When a recomputed value equals the old one, the values that depend on it are not recomputed.

Budgets enforced by the benchmarks: an edit that affects 10,000 block properties brings the visible page up to date
in under 100 ms; opening a project with cached results computes no block property.

### Reports

Reports are not fixed in the software. Every report, built-in or custom, is a report definition: a library item that
says what is reported and how it is grouped, summed and laid out.

- **Data:** the kind of object (devices, functions, terminals, cables, connections, parts, pages …), a filter written
  in the format language, and the sort order.
- **Grouping and summing:** group by any property or format, such as part number for a parts list; sum, count or
  combine the rows of a group with the aggregates of the format language.
- **Columns:** each column is a format, so a column can compute, look up, replace and combine anything a block
  property can.
- **Layout:** a form (a table or a drawn form) and the pages it fills, as today.
- **Code where it is needed:** a definition can call a plugin in Rust or sandboxed WASM for summaries the format
  language cannot express, and plugins can add report definitions of their own.
- **For every user:** a report designer in the editor shows the definition as a table of columns, groups and
  filters with a live preview, and writes the same file. The built-in reports are shipped as definitions, so any of
  them can be copied and changed.
- Reports are incremental queries like any other result, so open reports stay up to date as the project changes.

### Future capabilities

These foundations carry later features:

| Future capability | Relies on |
| --- | --- |
| Circuit and control-logic simulation (#263) | Queries, jobs, branches |
| Short-circuit and arc-flash studies across variants | Units, determinism, branches |
| Thermal and lighting calculation (#278) | Jobs, GPU compute, results cache |
| Layout and routing optimisation | Cancellable jobs with partial results |
| Cross-project analytics | Columnar export, Postgres |

## Editing speed

| Budget (CI benchmark at 1,000 and 5,000 pages) | Target |
| --- | --- |
| Frame while panning or dragging; own edit visible | < 16 ms |
| Visible page and open reports up to date | < 100 ms |
| Open a project / switch page | < 1 s / < 50 ms |
| Page with 100,000 entities / 3D enclosure with 2,000 parts | 60 fps |
| Hit test or snap | < 1 ms |
| Edit affecting 10,000 block properties: visible page up to date | < 100 ms |

How the canvas meets them, as in a CAD program:

- A retained GPU scene with instanced symbols and a glyph atlas, so a frame redraws only what changed.
- An R-tree per page for selection and object snaps: endpoint, midpoint, intersection, perpendicular, tangent and
  centre.
- Window and crossing selection, grips and dynamic input; a keyboard command line with aliases beside the ribbon.
- In 3D: picking through a bounding volume tree, culling, level of detail, instancing, section views and mates.

## Windows

The editor works like a PDF editor with several documents and windows: any page or pane can be dragged out into a
window of its own, and every window has the whole toolset. All windows belong to one running app with one engine, so
they act as one program.

- **Pages in their own windows.** A page tab dragged out of the main window opens in a new window, on any monitor;
  dragged onto another window it joins that one. Several pages can be open side by side, also several views of the
  same page.
- **Full toolset in every window.** Each window has the ribbon, the quick access row, the status bar, its own panes
  and the command search, and every command and key works there. Panes already open in windows of their own (#268);
  pages and the full ribbon follow.
- **Any ribbon works on any page.** A ribbon does not belong only to the pages of its own window:
  - Commands on the selection (rotate, delete, properties, align) act on the shared selection, wherever it is.
  - A tool chosen in any ribbon (insert symbol, draw a wire, measure) applies where the user clicks next, also on a
    page in another window.
  - Page commands (page properties, renumber, print) act on the active page: the page last clicked in, marked by
    its frame in every window.
  - Project commands (checks, reports, exports) act on the project of the active page.
- **Several projects at once.** The app can hold several open projects. Each window shows which project it belongs
  to; panes such as the navigators follow the project of the window in front.
- **One engine, one state.** Every window reads the same in-memory model. An edit in one window appears in all of them
  in the next frame; undo, history, checks and block properties are per project, not per window.
- **Shared selection.** Selecting a device in one window selects it in every window that shows it: schematic, 3D
  view, bill of materials and PLC (cross-probing, #266).
- **Drag and drop between windows.** Symbols, devices, macros and parts drag from a pane or page in one window onto a
  page in another. Pages and objects dragged between two projects are copied with new IDs and take on the target
  project's standard (section [IDs](#ids)).
- **Kept layout.** The arrangement of windows and their pages is kept per workspace and restored when the project
  opens again; on fewer monitors the windows are gathered back.

**Workspaces per monitor setup.** People move between desks with different monitors, so a workspace remembers where
everything goes for one monitor setup:

- **What a workspace remembers:** the monitors it was made for (count, arrangement, resolution and scale, and each
  monitor's model and serial number where the system reports them), and the place and size of every window, pane
  and dialog on them.
- **Dialogs stay where they were put.** When a dialog is moved or resized, the current workspace keeps its place at
  once, without a save command. The next time it opens, in this workspace, it opens there.
- **Switching with the desk.** When the app starts or the monitors change, it looks for the workspace saved for the
  monitors now connected and switches to it, or asks first if the user prefers. Every workspace can also be chosen
  by hand.
- **Positions per monitor.** Places are stored relative to their monitor, with its scale, so they stay right when
  the monitors are arranged differently or the resolution changes. A window whose monitor is missing moves to the
  nearest one that is there.
- **Files of their own.** Each workspace is a JSON file in the user's settings folder, so workspaces can be copied
  to another computer or kept in sync with it.
- **Limit:** on Linux with Wayland the system decides where windows open, so places are kept for sizes and monitors
  only; on Windows, macOS and X11 they are kept exactly.

## Collaboration

| Mode | Runs | Storage |
| --- | --- | --- |
| Solo | Engine in the app | Project folder |
| Shared folder | The app of the first user to open the project hosts it for the others | Project folder on a network share |
| Team server | One server program on a machine in the network | A project folder per project |
| Enterprise | Several nodes, workers for heavy jobs | Project folders or Postgres |

Co-authoring works as in Microsoft 365 or Google Docs: one server process per open project puts every operation in
order and sends it to everyone; each client applies its own edits at once and rolls back the rare one the server
rejects.

- **Conflicts only per property:** different objects or properties never conflict. For the same property the later
  edit wins and both users are told.
- **Deleted objects:** an edit to an object someone else has deleted is rejected, and its author is told.
- **Automatic names are given by the host.** An operation that needs the next free device tag, wire number or page
  number asks for it, and the host fills it in when it puts the operation in order. Two people inserting a contactor
  at the same moment therefore get `-K5` and `-K6`, not two `-K5` that would be merged into one device.
- **Own edits are instant;** others' arrive after the network delay (1 to 5 ms in a local network, 20 to 50 ms in a
  regional cloud).
- **Presence, offline and locks:** live cursors and selections; offline edits are replayed on reconnect; hard locks
  remain only for bulk operations and released revisions.
- **Client numbers:** each user, device, agent or branch that joins gets one (section [IDs](#ids)), so offline edits
  never collide.
- **Server:** a gateway (TLS, accounts, Active Directory / LDAP and single sign-on, rights per operation), a document
  process per project, durable storage with continuous backup, results workers and a sync service. Client copies
  are encrypted and wiped when access is revoked.
- **Protocol:** versioned WebSocket messages `Join`, `Ops`, `Ack` / `Reject`, `Broadcast`, `Presence`, `Results` and
  `Fetch`. Today's page-lock server keeps working until co-authoring ships.

### Collaboration on a network share

Several people can work on one project folder on a network share without a server. The app of one of them hosts the
session, as the team server would; the others join it.

1. **Host.** The first user to open the project becomes the host. Their app writes a session file into the project
   folder with its address, port, a session key, the fingerprint of its certificate and a heartbeat time it renews
   every few seconds.
2. **Guests.** Whoever opens the project next reads the session file and connects directly to the host over the
   local network, with the protocol of the team server. Each guest gets its own client number.
3. **One writer.** Only the host writes the database on the share, in exclusive mode, which also lets SQLite's fast
   WAL journal work there. Guests never write it.
4. **Editing.** Guests see their own edits at once; the host puts every edit in order and sends it to all.
   Conflicts are handled per property, as on the server. Others' edits arrive within 1 to 5 ms on a local network.
5. **Handing over.** When the host closes the project, it hands the role to a connected guest, which already holds
   the current state and takes over writing.
6. **Host crash.** When the heartbeat stops, a guest takes over after a few seconds: the database recovers from its
   journal, and guests resend the edits the old host had not confirmed.
   - Every takeover raises a session number in the session file. A host that finds a higher number than its own,
     for example after its network came back, stops writing at once and rejoins as a guest, so two hosts never
     write at the same time.
7. **Permanent owner.** A project can name one machine that hosts whenever it runs, such as the lead engineer's
   computer or an always-on workstation. Others then join it.

**Safety.** Only people who can read the share can read the session key and join. The connection is encrypted, and
guests check the host's certificate against the fingerprint in the session file, so no other machine can pose as
the host.

**When guests cannot reach the host,** for example behind a firewall, they open the project read-only and are told
why. A user who works alone can also check the project out: the project is locked for others, edited in a local
working copy at local speed, and written back to the share as one complete replacement on closing.

### Mark-up and review

People who do not edit the project, on the shop floor, at the customer or on site, mark up the drawings of the
latest project rather than a printout:

- **On the server.** A team server, or the project server today, serves a viewer of the latest state of each project
  in the browser, on a computer, a tablet or a phone. It shows pages, the 3D view and reports, and every change is
  visible as soon as it is made.
- **Mark-ups** are comments, redlines, text, highlights, stamps and photos, placed on a page, on an object or in 3D.
  They are objects of their own on a review layer: they are saved as operations, with their author and time, but
  never change the engineering data.
- **Tied to objects.** A mark-up on a device or a wire stays with it when the page is rearranged, and shows the
  revision it was made on.
- **Worked off in the editor:** engineers see the mark-ups live, answer them, accept them as a change, or reject
  them; the state of each one is kept and listed in the review overview.
- **Rights:** viewers can be given the right to mark up only, per project, without the right to edit.
- **Offline:** a tablet can take a project with it and make mark-ups without a connection; they are sent when it is
  back online.
- **An app later.** The viewer comes first, in the browser, from the same engine and views as the editor. A tablet
  and phone app with its own touch interface is a separate piece of work, started once the platform is stable.

## Agents and automation

OpenECraft is designed for AI agents as much as for people. Whatever an agent uses to reach it, now or later, it gets
the same powers as the editor.

- **One command registry for every front end.** Every function of the editor is a command of a plugin; the Rust API,
  the command line, the MCP server and any future protocol take their commands from the same registry, so nothing is
  available only in the editor.
- **Without the editor.** The engine runs headless: an agent creates, opens, changes, checks and exports projects
  through the command line, MCP or the API without the editor ever starting.
- **Through the files.** The project folder is readable: library items are JSON files with a published schema per
  kind, and the database's tables are documented. An agent can write library files directly; the engine validates
  them and applies them as operations. The database itself is changed only through operations, never written
  directly, so it can never be left inconsistent.
- **Skills that work like the software.** So that an agent editing files never breaks anything, every release ships
  an agent skill set:
  - context files for every kind of file: what it holds, its schema, its rules, the item numbering and examples;
  - scripts that validate a file, write it in the fixed key order, compute its hash and update its revision,
    previous hash and changed date. They run the engine's own code through the command line, so a file a script
    accepts is a file the editor accepts;
  - the steps an agent follows: read the context, edit, run the validation, and only then hand the file over.
  CI runs every script against the engine and every example in the context files, so the skills cannot drift from
  the software.
- **Side by side with people.** When a project is open in the editor, the editor hosts a session, as on a network
  share, and the command line or MCP server of an agent joins it as a guest instead of opening the files a second
  time. Agent and person then work in the same project at the same time without taking focus from each other: the
  agent's edits appear live, its selection is shown as presence, and either can undo its own work. When the editor
  is not open, the agent's process is the host, and an editor that opens the project joins it. On a team server,
  editor and agent both join the server.
- **Local agents connect locally.** For agents on the same computer the host opens a local channel (a named pipe or
  Unix socket) with a session key, not a network port, so nothing outside the computer can join.
- **Its own identity.** Every agent gets its own client number and appears as itself in the history, the audit
  views and presence; rights can be set per agent, for example read-only or branches only.
- **Safe ways to work:** a dry run that previews an agent's operations as a diff, branches that people review and
  merge, and batches that change much at once and recompute once (section
  [Operations and history](#operations-and-history)).
- **Understanding a project:** the full history, the query language over the project graph and the reference pages
  of every property, command and check give an agent what it needs to analyse how a project was made and why.

## Schema evolution and versions

**In short:** files and versions only move forward. Old files always open; a newer file opens read-only in an older
app.

| Change | How it is done |
| --- | --- |
| Add a property or kind | A registry entry and a new version; a shipped property also gets its column in the upgrade step |
| Rename | A forward upgrade step |
| Remove | Move the data first |

Old operations are upgraded when read, never rewritten.

- **Forward only:** files are upgraded on open. This also fixes silent data loss: today's model drops unknown fields
  on save.
- **Old files always open:** upgrade steps are kept, plus a standalone converter for very old formats, because machine
  documentation must stay readable for years.
- **Baseline:** the first release with this architecture, file format 3, is the start. From then on every version
  only moves forward from the one before, and every later release can upgrade every file written since the
  baseline. Files from before the baseline are converted once, by the converter, on the way in.
- **Upgrade before opening:** a project in an older format is upgraded before it opens, after a backup is made. A
  project in a newer format than the app opens read-only on a local installation and not at all on a server.
- **Same version on a server:** a server, and the host of a shared session, accept only clients of their own
  version, and upgrade every project to their format before anyone opens it. Updating a team means updating server
  and clients together.
- **Support window:** each release is supported for a fixed period. Local installations get a warning when theirs
  ends, not a lock. Usage counts are anonymous and opt-in.
- **Self-describing:** a project carries its schema definitions. Names are namespaced: `core.*`, `company.*`,
  `plugin.*`.

## Open questions

These are open for discussion; comments are welcome on each.

| # | Question | Options |
| --- | --- | --- |
| 1 | The default numbering tree: which areas, categories and groups, and their numbers | Start from IEC 81346-2 classes, or from the categories in [eplan-reference/structure.md](eplan-reference/structure.md) |
| 2 | The syntax of the format language | Closer to a spreadsheet formula, or to a small programming language as in the examples |
| 3 | Which standards ship with OpenECraft beside General and IEC | NFPA, GB, GOST, JIS, depending on contributors |
| 4 | Sort keys for pages | Only beside page numbers, or allowed to differ from them |
| 5 | How long a release is supported | A fixed number of months, or until the next major release |
| 6 | Whether the full history is kept by default for every project | Kept by default, or switched on per project |
| 7 | Which exports keep the hidden IDs | Only OpenECraft's own formats, or also AutomationML and other interchange formats that have room for them |
