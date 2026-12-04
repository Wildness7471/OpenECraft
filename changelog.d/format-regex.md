- **Regular expressions in formats:** the format language of block properties has `regex_match`, `regex_find`,
  `regex_find_all`, `regex_replace` (with `$1` and `${name}` for the groups), `regex_split` and `regex_captures`.
  Patterns have Unicode classes, named groups, the flags `i`, `m`, `s` and `x`, and also backreferences and
  look-arounds. A pattern that backtracks past the steps a format has left gives an error value instead of
  freezing the editor, the same on every computer. A pattern written in the format is checked when the format is
  saved.
- **Replacement tables:** `replace(value, "colours")` maps a value to another text, for example `PE` to
  `green-yellow`, from a table of the project or of the property library; a table written in the format
  (`replace(value, [["PE", "gn-ye"]], "colours")`) is asked first and may fall back to a stored one, and a table of the
  project may fall back to the global one of the same name. A value no table lists stays as it is. The commands
  `define_replacement_table` and `remove_replacement_table` (command line, MCP and the Plugins tab) keep the
  tables; the global ones travel with the exported property library. A table that a format uses cannot be removed.
