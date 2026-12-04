//! The format language of block properties (roadmap 2.7, ADR 0007): one small
//! expression language with `let`, `if`, `match`, operators, quantities with units and a
//! few functions, bounded by a step budget and computed with a portable math library.
//! This module is the core: lexer, parser, syntax tree, printer, values and the tree
//! evaluator. It knows no model: names and paths are asked of a [`Resolve`].
//! `formula` is the template dialect on top of it.
//!
//! Syntax in short (`docs/architecture.md`):
//!
//! ```text
//! -- a comment to the end of the line
//! let voltage = coalesce(rated_voltage, 230 V)
//! match voltage { < 50 V => "SELV", 50 V .. 1 kV => "LV", _ => "MV" }
//! if rated_current > 10 A { join(" ", name, rated_current) } else { name }
//! ```
//!
//! A unit is read only directly after a number and only when no `(` follows and the word
//! is no keyword: `10 A`, `2.5 mm²` and `5 min` are quantities, `min(a, b)` is a
//! function, `1e3` is a number, `e` alone is the constant, and `3 in` is not 3 inches
//! (`in` is a keyword). A `--` always starts a comment: write `5 - -3`, not `5--3`.
//!
//! Texts and lists are bounded in size ([`MAX_SIZE`]) and trees in depth ([`MAX_DEPTH`]).
//! The template dialect ([`Dialect::Template`]) has none of this syntax: the formulas of
//! templates are read as they always were.

mod compile;
mod cost;
mod eval;
mod functions;
mod lex;
mod parse;
mod print;
mod sets;
mod value;

pub use compile::{compile, Program};
pub use cost::estimate;
pub use eval::{evaluate, Elem, Options, Outcome, Resolve, ResolveError, Step, DEFAULT_BUDGET, LAZY_FUNCTIONS, MAX_SIZE};
pub use sets::element_arguments;
pub use functions::{find as find_function, functions, Builtin, Function};
pub use lex::{find_unit, Dialect, FormatError, Span, KEYWORDS};
pub use parse::{parse, parse_dialect, Arg, Arm, Bin, Expr, Kind, Pattern, Seg, Un, MAX_DEPTH, TEMPLATE_MAX_DEPTH};
pub use print::print;
pub use value::{civil_from_days, date_text, days_from_civil, number_text, Value};

/// The version of the language; stored formats say which one they were written for, so
/// that later changes can upgrade old formats.
pub const LANGUAGE_VERSION: u32 = 1;

/// The names a format reads (the first step of every path that is not a `let` variable),
/// each once, in the order of the text.
pub fn names(expr: &Expr) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for segs in paths(expr) {
        if !out.contains(&segs[0].name) {
            out.push(segs[0].name.clone());
        }
    }
    out
}

/// The depth of a tree, counted without recursion: the levels of the evaluator's own
/// recursion one evaluation of it nests (at most [`MAX_DEPTH`] for a parsed format).
pub fn depth(expr: &Expr) -> usize {
    fn children(e: &Expr) -> Vec<&Expr> {
        match &e.kind {
            Kind::Num(_) | Kind::Quantity(..) | Kind::Text(_) | Kind::Bool(_) | Kind::Empty => Vec::new(),
            Kind::Path(segs) => segs.iter().filter_map(|s| s.index.as_deref()).collect(),
            Kind::List(items) => items.iter().collect(),
            Kind::Unary(_, x) => vec![x],
            Kind::Binary(_, a, b) | Kind::In(a, b) | Kind::Let(_, a, b) => vec![a, b],
            Kind::Between(a, b, c) => vec![a, b, c],
            Kind::Call(_, args) => args.iter().map(|a| &a.value).collect(),
            Kind::If(c, t, o) => [Some(&**c), Some(&**t), o.as_deref()].into_iter().flatten().collect(),
            Kind::Match(v, arms) => {
                let mut out = vec![&**v];
                for arm in arms {
                    out.push(&arm.body);
                    for p in &arm.patterns {
                        match p {
                            Pattern::Any => {}
                            Pattern::Value(x) | Pattern::Cmp(_, x) => out.push(x),
                            Pattern::Range(a, b) => out.extend([a, b]),
                        }
                    }
                }
                out
            }
        }
    }
    let (mut deepest, mut stack) = (0, vec![(expr, 1)]);
    while let Some((e, d)) = stack.pop() {
        deepest = deepest.max(d);
        stack.extend(children(e).into_iter().map(|c| (c, d + 1)));
    }
    deepest
}

/// Every path a format reads that is not a `let` variable, with the places of its names, in
/// the order of the tree (the paths inside an index come after the path they index).
pub fn paths(expr: &Expr) -> Vec<&[Seg]> {
    fn walk<'a>(e: &'a Expr, bound: &mut Vec<&'a str>, out: &mut Vec<&'a [Seg]>) {
        match &e.kind {
            Kind::Path(segs) => {
                if let Some(first) = segs.first() {
                    // Only a single name without an index is a `let` variable (as in the evaluator).
                    let variable = segs.len() == 1 && first.index.is_none() && bound.contains(&first.name.as_str());
                    if !variable {
                        out.push(segs);
                    }
                }
                for s in segs {
                    // A filter is read at each element, its names are the element's.
                    if let Some(i) = s.index.as_deref().filter(|i| !sets::is_filter(i)) {
                        walk(i, bound, out);
                    }
                }
            }
            Kind::List(items) => items.iter().for_each(|i| walk(i, bound, out)),
            Kind::Unary(_, x) => walk(x, bound, out),
            Kind::Binary(_, a, b) | Kind::In(a, b) => {
                walk(a, bound, out);
                walk(b, bound, out);
            }
            Kind::Between(a, b, c) => [a, b, c].iter().for_each(|x| walk(x, bound, out)),
            Kind::Call(name, args) => {
                let scoped = if sets::is_set_call(name, args) { sets::element_arguments(name) } else { 0..0 };
                for (i, a) in args.iter().enumerate() {
                    if !scoped.contains(&i) {
                        walk(&a.value, bound, out);
                    }
                }
            }
            Kind::If(c, t, o) => {
                walk(c, bound, out);
                walk(t, bound, out);
                if let Some(o) = o {
                    walk(o, bound, out);
                }
            }
            Kind::Let(name, value, body) => {
                walk(value, bound, out);
                bound.push(name.as_str());
                walk(body, bound, out);
                bound.pop();
            }
            Kind::Match(v, arms) => {
                walk(v, bound, out);
                for arm in arms {
                    for p in &arm.patterns {
                        match p {
                            Pattern::Any => {}
                            Pattern::Value(x) | Pattern::Cmp(_, x) => walk(x, bound, out),
                            Pattern::Range(a, b) => {
                                walk(a, bound, out);
                                walk(b, bound, out);
                            }
                        }
                    }
                    walk(&arm.body, bound, out);
                }
            }
            Kind::Num(_) | Kind::Quantity(..) | Kind::Text(_) | Kind::Bool(_) | Kind::Empty => {}
        }
    }
    let mut out = Vec::new();
    walk(expr, &mut Vec::new(), &mut out);
    out
}

#[cfg(test)]
mod tests;
