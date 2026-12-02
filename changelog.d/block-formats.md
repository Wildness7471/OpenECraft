- **Block properties:** a property definition can have a format (the format language) that computes its value
  for every object. Names in the format are bound to the properties' ids when the definition is saved, so a
  renamed property keeps the same value and only its name changes in the format text (comments and layout stay).
  Formats that read each other share one budget of 10,000 steps and nest at most 16 deep; a format that is
  over budget, reads itself in a cycle or reads a removed property shows `#ERR` with the reason instead of a
  value, and the other block properties are still computed. A value set at an override level the definition
  allows wins over the format; where no level is allowed, setting a value is refused. `define_property` takes
  `format`, and the new command `eval_format` shows the value, the steps and the properties a format reads
  (command line, MCP and the editor's plugins).
