- **Sets, filters and aggregates in formats:** a format of a block property can now read sets of objects and
  calculate with them. A path leads through the functions of a device (`device_functions`), the connection points of a
  function or a device (`connection_points`), what a connection point is wired to (`target`, through the points
  where wires meet), and to the page and the project, so that `sum(connection_points.target.cross_section)` adds
  the cross-sections of everything a device is wired to. A condition in square brackets filters a set
  (`connection_points[kind = "PE"]`), and `filter`, `map`, `sort`, `distinct`, `first`, `last`, `nth`, `any`, `all`
  and `none` work on sets and on lists, with the names of the element read first inside them. The aggregates
  `count`, `sum`, `avg`, `min`, `max`, `median`, `mode`, `stddev` and `distinct_count` take a set or a list; of an
  empty set they give 0 for `count`, `sum` and `distinct_count` and an empty value for the others, never an
  error. A set is read as one read and every element costs one step of the budget, so the estimated cost of a
  format grows with the sets it reads in the project. The editor, the command line and the web run the same code
  on the tree and on the compiled program, with equal results.
