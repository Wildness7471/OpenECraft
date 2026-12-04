//! Regular expressions: `regex_match`, `regex_find`, `regex_find_all`, `regex_replace`,
//! `regex_split` and `regex_captures` (decision 10 of plan 2-7), on `fancy-regex`.
//!
//! A pattern without backreferences and look-arounds is run by the linear time engine of
//! `regex-automata`, so no input makes it slow. One with them backtracks: its backtrack
//! limit is the steps the evaluation has left (times [`BACKTRACKS_PER_STEP`], rounded down
//! to a power of two so that the compiled patterns can be kept), and a pattern that
//! exceeds it gives the error value of a format over its budget, on every computer the
//! same. A call pays before it runs for the sizes of its text and its pattern, and a step
//! more for every match it takes.
//!
//! Patterns are compiled once: a literal pattern is checked when the format is parsed
//! ([`check_literals`], a bad one is an error of the format) and kept, a computed one goes
//! through the same small cache, keyed by pattern, flags and limit. Flags are letters:
//! `i` (ignore case), `m` (`^` and `$` at every line), `s` (`.` matches a line break) and
//! `x` (blanks and `#` comments in the pattern). A blank text or a blank pattern gives a
//! blank value. The functions are listed here for their arity and cost; the evaluators call
//! [`call`], which has what they cannot give a plain function: the steps left.

use super::eval::{weight_of, Eval, Fail, Res, MAX_SIZE, WEIGHT_PER_STEP};
use super::functions::{function, too_long, Function};
use super::parse::{children, Expr, Kind};
use super::value::Value;
use super::FormatError;
use fancy_regex::{Error, Regex, RegexBuilder, RuntimeError};
use openecraft_i18n::tr_fmt;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

pub(super) const FUNCTIONS: &[Function] = &[
    function("regex_match", 2, Some(3), cost, never),
    function("regex_find", 2, Some(3), cost, never),
    function("regex_find_all", 2, Some(3), cost, never),
    function("regex_replace", 3, Some(4), cost, never),
    function("regex_split", 2, Some(3), cost, never),
    function("regex_captures", 2, Some(3), cost, never),
];

/// How many backtracks of a pattern one step of the budget pays for.
const BACKTRACKS_PER_STEP: usize = 64;

/// The longest pattern, in bytes.
pub const MAX_PATTERN: usize = 1_000;

/// The size a compiled pattern may take (bytes, also of its lazy DFA).
const COMPILED_SIZE: usize = 1 << 20;

/// The compiled patterns kept; the cache is emptied when it is full.
const CACHE_SIZE: usize = 64;

/// The steps a call pays for its sizes: the text, the pattern and, for a pattern that
/// backtracks, the two together. Without values, what does not depend on them.
fn cost(values: &[Value]) -> u64 {
    match values {
        [text, pattern, ..] => {
            let (t, p) = (weight_of(text), weight_of(pattern));
            2 + (t / WEIGHT_PER_STEP + p / 8 + t.saturating_mul(p) / (WEIGHT_PER_STEP * 100)) as u64
        }
        _ => 2,
    }
}

/// The code of the table: never run, the evaluators call [`call`] for these names.
pub(super) fn never(_: &[Value]) -> Result<Value, String> {
    Err(tr_fmt!("This function runs only inside the evaluator"))
}

/// Whether this is a function [`call`] runs.
pub(super) fn is_regex(name: &str) -> bool {
    FUNCTIONS.iter().any(|f| f.name == name)
}

// ------------------------------------------------------------------------ the cache

#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    pattern: String,
    flags: String,
    limit: usize,
}

thread_local! {
    static CACHE: RefCell<HashMap<Key, Arc<Regex>>> = RefCell::new(HashMap::new());
}

/// The backtrack limit for an evaluation with this many steps left.
fn limit_of(left: u64) -> usize {
    let n = usize::try_from(left).unwrap_or(usize::MAX).max(1).saturating_mul(BACKTRACKS_PER_STEP);
    1 << (usize::BITS - 1 - n.leading_zeros())
}

/// The backtrack limit of a format that has its whole budget left (what [`check_literals`] compiles with).
fn full_limit() -> usize {
    limit_of(super::eval::DEFAULT_BUDGET)
}

/// The compiled pattern, from the cache or newly compiled; or why it is not one.
fn compiled(pattern: &str, flags: &str, limit: usize) -> Result<Arc<Regex>, String> {
    let key = Key { pattern: pattern.to_string(), flags: flags.to_string(), limit };
    if let Some(found) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return Ok(found);
    }
    if pattern.len() > MAX_PATTERN {
        return Err(tr_fmt!("The regular expression is longer than {} characters", MAX_PATTERN));
    }
    let mut builder = RegexBuilder::new(pattern);
    for flag in flags.chars() {
        match flag {
            'i' => builder.case_insensitive(true),
            'm' => builder.multi_line(true),
            's' => builder.dot_matches_new_line(true),
            'x' => builder.ignore_whitespace(true),
            c if c.is_whitespace() => &mut builder,
            c => return Err(tr_fmt!("Unknown flag {} of a regular expression (use i, m, s or x)", c)),
        };
    }
    builder.backtrack_limit(limit).delegate_size_limit(COMPILED_SIZE).delegate_dfa_size_limit(COMPILED_SIZE).max_prog_size(COMPILED_SIZE);
    let regex = Arc::new(builder.build().map_err(|e| tr_fmt!("Invalid regular expression {}: {}", pattern, e))?);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= CACHE_SIZE {
            c.clear();
        }
        c.insert(key, regex.clone());
    });
    Ok(regex)
}

/// The number of patterns the cache holds (for tests).
#[cfg(test)]
pub(super) fn cached() -> usize {
    CACHE.with(|c| c.borrow().len())
}

// -------------------------------------------------------------- literals at parse time

/// The first literal pattern of a format that is no regular expression, as an error of the
/// format at the place of the pattern. The pattern is compiled into the cache, so a run of
/// the format finds it there. Only patterns written as text are looked at; so are the flags
/// (a flag that is no text leaves the pattern unchecked, it might need it).
pub(super) fn check_literals(root: &Expr) -> Result<(), FormatError> {
    let mut stack = vec![root];
    let mut kids = Vec::new();
    while let Some(e) = stack.pop() {
        if let Kind::Call(name, args) = &e.kind {
            if is_regex(name) && args.iter().all(|a| a.name.is_none()) {
                if let (Some(pattern), flags) = (args.get(1), args.get(if name == "regex_replace" { 3 } else { 2 })) {
                    let flags = match flags.map(|f| &f.value.kind) {
                        None => Some(""),
                        Some(Kind::Text(t)) => Some(t.as_str()),
                        Some(_) => None,
                    };
                    if let (Kind::Text(p), Some(flags)) = (&pattern.value.kind, flags) {
                        if !p.is_empty() {
                            compiled(p, flags, full_limit()).map_err(|m| FormatError::new(pattern.value.span, m))?;
                        }
                    }
                }
            }
        }
        kids.clear();
        children(e, &mut kids);
        stack.extend(kids.iter().copied());
    }
    Ok(())
}

// ------------------------------------------------------------------------- the calls

fn runtime(e: Error) -> Fail {
    match e {
        Error::RuntimeError(RuntimeError::BacktrackLimitExceeded | RuntimeError::StackOverflow) => Fail::Budget,
        other => Fail::Error(tr_fmt!("The regular expression failed: {}", other)),
    }
}

/// Runs a function of this module with its evaluated values; `None` when the name is none of them.
pub(super) fn call(ev: &mut Eval, name: &str, a: &[Value]) -> Option<Res> {
    is_regex(name).then(|| run(ev, name, a))
}

fn run(ev: &mut Eval, name: &str, a: &[Value]) -> Res {
    if a[0].is_empty() || a[1].is_empty() {
        return Ok(Value::Empty);
    }
    let replacing = name == "regex_replace";
    let flags = a.get(if replacing { 3 } else { 2 }).map(Value::text).unwrap_or_default();
    let left = ev.options.budget.saturating_sub(ev.steps);
    let re = compiled(&a[1].text(), &flags, limit_of(left))?;
    let owned = a[0].text();
    let text: &str = &owned;
    match name {
        "regex_match" => Ok(Value::Bool(re.is_match(text).map_err(runtime)?)),
        "regex_find" => match re.find(text).map_err(runtime)? {
            Some(m) => Ok(Value::Text(m.as_str().to_string())),
            None => Ok(Value::Empty),
        },
        "regex_find_all" => {
            let mut out = Vec::new();
            for m in re.find_iter(text) {
                ev.charge_steps(1)?;
                out.push(Value::Text(m.map_err(runtime)?.as_str().to_string()));
            }
            Ok(Value::List(out))
        }
        "regex_split" => {
            let mut out = Vec::new();
            for part in re.split(text) {
                ev.charge_steps(1)?;
                out.push(Value::Text(part.map_err(runtime)?.to_string()));
            }
            Ok(Value::List(out))
        }
        "regex_captures" => match re.captures(text).map_err(runtime)? {
            Some(c) => Ok(Value::List((0..c.len()).map(|i| c.get(i).map_or(Value::Empty, |m| Value::Text(m.as_str().to_string()))).collect())),
            None => Ok(Value::Empty),
        },
        _ => {
            let replacement = a[2].text();
            let (mut out, mut last) = (String::new(), 0);
            for c in re.captures_iter(text) {
                ev.charge_steps(1)?;
                let c = c.map_err(runtime)?;
                let Some(whole) = c.get(0) else { continue };
                out.push_str(&text[last..whole.start()]);
                c.expand(&replacement, &mut out);
                last = whole.end();
                if out.len() > MAX_SIZE {
                    return Err(Fail::Error(too_long()));
                }
            }
            out.push_str(&text[last..]);
            Ok(Value::Text(out))
        }
    }
}

#[cfg(test)]
mod tests;
