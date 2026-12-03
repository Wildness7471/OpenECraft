- **Compiled formats:** every format of a block property now runs as a compiled program (constant work is
  folded and a `let` value is computed once), kept by the bound text so it is compiled once and again only
  when the format changes. The estimated cost of a format, the steps of its longest way through the program
  (what a set it reads may weigh in the project is counted), is shown in the property definition editor, and
  the new check "Expensive formats" warns about a format estimated at more than 2000 steps (a fifth of its
  budget). The new command `check_format` (command line, MCP and the editor's plugins) checks the text of a
  format without evaluating it: its syntax, the properties its names stand for and its estimated steps. The
  star-delta example has a block property, the drive label, computed from the drive power.
