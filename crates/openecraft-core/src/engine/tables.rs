//! Typed operations on the project tables that hold no page objects: the rows of the
//! device table (`Project::devices`, by tag) and the project's parts (`Project::parts`,
//! by index). A row carries what it replaces, so the inverse is the same op swapped.

use std::collections::BTreeMap;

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

/// Sets the id of the device `tag`; it must be `before` now (`None`: no entry).
pub(super) fn set_device_id(p: &mut Project, tag: &str, before: Option<u64>, after: Option<u64>) -> Result<(), EngineError> {
    if p.device_ids.get(tag).copied() != before || before == after {
        return Err(EngineError::Stale(format!("id of device {tag}")));
    }
    match after {
        Some(id) => p.device_ids.insert(tag.to_string(), id),
        None => p.device_ids.remove(tag),
    };
    Ok(())
}

/// Moves the id `id` and the row of the tag `before` to the tag `after` (see [`TypedOp::RenameDevice`]).
pub(super) fn rename_device(devices: &mut BTreeMap<String, DeviceData>, ids: &mut BTreeMap<String, u64>, id: u64, before: &str, after: &str) -> Result<(), EngineError> {
    if ids.get(before) != Some(&id) {
        return Err(if ids.values().any(|x| *x == id) { EngineError::Stale(format!("device {before}")) } else { EngineError::Missing(id) });
    }
    if before == after || ids.contains_key(after) || devices.contains_key(after) {
        return Err(EngineError::Invalid(format!("device {before} cannot be renamed to {after}: the tag is in use")));
    }
    ids.remove(before);
    ids.insert(after.to_string(), id);
    if let Some(row) = devices.remove(before) {
        devices.insert(after.to_string(), row);
    }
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

/// The ops that turn the device rows, device ids and parts of `before` into those of `after`. A
/// device whose id is at another tag in `after` is a [`TypedOp::RenameDevice`] (where the rows allow it),
/// not a delete and a create; the rest are row and id ops.
pub fn table_ops(before: &Project, after: &Project) -> Vec<TypedOp> {
    let mut ops = Vec::new();
    let mut work: Option<(BTreeMap<String, DeviceData>, BTreeMap<String, u64>)> = None;
    if before.device_ids != after.device_ids {
        let now: std::collections::HashMap<u64, &String> = after.device_ids.iter().map(|(t, id)| (*id, t)).collect();
        // A chain (K1 to K2 while K2 goes to K3) needs several passes; a cycle is left to the row and id ops.
        let mut pending: Vec<(&String, u64, &String)> = before.device_ids.iter().filter_map(|(tag, id)| now.get(id).filter(|t| **t != tag).map(|t| (tag, *id, *t))).collect();
        while !pending.is_empty() {
            let n = pending.len();
            pending.retain(|(tag, id, new)| {
                let (devices, ids) = work.get_or_insert_with(|| (before.devices.clone(), before.device_ids.clone()));
                let done = rename_device(devices, ids, *id, tag, new).is_ok();
                if done {
                    ops.push(TypedOp::RenameDevice { id: *id, before: (*tag).clone(), after: (*new).clone() });
                }
                !done
            });
            if pending.len() == n {
                break;
            }
        }
    }
    let (devices, ids) = work.as_ref().map_or((&before.devices, &before.device_ids), |(d, i)| (d, i));
    let tags: std::collections::BTreeSet<&String> = devices.keys().chain(after.devices.keys()).collect();
    for tag in tags {
        let (a, b) = (devices.get(tag), after.devices.get(tag));
        if a != b {
            ops.push(TypedOp::Device { tag: tag.clone(), before: a.cloned().map(Box::new), after: b.cloned().map(Box::new) });
        }
    }
    let tags: std::collections::BTreeSet<&String> = ids.keys().chain(after.device_ids.keys()).collect();
    for tag in tags {
        let (a, b) = (ids.get(tag).copied(), after.device_ids.get(tag).copied());
        if a != b {
            ops.push(TypedOp::DeviceId { tag: tag.clone(), before: a, after: b });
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
