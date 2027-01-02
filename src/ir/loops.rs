//! Does work that is the same in every round of a loop only once, before the loop.
//!
//! In `s += a[i][k] * b[k][j]`, for example, the list `a[i]` and where its items are
//! stay the same while `k` changes. This only looks at loops in which nothing can
//! change the length of a list: no calls of compiled functions, and only such of the
//! runtime as are known to be harmless. Work that can fail stays behind everything that
//! the program could notice.
//!
//! The work goes to a block that runs when the loop is entered. For this, the test at
//! the start of the loop is copied, so that a loop without any rounds does none of it:
//!
//! ```text
//! before -> test -> body -> test        before -> test' -> moved -> body -> test -> body
//! ```

use super::inline::sort;
use super::suspend::live_locals;
use super::*;
use std::collections::HashSet;

/// Larger functions are not worth the time this takes.
const LARGEST: usize = 2000;

pub(super) fn improve(function: &mut Function, globals: &[Ty]) {
    if function.blocks.len() > LARGEST {
        return;
    }
    let mut done = HashSet::new();
    let mut changed = false;
    while let Some(found) = innermost(function, &done) {
        done.insert(found.header);
        changed |= move_out(function, &found, globals);
    }
    if changed {
        sort(function);
    }
    find_positive(function);
}

struct Found {
    header: usize,
    blocks: HashSet<usize>,
    /// How many places lead to each block.
    entries: Vec<usize>,
}

fn successors(function: &Function, at: usize) -> Vec<usize> {
    let block = &function.blocks[at];
    let mut next = block.terminator.successors();
    next.extend(block.instructions.iter().filter_map(Instruction::error_target));
    if at == 0 {
        next.extend(function.unwind);
    }
    next.into_iter().map(|block| block.0 as usize).collect()
}

/// The smallest loop that is not done yet.
fn innermost(function: &Function, done: &HashSet<usize>) -> Option<Found> {
    let count = function.blocks.len();
    let next: Vec<Vec<usize>> = (0..count).map(|at| successors(function, at)).collect();
    let mut order = Vec::new();
    let mut seen = vec![false; count];
    let mut open = vec![(0, 0)];
    seen[0] = true;
    while let Some((at, i)) = open.pop() {
        if let Some(to) = next[at].get(i) {
            open.push((at, i + 1));
            if !std::mem::replace(&mut seen[*to], true) {
                open.push((*to, 0));
            }
        } else {
            order.push(at);
        }
    }
    order.reverse();
    let mut place = vec![usize::MAX; count];
    order.iter().enumerate().for_each(|(i, at)| place[*at] = i);
    let mut from = vec![Vec::new(); count];
    for at in &order {
        next[*at].iter().for_each(|to| from[*to].push(*at));
    }
    // If no edge goes back, there is no loop.
    if !order.iter().any(|at| from[*at].iter().any(|from| place[*from] >= place[*at] && !done.contains(at))) {
        return None;
    }
    // The closest block that all ways to a block go through.
    let mut parent = vec![usize::MAX; count];
    parent[0] = 0;
    let mut changed = true;
    while changed {
        changed = false;
        for at in &order[1..] {
            let mut new = usize::MAX;
            for from in from[*at].iter().filter(|from| parent[**from] != usize::MAX) {
                let mut other = *from;
                if new == usize::MAX {
                    new = other;
                    continue;
                }
                while new != other {
                    while place[new] > place[other] {
                        new = parent[new];
                    }
                    while place[other] > place[new] {
                        other = parent[other];
                    }
                }
            }
            if parent[*at] != new {
                parent[*at] = new;
                changed = true;
            }
        }
    }
    let leads = |header: usize, mut at: usize| {
        while place[at] > place[header] {
            at = parent[at];
        }
        at == header
    };
    let mut best: Option<Found> = None;
    for header in order.iter().copied().filter(|at| !done.contains(at)) {
        let back: Vec<usize> = from[header].iter().copied().filter(|from| leads(header, *from)).collect();
        if back.is_empty() {
            continue;
        }
        let mut blocks = HashSet::from([header]);
        let mut open = back;
        while let Some(at) = open.pop() {
            if blocks.insert(at) {
                open.extend(&from[at]);
            }
        }
        if best.as_ref().is_none_or(|best| blocks.len() < best.blocks.len()) {
            best = Some(Found { header, blocks, entries: Vec::new() });
        }
    }
    let mut best = best?;
    best.entries = from.iter().map(Vec::len).collect();
    Some(best)
}

/// Whether a function of the runtime changes no list that the program still uses, and
/// does not lead to a call of a compiled function.
fn is_harmless(function: &RuntimeFn) -> bool {
    let name = function.name;
    name.starts_with("py_big_") || name.ends_with("_retain") || name.ends_with("_release") || ["py_retain_or_none", "py_range_len"].contains(&name)
}

fn move_out(function: &mut Function, found: &Found, globals: &[Ty]) -> bool {
    use Instruction::*;
    let header = found.header;
    let Terminator::Branch { then_block, else_block, .. } = function.blocks[header].terminator else { return false };
    let inside = |block: BlockId| found.blocks.contains(&(block.0 as usize));
    let body = match (inside(then_block), inside(else_block)) {
        (true, false) => then_block.0 as usize,
        (false, true) => else_block.0 as usize,
        _ => return false,
    };
    if body == header || header == 0 || found.entries[body] != 1 {
        return false;
    }

    let mut stored = HashSet::new();
    let mut stored_globals = Vec::new();
    let mut writes_items = false;
    let mut defined = HashSet::new();
    for at in &found.blocks {
        for instruction in &mut function.blocks[*at].instructions {
            match instruction {
                Call { .. } => return false,
                CallRuntime { function, .. } if !is_harmless(function) => return false,
                StoreLocal { local, .. } => _ = stored.insert(*local),
                StoreGlobal { global, .. } => stored_globals.push(*global),
                StoreItem { .. } => writes_items = true,
                _ => {}
            }
            defined.extend(instruction.defined().map(|dst| *dst));
        }
    }

    // What runs in every round, in this order.
    let mut chain = vec![body];
    while let Terminator::Jump(to) = function.blocks[chain[chain.len() - 1]].terminator {
        let to = to.0 as usize;
        if !found.blocks.contains(&to) || found.entries[to] != 1 || chain.contains(&to) {
            break;
        }
        chain.push(to);
    }

    let shared = shared_registers(function);
    let live = live_locals(function);
    let mut moved: Vec<Instruction> = Vec::new();
    let mut outside: HashSet<Reg> = HashSet::new();
    // Where the lists are whose length and items are known, by variable if there is one.
    let mut variables: HashMap<Reg, LocalId> = HashMap::new();
    let mut known: HashMap<Reg, (Reg, Reg)> = HashMap::new();
    let mut known_variables: HashMap<LocalId, (Reg, Reg)> = HashMap::new();
    let mut stored_before: Vec<LocalId> = function.blocks[header].instructions.iter().filter_map(stored_local).collect();
    let mut quiet = function.blocks[header].instructions.iter().all(is_quiet);
    let mut is_worth_it = false;
    'chain: for at in chain {
        let instructions = std::mem::take(&mut function.blocks[at].instructions);
        let mut left = Vec::with_capacity(instructions.len());
        let mut instructions = instructions.into_iter();
        while let Some(mut instruction) = instructions.next() {
            let is_fixed = |reg: &Reg| !defined.contains(reg) || outside.contains(reg);
            if matches!(instruction, CheckRaised { .. }) {
                // What follows may not run.
                left.push(instruction);
                left.extend(instructions);
                function.blocks[at].instructions = left;
                break 'chain;
            }
            let fits = instruction.registers().1.iter().all(|reg| is_fixed(reg));
            let moves = fits && match &instruction {
                ConstInt { .. } | ConstFloat { .. } | ConstBool { .. } | ConstNull { .. } | IntToFloat { .. } | BoolToInt { .. } | TupleItem { .. } => true,
                LoadLocal { local, .. } => !stored.contains(local),
                LoadGlobal { global, .. } => !stored_globals.contains(global),
                LoadItem { .. } => !writes_items,
                ListLen { .. } => true,
                // An error must not come before anything else that the program does,
                // and must find the same variables. If it does not end the loop, it
                // comes again in each round.
                ListItem { target, .. } => {
                    quiet && target.is_none_or(|target| {
                        !inside(target) && !stored_before.iter().any(|local| live[target.0 as usize][local.0 as usize])
                    })
                }
                _ => false,
            };
            if let (LoadLocal { dst, local }, true) = (&instruction, moves) {
                variables.insert(*dst, *local);
            }
            if moves {
                is_worth_it |= matches!(instruction, LoadItem { .. } | ListItem { .. });
                outside.insert(*instruction.defined().expect("it defines a register"));
                moved.push(instruction);
                continue;
            }
            if let ListItem { list, parts, .. } = &mut instruction {
                if parts.is_none() && is_fixed(list) {
                    let variable = variables.get(list).copied();
                    let same = known.get(list).or_else(|| known_variables.get(&variable?)).copied();
                    let place = same.unwrap_or_else(|| {
                        let (len, items) = (Reg(function.registers), Reg(function.registers + 1));
                        function.registers += 2;
                        moved.push(ListLen { dst: len, list: *list });
                        moved.push(ListItems { dst: items, list: *list });
                        outside.extend([len, items]);
                        (len, items)
                    });
                    known.insert(*list, place);
                    variable.into_iter().for_each(|variable| _ = known_variables.insert(variable, place));
                    *parts = Some(place);
                    is_worth_it = true;
                }
            }
            // A handler may want to release what this defines.
            quiet &= is_quiet(&instruction) && instruction.defined().is_none_or(|dst| !shared.contains(dst));
            stored_before.extend(stored_local(&instruction));
            left.push(instruction);
        }
        function.blocks[at].instructions = left;
    }
    // The same lists in parts of the loop that do not run in every round.
    for at in found.blocks.iter().filter(|at| **at != header) {
        let mut loaded: HashMap<Reg, LocalId> = HashMap::new();
        for instruction in &mut function.blocks[*at].instructions {
            match instruction {
                LoadLocal { dst, local } => _ = loaded.insert(*dst, *local),
                ListItem { list, parts: parts @ None, .. } => {
                    *parts = known.get(list).or_else(|| known_variables.get(loaded.get(list)?)).copied();
                }
                _ => {}
            }
        }
    }
    if moved.is_empty() {
        return false;
    }
    if !is_worth_it {
        // Constants and variables alone need no block of their own.
        function.blocks[body].instructions.splice(0..0, moved);
        return false;
    }
    enter(function, found, body, moved, globals);
    true
}

/// The registers that other blocks use than the one that defines them.
fn shared_registers(function: &mut Function) -> HashSet<Reg> {
    let mut home = vec![usize::MAX; function.registers as usize];
    for (at, block) in function.blocks.iter_mut().enumerate() {
        block.instructions.iter_mut().filter_map(Instruction::defined).for_each(|dst| home[dst.0 as usize] = at);
    }
    let mut shared = HashSet::new();
    for (at, block) in function.blocks.iter_mut().enumerate() {
        let used = block.instructions.iter_mut().flat_map(|instruction| instruction.registers().1).chain(block.terminator.register());
        shared.extend(used.filter(|reg| home[reg.0 as usize] != at).map(|reg| *reg));
    }
    shared
}

fn stored_local(instruction: &Instruction) -> Option<LocalId> {
    if let Instruction::StoreLocal { local, .. } = instruction { Some(*local) } else { None }
}

/// Whether an error after this instruction can also come before it. Variables are
/// looked at separately.
fn is_quiet(instruction: &Instruction) -> bool {
    use Instruction::*;
    match instruction {
        CallRuntime { function, .. } => function.name == "py_big_from_int" || function.name == "py_big_to_float",
        Call { .. } | StoreGlobal { .. } | StoreItem { .. } | IntChecked { .. } | ListItem { .. } | CheckRaised { .. } => false,
        _ => true,
    }
}

/// Copies the test of a loop for the way into it, and puts `moved` between it and the
/// body.
fn enter(function: &mut Function, found: &Found, body: usize, moved: Vec<Instruction>, globals: &[Ty]) {
    let header = found.header;
    // Registers of the test that other blocks use have two origins now, so they become
    // variables.
    let mut own: HashMap<Reg, Ty> = HashMap::new();
    for instruction in &mut function.blocks[header].instructions {
        if let Some(dst) = instruction.defined().map(|dst| *dst) {
            let ty = match instruction {
                Instruction::IntBits { lhs, .. } => own.get(lhs).copied().unwrap_or(Ty::I64),
                _ => suspend::register_type(instruction, &function.locals, globals, &|_| unreachable!("there are no calls")),
            };
            own.insert(dst, ty);
        }
    }
    let mut variables: HashMap<Reg, LocalId> = HashMap::new();
    for at in (0..function.blocks.len()).filter(|at| *at != header) {
        let (locals, registers) = (&mut function.locals, &mut function.registers);
        let block = &mut function.blocks[at];
        let mut loaded: HashMap<Reg, Reg> = HashMap::new();
        let mut loads = Vec::new();
        let mut replace = |reg: &mut Reg| {
            let Some(ty) = own.get(reg) else { return };
            let local = *variables.entry(*reg).or_insert_with(|| {
                locals.push(*ty);
                LocalId(locals.len() as u32 - 1)
            });
            *reg = *loaded.entry(*reg).or_insert_with(|| {
                let dst = Reg(*registers);
                *registers += 1;
                loads.push(Instruction::LoadLocal { dst, local });
                dst
            });
        };
        block.instructions.iter_mut().for_each(|instruction| instruction.registers().1.into_iter().for_each(&mut replace));
        block.terminator.register().into_iter().for_each(&mut replace);
        block.instructions.splice(0..0, loads);
    }
    let mut test = Vec::new();
    for mut instruction in std::mem::take(&mut function.blocks[header].instructions) {
        let dst = instruction.defined().map(|dst| *dst);
        test.push(instruction);
        if let Some((src, local)) = dst.and_then(|dst| Some((dst, *variables.get(&dst)?))) {
            test.push(Instruction::StoreLocal { local, src });
        }
    }

    let first = BlockId(function.blocks.len() as u32);
    let before = BlockId(first.0 + 1);
    let mut names: HashMap<Reg, Reg> = HashMap::new();
    let mut copy = test.clone();
    for instruction in &mut copy {
        instruction.registers().1.into_iter().for_each(|reg| *reg = *names.get(reg).unwrap_or(reg));
        if let Some(dst) = instruction.defined() {
            let new = Reg(function.registers);
            function.registers += 1;
            names.insert(*dst, new);
            *dst = new;
        }
    }
    function.blocks[header].instructions = test;
    let mut terminator = function.blocks[header].terminator;
    if let Terminator::Branch { condition, then_block, else_block } = &mut terminator {
        *condition = *names.get(condition).unwrap_or(condition);
        let place = if then_block.0 as usize == body { then_block } else { else_block };
        *place = before;
    }
    let header = BlockId(header as u32);
    for (at, block) in function.blocks.iter_mut().enumerate() {
        if found.blocks.contains(&at) {
            continue;
        }
        let redirect = |to: &mut BlockId| {
            if *to == header {
                *to = first;
            }
        };
        block.instructions.iter_mut().filter_map(Instruction::error_target_mut).for_each(redirect);
        match &mut block.terminator {
            Terminator::Jump(to) => redirect(to),
            Terminator::Branch { then_block, else_block, .. } => {
                redirect(then_block);
                redirect(else_block);
            }
            _ => {}
        }
    }
    function.blocks.push(Block { instructions: copy, terminator });
    // Moved work that uses a register of the test cannot exist, as the test is in the loop.
    function.blocks.push(Block { instructions: moved, terminator: Terminator::Jump(BlockId(body as u32)) });
}

/// Marks where the index of a list is never negative, as it usually is in loops.
fn find_positive(function: &mut Function) {
    use Instruction::*;
    if !function.blocks.iter().flat_map(|block| &block.instructions).any(|instruction| matches!(instruction, ListItem { .. })) {
        return;
    }
    // Starts with the assumption that all variables are, and drops those that are
    // assigned something else until nothing changes. Variables start with zero.
    let mut variables: Vec<bool> = (0..function.locals.len()).map(|i| i >= function.params && function.locals[i] == Ty::I64).collect();
    let mut registers = vec![false; function.registers as usize];
    let mut changed = true;
    while changed {
        changed = false;
        // Twice, because a register can be defined in a later block of the list.
        registers.fill(false);
        for _ in 0..2 {
            for instruction in function.blocks.iter().flat_map(|block| &block.instructions) {
                let is = |reg: &Reg| registers[reg.0 as usize];
                let (dst, positive) = match instruction {
                    ConstInt { dst, value } => (dst, *value >= 0),
                    LoadLocal { dst, local } => (dst, variables[local.0 as usize]),
                    // These wrap around only in the last step of a range, whose result
                    // is not used.
                    IntAddWrap { dst, lhs, rhs } => (dst, is(lhs) && is(rhs)),
                    IntChecked { dst, op: Arith::Add | Arith::Mul, lhs, rhs, .. } => (dst, is(lhs) && is(rhs)),
                    IntFloorDivConst { dst, lhs, .. } => (dst, is(lhs)),
                    IntModConst { dst, .. } | ListLen { dst, .. } | BoolToInt { dst, .. } => (dst, true),
                    _ => continue,
                };
                registers[dst.0 as usize] = positive;
            }
        }
        for instruction in function.blocks.iter().flat_map(|block| &block.instructions) {
            if let StoreLocal { local, src } = instruction {
                let variable = &mut variables[local.0 as usize];
                if *variable && !registers[src.0 as usize] {
                    *variable = false;
                    changed = true;
                }
            }
        }
    }
    for instruction in function.blocks.iter_mut().flat_map(|block| &mut block.instructions) {
        if let ListItem { index, positive, .. } = instruction {
            *positive = registers[index.0 as usize];
        }
    }
}
