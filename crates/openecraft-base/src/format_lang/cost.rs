//! The cost estimate of a compiled format: the steps of its longest way through the program
//! (a branch costs what its dearer side costs), with every path read weighted by how many
//! elements the sets it goes through may have. It is an estimate known without
//! evaluating: what a read of another block property spends is not in it, and a text or
//! list that is only known at run time adds to the steps when it is long.

use super::compile::{Op, Program};
use super::eval::{weight_of, WEIGHT_PER_STEP};
use super::functions::base_cost;

/// The estimated steps of a program. `set_size` gives, for the name of a step of a path,
/// the most elements the set of that name may have in the project (1 for what is no set):
/// reading `a.b.c` where `b` may have 40 elements costs 40 reads.
pub fn estimate(program: &Program, set_size: &dyn Fn(&str) -> u64) -> u64 {
    let ops = &program.ops;
    // The cost of the way from each instruction to the end; jumps only go forward.
    let mut from = vec![0u64; ops.len() + 1];
    for at in (0..ops.len()).rev() {
        let next = from[at + 1];
        let after = |skip: usize| from[(at + 1 + skip).min(ops.len())];
        let own = match &ops[at] {
            Op::Tick => 1,
            Op::Const(v) => 1 + (weight_of(v) / WEIGHT_PER_STEP) as u64,
            Op::Load(_) => 1,
            Op::Call(name, _) => base_cost(name),
            Op::Path(steps) => steps.iter().fold(1u64, |n, s| n.saturating_mul(set_size(&s.name).max(1))) - 1,
            _ => 0,
        };
        let rest = match &ops[at] {
            Op::Jump(n) => after(*n),
            Op::JumpIfNot(n) | Op::JumpIfYes(n) | Op::ShortCircuit(_, n) | Op::Keep(n) => next.max(after(*n)),
            _ => next,
        };
        from[at] = own.saturating_add(rest);
    }
    from[0]
}


#[cfg(test)]
mod tests;
