- **Function library of the format language:** a format of a block property can now call more than sixty functions, the
  same in the editor, in the command line and on the web. Text: `upper`, `lower`, `title`, `trim`, `part`, `left`,
  `right`, `pad`, `pad_left`, `pad_right`, `repeat`, `length`, `starts_with`, `ends_with`, `contains`, `index_of`,
  `count_of`, `split`, `like` and `ilike` (wildcards `*` and `?`), `digits`, `lang` (one language of a multilingual
  text) and `format(value, pattern)` for numbers (`#,##0.00`), dates (`dd.MM.yyyy`) and quantities (`0.0 mA`).
  Mathematics: `exp`, `ln`, `log`, the trigonometric functions (they take radians or an angle such as `90 deg`),
  `deg`, `rad`, `trunc`, `round_even` (half to even), `round_to` (to a step such as 0.5), `clamp`, `gcd`, `lcm`,
  equality within a tolerance (`near`, `near_percent`) and the logic functions `nand`, `nor`, `xnor` and `implies`.
  Also `lookup` in a list of pairs, `on_error(value, fallback)`, the units `convert`, `unit_of` and `value_of`, and
  dates (`date`, `year`, `month`, `day`, `weekday`, `day_of_year`, `days_between`, `add_days`, `add_months`,
  `add_years`), which only know the dates they are given and never read the clock. The mathematics comes from one
  portable library, so a result has the same last digit on every platform. Every call counts in the step budget by
  what it does and by the size of the texts it looks at, and a call with constant numbers or dates is computed when
  the format is compiled. The formulas of project templates keep the functions they had.
