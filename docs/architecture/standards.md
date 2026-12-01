# Standards and structure identifiers

How a project lists its standards and resolves library items through them, what happens to connections and copies when standards change, and how structure identifiers are stored and written.

## Standards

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
  (section [Storage](storage.md#storage)), so it opens and draws without the company's libraries. Adding a standard to the list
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

## Structure identifiers

Structure identifiers start from EPLAN's aspects and prefixes ([structure.md](../eplan-reference/structure.md#11-structure-identifiers-and-structure-boxes), [03-structure.md](../eplan-reference/03-structure.md)), but every prefix and every sub-identifier separator can be changed per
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
| One prefix may start another (`=` and `==`); the longest one that matches wins | EPLAN's defaults work this way ([E-03-009](../eplan-reference/03-structure.md)) |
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
- A user-defined aspect gets its own prefix and separator under the same rules.
- Import maps EPLAN's prefixes ([E-03-009](../eplan-reference/03-structure.md)) and separators to the project's; export writes them in the target's form.
- **Downstream systems.** PLC programs, labelling printers and ERP systems accept fewer characters than tags may
  hold. Each exporter declares what its target accepts and maps the rest, for example a space to `_`, and lists every
  tag it had to change, so nothing is changed silently.

**White space in identifiers.** Spaces are allowed inside every identifier (`-K1 A`), but not at the start or end, and
never two in a row; the editor refuses such a value and says why. Other white space, such as a line break or a tab,
is allowed where a multi-line value makes sense and is shown with a visible mark (`¶` for a line break, `→` for a
tab), so it can never be mistaken for a space.
