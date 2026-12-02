- **One expression language under the template formulas:** the formulas of project templates are now read by
  the new format language core (units, `let`, `match`, a step budget and a limit on the size of texts and
  lists; the base of the block properties of roadmap 2.7). Formulas written as before give the same values and
  the same messages; the one difference is that a formula nested more than 80 levels deep (a sum of more than
  80 terms, more than 80 `if` calls inside one another) is refused with "The formula is nested too deeply".
