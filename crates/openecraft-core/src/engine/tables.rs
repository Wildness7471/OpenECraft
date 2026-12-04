//! Typed operations on the project tables that hold no page objects: the rows of the
//! device table (`Project::devices`, by tag) and the project's parts (`Project::parts`,
//! by index). A row carries what it replaces, so the inverse is the same op swapped.

use crate::model::{DeviceData, Project};
use openecraft_parts::Part;

use super::object::TypedOp;
use super::op::EngineError;

/// Puts `after` in the device row `tag`; the row must hold `before` now (`None`: no row).
pub(super) fn set_device(p: &mut Project, tag: &str, before: &Option<Box<DeviceData>>, after: &Option<Box<DeviceData>>) -> Result<(), EngineError> {
    if p.devices.get(tag) != before.as_deref() {
        return Err(EngineError::Stale(format!("device {tag}")));
    }
    match after {
        Some(d) => p.devices.insert(tag.to_string(), (**d).clone()),
        None => p.devices.remove(tag),
    };
    Ok(())
}

/// Inserts (`before` is `None`), removes (`after` is `None`) or replaces the part at `at`.
pub(super) fn set_part(p: &mut Project, at: usize, before: &Option<Box<Part>>, after: &Option<Box<Part>>) -> Result<(), EngineError> {
    let stale = || EngineError::Stale(format!("part {at}"));
    match (before, after) {
        (None, Some(x)) if at <= p.parts.len() => p.parts.insert(at, (**x).clone()),
        (Some(b), None) if p.parts.get(at) == Some(&**b) => {
            p.parts.remove(at);
        }
        (Some(b), Some(x)) if p.parts.get(at) == Some(&**b) => p.parts[at] = (**x).clone(),
        (None, None) => return Err(EngineError::Invalid("part op without a part".into())),
        _ => return Err(stale()),
    }
    Ok(())
}

/// The ops that turn the device rows and parts of `before` into those of `after`.
pub fn table_ops(before: &Project, after: &Project) -> Vec<TypedOp> {
    let mut ops = Vec::new();
    let tags: std::collections::BTreeSet<&String> = if before.devices == after.devices { Default::default() } else { before.devices.keys().chain(after.devices.keys()).collect() };
    for tag in tags {
        let (a, b) = (before.devices.get(tag), after.devices.get(tag));
        if a != b {
            ops.push(TypedOp::Device { tag: tag.clone(), before: a.cloned().map(Box::new), after: b.cloned().map(Box::new) });
        }
    }
    let (a, b) = (&before.parts, &after.parts);
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (old, new) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    let part = |x: Option<&Part>| x.cloned().map(Box::new);
    let both = old.len().min(new.len());
    for i in 0..both {
        ops.push(TypedOp::PartRow { at: head + i, before: part(old.get(i)), after: part(new.get(i)) });
    }
    // The rows beyond the common length: removed last first, inserted first first.
    for i in (both..old.len()).rev() {
        ops.push(TypedOp::PartRow { at: head + i, before: part(old.get(i)), after: None });
    }
    for i in both..new.len() {
        ops.push(TypedOp::PartRow { at: head + i, before: None, after: part(new.get(i)) });
    }
    ops
}

#[cfg(test)]
mod tests;
