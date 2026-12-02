//! Block properties (roadmap 2.7): the value of a property whose definition has a format
//! ([`FormatDef`]) is computed by the format language of `format_lang`, reading other
//! properties through the same paths `schema::path` gives the API. This module binds the
//! names of a format to property ids when the definition is saved, evaluates it with a
//! bounded budget, finds cycles and keeps the text right when a property is renamed.
//!
//! One evaluation, however many block properties read each other, shares one step budget
//! ([`format_lang::DEFAULT_BUDGET`]) and nests at most [`MAX_NESTING`] deep; a cycle gives
//! every property in it an error value. The state of a running evaluation is thread local,
//! so a read through `properties::get` from inside a format sees the same budget and stack.

use crate::format_lang::{self, Dialect, Expr, FormatError, Options, Resolve, ResolveError, Seg, Step, Value};
use crate::model::properties::{Binding, FormatDef, ObjectClass, PropDef, PropId};
use crate::model::Project;
use crate::properties::{self, Object, PropValue};
use crate::schema::path::{self, Located, Path};
use crate::schema::{self, Schema};
use openecraft_i18n::tr_fmt;
use std::cell::RefCell;

/// How deep block properties may read each other. Every level evaluates a tree of up to
/// `format_lang::MAX_DEPTH` levels, so this keeps the stack small.
pub const MAX_NESTING: usize = 16;

/// What a block property shows instead of a value that could not be computed; the message
/// is [`error`].
pub const ERROR_TEXT: &str = "#ERR";

/// A property read while a format was evaluated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// The object as `schema::path::reference` writes it.
    pub object: String,
    /// The key with its index.
    pub key: String,
}

/// The result of evaluating a format.
#[derive(Clone, Debug, PartialEq)]
pub struct Computed {
    /// The value, or `Value::Error` with a translated message.
    pub value: Value,
    /// The steps taken, those of the block properties it read included.
    pub steps: u64,
    /// What was read, each once, in the order of the reads.
    pub reads: Vec<Read>,
}

// -------------------------------------------------------------------------- binding

/// A syntax error as a message with its place.
pub fn describe(text: &str, e: &FormatError) -> String {
    let at = text.get(..e.span.start).map_or(0, |t| t.chars().count()) + 1;
    tr_fmt!("{} (at character {})", e.message, at)
}

/// Parses the text of a format; an empty text is no format.
pub fn parse(text: &str) -> Result<Expr, FormatError> {
    format_lang::parse_dialect(text, Dialect::Format)
}

/// The classes of the objects a definition's value is computed for.
pub(crate) fn classes_of(d: &PropDef) -> Vec<ObjectClass> {
    if d.kinds.is_empty() { vec![d.class] } else { d.kinds.clone() }
}

/// The format of a definition for a text: the text checked and its names bound to the ids of
/// the properties they stand for. A name no property has stays unbound: it is looked up by
/// name when the format is evaluated, and gives an error there. Built-in properties are not
/// bound, their ids and names never change.
pub fn bind(prj: &Project, d: &PropDef, text: &str) -> Result<FormatDef, String> {
    if text.trim().is_empty() {
        return Ok(FormatDef::default());
    }
    let expr = parse(text).map_err(|e| describe(text, &e))?;
    let classes = classes_of(d);
    let mut bindings = Vec::new();
    for segs in format_lang::paths(&expr) {
        let names: Vec<String> = segs.iter().map(|s| s.name.clone()).collect();
        let Ok(Some((skipped, target))) = path::naming(prj, &classes, &names) else { continue };
        if target.id.is_none() || target.id.is_builtin() {
            continue;
        }
        let (first, last): (&Seg, &Seg) = (&segs[skipped], &segs[segs.len() - 1]);
        let b = Binding { start: first.span.start, end: last.span.end, id: target.id };
        if !bindings.contains(&b) {
            bindings.push(b);
        }
    }
    bindings.sort_by_key(|b| (b.start, b.end));
    Ok(FormatDef { version: format_lang::LANGUAGE_VERSION, text: text.to_string(), bindings })
}

/// Whether the text a binding covers still names the property with this key.
fn names_key(text: &str, key: &str) -> bool {
    let short = schema::short_name(key);
    text == key || text == short || text.ends_with(&format!(".{short}"))
}

// -------------------------------------------------------------------------- rename

/// Rewrites the places of a renamed property in the text of a format: only the spans bound
/// to `id` are replaced (in the form the text used: the full key, the short name, or a
/// class prefix and the short name), so comments and layout stay and the other bindings move
/// with the text. `short_ok` says whether the new short name finds this property alone where
/// the format reads it. Returns the number of places changed.
pub fn rename_in(f: &mut FormatDef, id: PropId, old_key: &str, new_key: &str, short_ok: bool) -> usize {
    let (old_short, new_short) = (schema::short_name(old_key), schema::short_name(new_key));
    let mut out = String::with_capacity(f.text.len() + 16);
    let mut bindings = Vec::with_capacity(f.bindings.len());
    let mut at = 0;
    let mut changed = 0;
    let mut spans = f.bindings.clone();
    spans.sort_by_key(|b| (b.start, b.end));
    for b in spans {
        let Some(old) = f.text.get(b.start..b.end).filter(|_| b.start >= at) else { continue };
        let new = if b.id != id {
            old.to_string()
        } else if old == old_key {
            new_key.to_string()
        } else if old == old_short && short_ok {
            new_short.to_string()
        } else if let Some(prefix) = old.strip_suffix(old_short).filter(|p| p.ends_with('.') && short_ok) {
            format!("{prefix}{new_short}")
        } else if names_key(old, old_key) {
            new_key.to_string()
        } else {
            old.to_string()
        };
        out.push_str(&f.text[at..b.start]);
        let start = out.len();
        out.push_str(&new);
        if b.id == id && new != old {
            changed += 1;
        }
        bindings.push(Binding { start, end: out.len(), id: b.id });
        at = b.end;
    }
    out.push_str(&f.text[at..]);
    f.text = out;
    f.bindings = bindings;
    changed
}

// -------------------------------------------------------------------------- evaluation

struct Ctx {
    /// The block properties being computed, outermost first.
    stack: Vec<(Object, String)>,
    /// Evaluations running (an ad hoc one counts too).
    active: usize,
    /// The steps left for everything the outermost evaluation runs.
    pool: u64,
}

thread_local! {
    static CTX: RefCell<Ctx> = const { RefCell::new(Ctx { stack: Vec::new(), active: 0, pool: 0 }) };
}

/// Leaves the evaluation entered by [`enter`], also when the evaluation panics.
struct Guard {
    framed: bool,
}

impl Drop for Guard {
    fn drop(&mut self) {
        CTX.with(|c| {
            if let Ok(mut c) = c.try_borrow_mut() {
                c.active = c.active.saturating_sub(1);
                if self.framed {
                    c.stack.pop();
                }
            }
        });
    }
}

/// Enters an evaluation of the property `frame` of an object (`None` for a text without
/// a property); returns the steps it may take, or why it must not run.
fn enter(frame: Option<(&Object, &str)>) -> Result<(Guard, u64), String> {
    CTX.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((obj, key)) = frame {
            if let Some(at) = c.stack.iter().position(|(o, k)| o == obj && k == key) {
                let chain: Vec<&str> = c.stack[at..].iter().map(|(_, k)| k.as_str()).chain(std::iter::once(key)).collect();
                return Err(tr_fmt!("Block properties read each other in a cycle: {}", chain.join(" > ")));
            }
        }
        if c.active >= MAX_NESTING {
            return Err(tr_fmt!("Block properties are nested more than {} deep", MAX_NESTING));
        }
        if c.active == 0 {
            c.pool = format_lang::DEFAULT_BUDGET;
        }
        c.active += 1;
        if let Some((obj, key)) = frame {
            c.stack.push((obj.clone(), key.to_string()));
        }
        Ok((Guard { framed: frame.is_some() }, c.pool))
    })
}

fn spend(steps: u64) {
    CTX.with(|c| {
        if let Ok(mut c) = c.try_borrow_mut() {
            c.pool = c.pool.saturating_sub(steps);
        }
    });
}

fn failed(message: String) -> Computed {
    Computed { value: Value::Error(message), steps: 0, reads: Vec::new() }
}

/// Evaluates the format of a definition for an object: `key` is the value key of the
/// property at `obj` (the one the format belongs to).
pub fn compute(prj: &Project, obj: &Object, d: &PropDef, key: &str) -> Computed {
    let expr = match parse(&d.format.text) {
        Ok(e) => e,
        Err(e) => return failed(describe(&d.format.text, &e)),
    };
    run(prj, obj, Some(key), &expr, Some(&d.format))
}

/// Evaluates a text as a format in the context of an object without a property of its own.
pub fn evaluate_text(prj: &Project, obj: &Object, text: &str) -> Result<Computed, FormatError> {
    let expr = parse(text)?;
    Ok(run(prj, obj, None, &expr, None))
}

fn run(prj: &Project, obj: &Object, key: Option<&str>, expr: &Expr, format: Option<&FormatDef>) -> Computed {
    let (_guard, budget) = match enter(key.map(|k| (obj, k))) {
        Ok(g) => g,
        Err(message) => return failed(message),
    };
    let mut reader = Reader { prj, obj, reads: Vec::new(), broken: format.map(|f| broken(prj, f)).unwrap_or_default() };
    let options = Options { budget, ..Options::default() };
    let outcome = format_lang::evaluate(expr, &mut reader, &options);
    spend(outcome.steps);
    let mut value = outcome.value;
    // A nested evaluation runs out of what is left of the whole budget: say so in its terms.
    if matches!(&value, Value::Error(m) if *m == tr_fmt!("The format needs more than {} steps", budget)) {
        value = Value::Error(tr_fmt!("The format needs more than {} steps", format_lang::DEFAULT_BUDGET));
    }
    Computed { value, steps: outcome.steps, reads: reader.reads }
}

/// The text form of a computed value as the property stores it: a quantity in SI, a
/// failure as [`ERROR_TEXT`].
pub fn stored_text(d: &PropDef, v: &Value) -> String {
    match v {
        Value::Error(_) => ERROR_TEXT.to_string(),
        Value::Empty => String::new(),
        v => {
            let text = v.text();
            d.check(&text).unwrap_or(text)
        }
    }
}

/// Why a block property of an object has no value, if its format fails there.
pub fn error(prj: &Project, obj: &Object, key: &str) -> Option<String> {
    let d = properties::def(prj, key).filter(|d| !d.format.is_empty())?;
    if properties::block_own(prj, obj, d, key).is_some() {
        return None;
    }
    match compute(prj, obj, d, key).value {
        Value::Error(m) => Some(m),
        _ => None,
    }
}

// -------------------------------------------------------------------------- reading

/// The places of a format whose binding no longer fits the text: the property was removed
/// (`None`) or has another key now (`Some(key)`).
fn broken(prj: &Project, f: &FormatDef) -> Vec<(String, Option<String>)> {
    let schema = Schema::of(prj);
    let mut out = Vec::new();
    for b in &f.bindings {
        let Some(text) = f.text.get(b.start..b.end) else { continue };
        match schema.by_id(b.id) {
            None => out.push((text.to_string(), None)),
            Some(def) if !names_key(text, &def.key) => out.push((text.to_string(), Some(def.key.clone()))),
            Some(_) => {}
        }
    }
    out
}

struct Reader<'a> {
    prj: &'a Project,
    obj: &'a Object,
    reads: Vec<Read>,
    broken: Vec<(String, Option<String>)>,
}

impl Reader<'_> {
    fn note(&mut self, read: Read) {
        if !self.reads.contains(&read) {
            self.reads.push(read);
        }
    }

    /// The value a located property has, computed when it is a block property.
    fn value_of(&mut self, at: &Located) -> Value {
        let prj = self.prj;
        let def = at.def;
        if !def.format.is_empty() && properties::block_own(prj, &at.object, def, &at.key).is_none() {
            let c = compute(prj, &at.object, def, &at.key);
            for r in c.reads {
                self.note(r);
            }
            return c.value;
        }
        to_value(properties::get_value(prj, &at.object, &at.key), at)
    }
}

impl Resolve for Reader<'_> {
    fn path(&mut self, steps: &[Step]) -> Result<Value, ResolveError> {
        let mut names: Vec<String> = steps.iter().map(|s| s.name.clone()).collect();
        let dotted = names.join(".");
        if let Some((text, now)) = self.broken.iter().find(|(t, _)| dotted == *t || dotted.ends_with(&format!(".{t}"))) {
            match now {
                None => return Err(ResolveError::Message(tr_fmt!("The property {} that the format reads was removed", text))),
                Some(key) => {
                    let skipped = names.len() - text.split('.').count();
                    names.truncate(skipped);
                    names.extend(key.split('.').map(str::to_string));
                }
            }
        }
        if steps[..steps.len() - 1].iter().any(|s| s.index.is_some()) {
            return Err(ResolveError::Message(tr_fmt!("Only the last name of {} may have an index", dotted)));
        }
        let index = match steps.last().and_then(|s| s.index.as_ref()) {
            None => None,
            Some(Value::Num(n)) if n.fract() == 0.0 && (0.0..=f64::from(u16::MAX)).contains(n) => Some(*n as u16),
            Some(other) => return Err(ResolveError::Message(tr_fmt!("{} is not an index of {}", other.text(), dotted))),
        };
        let path = Path::from_names(names, index).map_err(ResolveError::Message)?;
        let prj = self.prj;
        match path::locate(prj, self.obj, &path) {
            Err(m) => Err(ResolveError::Message(m)),
            Ok(None) => Err(ResolveError::Unknown),
            Ok(Some(at)) => {
                self.note(Read { object: path::reference(prj, &at.object), key: at.key.clone() });
                Ok(self.value_of(&at))
            }
        }
    }
}

/// A property value as a value of the language: a number with a unit is a quantity (in SI,
/// shown in the unit of the definition).
fn to_value(v: PropValue, at: &Located) -> Value {
    let with_unit = |x: f64| match at.unit {
        Some((_, unit)) => Value::quantity(x, unit),
        None => Value::Num(x),
    };
    match v {
        PropValue::None => Value::Empty,
        PropValue::Text(t) | PropValue::Date(t) | PropValue::DateTime(t) => Value::Text(t),
        PropValue::Int(n) => with_unit(n as f64),
        PropValue::Real(x) => with_unit(x),
        PropValue::Bool(b) => Value::Bool(b),
        PropValue::Quantity { si, group } => {
            let unit = at.def.view_unit("").filter(|u| u.group == group).unwrap_or(group.base());
            Value::Quantity { si, group, unit }
        }
    }
}

#[cfg(test)]
mod tests;
