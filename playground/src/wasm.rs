//! Translates the IR to WebAssembly, so that the demo page can run programs.
//!
//! This replaces `src/codegen` in a browser. The runtime is the same, compiled to
//! WebAssembly too, and both share one memory. Pointers have 32 bits there, but
//! compiled code keeps them in 64, like everything that can be an item of a list.

use natrix_lang::ir::instruction::*;
use natrix_lang::parser::ast::CompareOp;
use natrix_lang::runtime::{self as rt, RuntimeFn};
use std::collections::{HashMap, HashSet};

// Offsets in the objects of the runtime, where pointers have 32 bits.
const LEN: u32 = 8;
const LIST_ITEMS: u32 = 16;
const TUPLE_ITEMS: u32 = 24;

/// How much stack compiled functions can use, as estimated by `frame_size`. The
/// stack of a browser's worker has about a megabyte.
const STACK: i32 = 600_000;
/// What the runtime uses between two compiled functions, about.
const RUNTIME_FRAMES: i32 = 700;

const I32: u8 = 0x7F;
const I64: u8 = 0x7E;
const F64: u8 = 0x7C;

type Signature = (Vec<u8>, Vec<u8>);

/// What the page needs to run a program.
pub struct Program {
    pub module: Vec<u8>,
    /// The size of the program's constants.
    pub data: usize,
    /// The number of functions whose address is taken.
    pub table: usize,
}

fn value_type(ty: Ty) -> u8 {
    match ty {
        Ty::I64 | Ty::Ptr => I64,
        Ty::F64 => F64,
        Ty::Bool => I32,
    }
}

/// The type that the runtime has for it when it calls a compiled function.
fn runtime_type(ty: Ty) -> u8 {
    if ty == Ty::Ptr { I32 } else { value_type(ty) }
}

// ---- Encoding ----

fn unsigned(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

fn signed(out: &mut Vec<u8>, mut n: i64) {
    loop {
        let byte = n as u8 & 0x7F;
        n >>= 7;
        if n == 0 && byte & 0x40 == 0 || n == -1 && byte & 0x40 != 0 {
            return out.push(byte);
        }
        out.push(byte | 0x80);
    }
}

fn name(out: &mut Vec<u8>, text: &str) {
    unsigned(out, text.len() as u64);
    out.extend_from_slice(text.as_bytes());
}

fn section(out: &mut Vec<u8>, id: u8, count: usize, contents: &[u8]) {
    let mut whole = Vec::new();
    unsigned(&mut whole, count as u64);
    whole.extend_from_slice(contents);
    out.push(id);
    unsigned(out, whole.len() as u64);
    out.extend(whole);
}

/// Reads the signatures of all exported functions of a WebAssembly module.
pub fn exports(module: &[u8]) -> Option<HashMap<String, Signature>> {
    struct Reader<'a>(&'a [u8]);
    impl<'a> Reader<'a> {
        fn byte(&mut self) -> Option<u8> {
            let (first, rest) = self.0.split_first()?;
            self.0 = rest;
            Some(*first)
        }
        fn number(&mut self) -> Option<usize> {
            let (mut n, mut shift) = (0, 0);
            loop {
                let byte = self.byte()?;
                n |= (byte as u64 & 0x7F) << shift;
                shift += 7;
                if byte & 0x80 == 0 {
                    return Some(n as usize);
                }
            }
        }
        fn bytes(&mut self) -> Option<&'a [u8]> {
            let len = self.number()?;
            let (bytes, rest) = self.0.split_at_checked(len)?;
            self.0 = rest;
            Some(bytes)
        }
        fn limits(&mut self) -> Option<()> {
            let flags = self.byte()?;
            self.number()?;
            if flags & 1 != 0 {
                self.number()?;
            }
            Some(())
        }
    }
    let mut reader = Reader(module.get(8..)?);
    let (mut types, mut functions, mut found) = (Vec::new(), Vec::new(), HashMap::new());
    while !reader.0.is_empty() {
        let id = reader.byte()?;
        let mut part = Reader(reader.bytes()?);
        if !matches!(id, 1 | 2 | 3 | 7) {
            continue;
        }
        for _ in 0..part.number()? {
            match id {
                1 => {
                    part.byte()?;
                    types.push((part.bytes()?.to_vec(), part.bytes()?.to_vec()));
                }
                2 => {
                    (part.bytes()?, part.bytes()?);
                    match part.byte()? {
                        0 => functions.push(part.number()?),
                        1 => {
                            part.byte()?;
                            part.limits()?;
                        }
                        2 => part.limits()?,
                        3 => {
                            (part.byte()?, part.byte()?);
                        }
                        _ => {
                            part.byte()?;
                            part.number()?;
                        }
                    }
                }
                3 => functions.push(part.number()?),
                _ => {
                    let name = String::from_utf8_lossy(part.bytes()?).into_owned();
                    let (kind, index) = (part.byte()?, part.number()?);
                    if kind == 0 {
                        found.insert(name, types.get(*functions.get(index)?)?.clone());
                    }
                }
            }
        }
    }
    Some(found)
}

// ---- Modules ----

// Globals of a program. The first ones are imported.
/// Where its constants are.
const BASE: u32 = 0;
/// Its first place in the table of functions.
const TABLE: u32 = 1;
/// Where the runtime keeps the pending exception.
const RAISED: u32 = 2;
/// How much stack is left.
const LEFT: u32 = 3;
const FIRST_GLOBAL: u32 = 4;

struct Shared<'a> {
    module: &'a Module,
    exports: &'a HashMap<String, Signature>,
    types: Vec<Signature>,
    /// Functions of the runtime, in the order of their import.
    imports: Vec<&'static RuntimeFn>,
    strings: Vec<u32>,
    /// The functions in the table.
    table: Vec<FuncId>,
}

impl Shared<'_> {
    fn type_index(&mut self, signature: Signature) -> u32 {
        let at = self.types.iter().position(|known| *known == signature).unwrap_or_else(|| {
            self.types.push(signature);
            self.types.len() - 1
        });
        at as u32
    }
}

/// `exports` are those of the runtime.
pub fn compile(module: &Module, exports: &HashMap<String, Signature>) -> Result<Program, String> {
    let mut data = Vec::new();
    let mut strings = Vec::new();
    for constant in &module.strings {
        // The layout of `PyStr` in the runtime.
        let (contents, chars) = match constant {
            Constant::Text(text) => (text.as_bytes().to_vec(), text.chars().count()),
            Constant::Number(digits) => (digits.iter().flat_map(|digit| digit.to_le_bytes()).collect(), 0),
        };
        strings.push(data.len() as u32);
        data.extend((-1i64).to_le_bytes());
        for n in [contents.len(), contents.len(), chars, 0] {
            data.extend((n as u32).to_le_bytes());
        }
        data.extend(contents);
        data.resize(data.len().next_multiple_of(8), 0);
    }

    // All functions of the runtime that are used come first.
    let mut imports: Vec<&'static RuntimeFn> = vec![&rt::RECURSION, &rt::OVERFLOW, &rt::INDEX_ERROR];
    let mut known: HashSet<&str> = imports.iter().map(|function| function.name).collect();
    let mut table = Vec::new();
    for instruction in module.functions.iter().flat_map(|f| &f.blocks).flat_map(|b| &b.instructions) {
        match instruction {
            Instruction::CallRuntime { function, .. } if known.insert(function.name) => imports.push(function),
            Instruction::FunctionAddress { function, .. } if !table.contains(function) => table.push(*function),
            _ => {}
        }
    }
    let mut shared = Shared { module, exports, types: Vec::new(), imports, strings, table };

    let mut import_section = Vec::new();
    for function in shared.imports.clone() {
        let signature = exports.get(function.name).ok_or_else(|| format!("the runtime has no {}", function.name))?;
        name(&mut import_section, "runtime");
        name(&mut import_section, function.name);
        import_section.push(0);
        let index = shared.type_index(signature.clone());
        unsigned(&mut import_section, index as u64);
    }
    for (label, kind) in [("memory", 2), ("table", 1), ("base", 3), ("table_base", 3), ("raised", 3)] {
        name(&mut import_section, "page");
        name(&mut import_section, label);
        import_section.push(kind);
        import_section.extend_from_slice(match kind {
            2 => &[0, 1],
            1 => &[0x70, 0, 0],
            _ => &[I32, 0],
        });
    }

    let mut functions = Vec::new();
    let mut code = Vec::new();
    let mut add = |shared: &mut Shared, signature: Signature, body: Vec<u8>| {
        let index = shared.type_index(signature);
        unsigned(&mut functions, index as u64);
        unsigned(&mut code, body.len() as u64);
        code.extend(body);
    };
    for (i, function) in module.functions.iter().enumerate() {
        let signature = match i {
            0 => (vec![], vec![]),
            _ => {
                let params = function.locals[..function.params].iter().map(|ty| value_type(*ty)).collect();
                (params, vec![value_type(function.ret)])
            }
        };
        let body = Translator::translate(&shared, function, i == 0)?;
        add(&mut shared, signature, body);
    }
    add(&mut shared, (vec![I64, I64], vec![I32]), product_overflows());
    // The runtime calls functions with pointers of 32 bits.
    for target in shared.table.clone() {
        let function = &module.functions[target.0 as usize];
        let params = &function.locals[..function.params];
        let mut body = vec![0];
        let take_stack = |body: &mut Vec<u8>, op: u8| {
            body.extend_from_slice(&[0x23, LEFT as u8, 0x41]);
            signed(body, RUNTIME_FRAMES as i64);
            body.extend_from_slice(&[op, 0x24, LEFT as u8]);
        };
        take_stack(&mut body, 0x6B);
        for (i, ty) in params.iter().enumerate() {
            body.push(0x20);
            unsigned(&mut body, i as u64);
            convert(&mut body, runtime_type(*ty), value_type(*ty));
        }
        body.push(0x10);
        unsigned(&mut body, shared.imports.len() as u64 + target.0 as u64);
        convert(&mut body, value_type(function.ret), runtime_type(function.ret));
        take_stack(&mut body, 0x6A);
        body.push(0x0B);
        let signature = (params.iter().map(|ty| runtime_type(*ty)).collect(), vec![runtime_type(function.ret)]);
        add(&mut shared, signature, body);
    }

    let compiled = module.functions.len() + 1 + shared.table.len();
    let mut out = b"\0asm\x01\0\0\0".to_vec();
    let mut types = Vec::new();
    for (params, results) in &shared.types {
        types.push(0x60);
        for list in [params, results] {
            unsigned(&mut types, list.len() as u64);
            types.extend_from_slice(list);
        }
    }
    section(&mut out, 1, shared.types.len(), &types);
    section(&mut out, 2, shared.imports.len() + 5, &import_section);
    section(&mut out, 3, compiled, &functions);
    let mut globals = vec![I32, 1, 0x41];
    signed(&mut globals, STACK as i64);
    globals.push(0x0B);
    for ty in &module.globals {
        globals.extend_from_slice(&[value_type(*ty), 1]);
        match value_type(*ty) {
            I32 => globals.extend_from_slice(&[0x41, 0]),
            I64 => globals.extend_from_slice(&[0x42, 0]),
            _ => globals.extend_from_slice(&[0x44, 0, 0, 0, 0, 0, 0, 0, 0]),
        }
        globals.push(0x0B);
    }
    section(&mut out, 6, module.globals.len() + 1, &globals);
    let mut export = Vec::new();
    name(&mut export, "main");
    export.push(0);
    unsigned(&mut export, shared.imports.len() as u64);
    section(&mut out, 7, 1, &export);
    if !shared.table.is_empty() {
        let mut elements = vec![0, 0x23, TABLE as u8, 0x0B];
        unsigned(&mut elements, shared.table.len() as u64);
        for i in 0..shared.table.len() {
            unsigned(&mut elements, (shared.imports.len() + module.functions.len() + 1 + i) as u64);
        }
        section(&mut out, 9, 1, &elements);
    }
    section(&mut out, 10, compiled, &code);
    if !data.is_empty() {
        let mut segment = vec![0, 0x23, BASE as u8, 0x0B];
        unsigned(&mut segment, data.len() as u64);
        segment.extend_from_slice(&data);
        section(&mut out, 11, 1, &segment);
    }
    Ok(Program { module: out, data: data.len(), table: shared.table.len() })
}

/// Whether `a * b` does not fit. The caller has tried the simple cases.
fn product_overflows() -> Vec<u8> {
    let mut b = vec![0];
    // if a == 0 { return 0 }
    b.extend_from_slice(&[0x20, 0, 0x50, 0x04, 0x40, 0x41, 0, 0x0F, 0x0B]);
    // if a == -1 { return b == MIN }
    b.extend_from_slice(&[0x20, 0, 0x42, 0x7F, 0x51, 0x04, 0x40, 0x20, 1, 0x42]);
    signed(&mut b, i64::MIN);
    b.extend_from_slice(&[0x51, 0x0F, 0x0B]);
    // a * b / a != b
    b.extend_from_slice(&[0x20, 0, 0x20, 1, 0x7E, 0x20, 0, 0x7F, 0x20, 1, 0x52, 0x0B]);
    b
}

fn convert(code: &mut Vec<u8>, from: u8, to: u8) {
    match (from, to) {
        (I32, I64) => code.push(0xAD),
        (I64, I32) => code.push(0xA7),
        (F64, I64) => code.push(0xBD),
        (I64, F64) => code.push(0xBF),
        _ => {}
    }
}

// ---- Functions ----

/// Something that encloses code. Jumps count these from the inside.
#[derive(PartialEq)]
enum Frame {
    /// Its end is the start of a block.
    Before(usize),
    /// Its start is the start of a block.
    Loop(usize),
    /// Jumps cannot go here.
    If,
    /// Contains all blocks, and starts the one that `next` names.
    Dispatch,
}

struct Translator<'a> {
    shared: &'a Shared<'a>,
    function: &'a Function,
    is_entry: bool,
    code: Vec<u8>,
    /// The type of each register, and the variable that holds it.
    registers: Vec<(u8, u32)>,
    /// The types of the variables after the parameters.
    variables: Vec<u8>,
    frames: Vec<Frame>,
    /// The places of the blocks in an order where most jumps go forward.
    order: Vec<usize>,
    /// Blocks that several places jump to.
    merges: HashSet<usize>,
    loops: HashSet<usize>,
    /// The blocks that can only be reached through each block.
    dominated: Vec<Vec<usize>>,
    /// Variables for a list index, the number of the next block, and whether
    /// there was not enough stack to begin.
    index: u32,
    next: u32,
    failed: u32,
}

const UNREACHED: usize = usize::MAX;

impl<'a> Translator<'a> {
    fn translate(shared: &'a Shared<'a>, function: &'a Function, is_entry: bool) -> Result<Vec<u8>, String> {
        let mut t = Translator {
            shared,
            function,
            is_entry,
            code: Vec::new(),
            registers: Vec::new(),
            variables: function.locals[function.params..].iter().map(|ty| value_type(*ty)).collect(),
            frames: Vec::new(),
            order: Vec::new(),
            merges: HashSet::new(),
            loops: HashSet::new(),
            dominated: Vec::new(),
            index: 0,
            next: 0,
            failed: 0,
        };
        t.index = t.new_variable(I64);
        t.next = t.new_variable(I32);
        t.failed = t.new_variable(I32);
        t.place_registers();
        let simple = t.find_structure();

        let counts_stack = !is_entry && !function.is_leaf;
        if counts_stack {
            t.stack(0x6B);
            t.global(0x23, LEFT);
            t.code.extend_from_slice(&[0x41, 0, 0x48]);
            t.open_if();
            t.runtime(&rt::RECURSION);
            if function.unwind.is_some() {
                t.i32(1);
                t.set(t.failed);
            } else {
                t.code.push(0x00);
            }
            t.close_if();
        }
        let start = match (counts_stack, function.unwind) {
            (true, Some(target)) => Some(target.0 as usize),
            _ => None,
        };
        if simple {
            // `successors` has the jump to `start`, so there is a frame for it.
            t.tree(0, start);
        } else {
            t.dispatch(start);
        }
        t.code.push(0x00);
        t.code.push(0x0B);

        let mut body = Vec::new();
        unsigned(&mut body, t.variables.len() as u64);
        for ty in &t.variables {
            body.extend_from_slice(&[1, *ty]);
        }
        body.extend(t.code);
        Ok(body)
    }

    fn new_variable(&mut self, ty: u8) -> u32 {
        self.variables.push(ty);
        (self.function.params + self.variables.len() - 1) as u32
    }

    fn frame_size(&self) -> i32 {
        96 + 8 * (self.variables.len() + self.function.params) as i32
    }

    /// Takes stack (0x6B) or gives it back (0x6A).
    fn stack(&mut self, op: u8) {
        self.global(0x23, LEFT);
        self.i32(self.frame_size());
        self.code.push(op);
        self.global(0x24, LEFT);
    }

    /// Registers that only one block uses can share variables, which keeps the
    /// stack small.
    fn place_registers(&mut self) {
        let function = self.function;
        let blocks = &function.blocks;
        let mut homes: Vec<Option<usize>> = vec![None; self.function.registers as usize];
        let mut shared = vec![false; homes.len()];
        let mut last = vec![0; homes.len()];
        for (b, block) in blocks.iter().enumerate() {
            let mut see = |reg: Reg, at: usize| {
                let home = homes[reg.0 as usize].get_or_insert(b);
                shared[reg.0 as usize] |= *home != b;
                last[reg.0 as usize] = at;
            };
            for (at, instruction) in block.instructions.iter().enumerate() {
                let mut instruction = instruction.clone();
                let (dst, sources) = instruction.registers();
                sources.into_iter().for_each(|reg| see(*reg, at));
                if let Some(dst) = dst {
                    see(dst, at);
                }
            }
            if let Some(reg) = block.terminator.clone().register() {
                see(*reg, block.instructions.len());
            }
        }
        self.registers = vec![(I64, 0); homes.len()];
        // Types can depend on earlier registers, which can be in a later block.
        for _ in 0..3 {
            for instruction in blocks.iter().flat_map(|block| &block.instructions) {
                if let (Some(dst), _) = instruction.clone().registers() {
                    self.registers[dst.0 as usize].0 = self.result_type(instruction);
                }
            }
        }
        let mut free: HashMap<u8, Vec<u32>> = HashMap::new();
        for block in blocks {
            let mut ends: HashMap<usize, Vec<Reg>> = HashMap::new();
            for (at, instruction) in block.instructions.iter().enumerate() {
                if let (Some(dst), _) = instruction.clone().registers() {
                    let i = dst.0 as usize;
                    let ty = self.registers[i].0;
                    let reused = if shared[i] { None } else { free.entry(ty).or_default().pop() };
                    let variable = reused.unwrap_or_else(|| self.new_variable(ty));
                    self.registers[i].1 = variable;
                    if !shared[i] {
                        ends.entry(last[i]).or_default().push(dst);
                    }
                }
                // Only now, so that a result never replaces an operand.
                for reg in ends.remove(&at).unwrap_or_default() {
                    let (ty, variable) = self.registers[reg.0 as usize];
                    free.entry(ty).or_default().push(variable);
                }
            }
            for reg in ends.into_values().flatten() {
                let (ty, variable) = self.registers[reg.0 as usize];
                free.entry(ty).or_default().push(variable);
            }
        }
    }

    fn result_type(&self, instruction: &Instruction) -> u8 {
        use Instruction::*;
        match instruction {
            ConstFloat { .. } | FloatArith { .. } | FloatNeg { .. } | FloatAbs { .. } | IntToFloat { .. } => F64,
            ConstBool { .. } | IntCompare { .. } | FloatCompare { .. } | BoolNot { .. } => I32,
            ListItem { .. } | ListItems { .. } | TupleItem { .. } => I32,
            LoadLocal { local, .. } => value_type(self.function.locals[local.0 as usize]),
            LoadGlobal { global, .. } => value_type(self.shared.module.globals[global.0 as usize]),
            LoadItem { ty, .. } | FromItem { ty, .. } => value_type(*ty),
            IntBits { lhs, .. } => self.registers[lhs.0 as usize].0,
            Call { function, .. } => value_type(self.shared.module.functions[function.0 as usize].ret),
            CallRuntime { function, .. } => function.ret.map_or(I64, value_type),
            _ => I64,
        }
    }

    // ---- Control flow ----
    //
    // WebAssembly has no jumps, only loops, and blocks that can be left. This
    // follows Norman Ramsey, "Beyond Relooper" (2022): a block that several
    // places jump to is put after a frame that contains all of them.

    /// Where control can go from a block: first by errors, then at its end.
    fn successors(&self, block: usize) -> Vec<(usize, bool)> {
        let Block { instructions, terminator } = &self.function.blocks[block];
        let mut out: Vec<(usize, bool)> =
            instructions.iter().filter_map(|i| i.error_target()).map(|to| (to.0 as usize, true)).collect();
        if let (0, Some(target)) = (block, self.function.unwind) {
            out.push((target.0 as usize, true));
        }
        out.extend(terminator.successors().iter().map(|to| (to.0 as usize, false)));
        out
    }

    /// Returns whether all loops have a single entrance.
    fn find_structure(&mut self) -> bool {
        let count = self.function.blocks.len();
        let successors: Vec<Vec<(usize, bool)>> = (0..count).map(|b| self.successors(b)).collect();
        // Depth first, without recursion.
        let mut finished = Vec::new();
        let mut seen = vec![false; count];
        let mut stack = vec![(0, 0)];
        seen[0] = true;
        while let Some((block, at)) = stack.last_mut() {
            match successors[*block].get(*at) {
                Some((next, _)) => {
                    *at += 1;
                    if !std::mem::replace(&mut seen[*next], true) {
                        stack.push((*next, 0));
                    }
                }
                None => finished.push(stack.pop().expect("it is there").0),
            }
        }
        finished.reverse();
        self.order = vec![UNREACHED; count];
        for (place, block) in finished.iter().enumerate() {
            self.order[*block] = place;
        }
        let order = &self.order;

        let mut sources: Vec<Vec<usize>> = vec![Vec::new(); count];
        for block in &finished {
            for (next, is_error) in &successors[*block] {
                if order[*next] <= order[*block] {
                    self.loops.insert(*next);
                } else if *is_error || sources[*next].iter().any(|source| order[*source] < order[*next]) {
                    self.merges.insert(*next);
                }
                sources[*next].push(*block);
            }
        }
        // Dominators, after Cooper, Harvey and Kennedy.
        let mut parent = vec![UNREACHED; count];
        parent[0] = 0;
        loop {
            let mut changed = false;
            for block in &finished[1..] {
                let mut best = UNREACHED;
                for source in sources[*block].iter().filter(|source| parent[**source] != UNREACHED) {
                    let (mut a, mut b) = (*source, best);
                    if best == UNREACHED {
                        best = a;
                        continue;
                    }
                    while a != b {
                        while order[a] > order[b] {
                            a = parent[a];
                        }
                        while order[b] > order[a] {
                            b = parent[b];
                        }
                    }
                    best = a;
                }
                changed |= std::mem::replace(&mut parent[*block], best) != best;
            }
            if !changed {
                break;
            }
        }
        self.dominated = vec![Vec::new(); count];
        for block in &finished[1..] {
            self.dominated[parent[*block]].push(*block);
        }
        let contains = |outer: usize, mut inner: usize| {
            while order[inner] > order[outer] {
                inner = parent[inner];
            }
            inner == outer
        };
        self.loops.iter().all(|head| sources[*head].iter().all(|s| order[*s] < order[*head] || contains(*head, *s)))
    }

    /// The code of a block and of all that can only be reached through it.
    /// `start` is where to go at once if there is no stack left.
    fn tree(&mut self, block: usize, start: Option<usize>) {
        let is_loop = self.loops.contains(&block);
        let mut after: Vec<usize> = self.dominated[block].iter().copied().filter(|b| self.merges.contains(b)).collect();
        after.sort_by_key(|b| std::cmp::Reverse(self.order[*b]));
        if is_loop {
            self.code.extend_from_slice(&[0x03, 0x40]);
            self.frames.push(Frame::Loop(block));
        }
        for next in &after {
            self.code.extend_from_slice(&[0x02, 0x40]);
            self.frames.push(Frame::Before(*next));
        }
        if let Some(target) = start {
            self.no_stack_left(target);
        }
        self.contents(block);
        for next in after.iter().rev() {
            self.code.push(0x0B);
            self.frames.pop();
            self.tree(*next, None);
        }
        if is_loop {
            self.code.push(0x0B);
            self.frames.pop();
        }
    }

    /// Puts all blocks into one loop, for loops with several entrances, which
    /// generators have.
    fn dispatch(&mut self, start: Option<usize>) {
        let mut blocks: Vec<usize> = (0..self.order.len()).filter(|b| self.order[*b] != UNREACHED).collect();
        blocks.sort_by_key(|b| self.order[*b]);
        self.code.extend_from_slice(&[0x03, 0x40]);
        self.frames.push(Frame::Dispatch);
        for _ in &blocks {
            self.code.extend_from_slice(&[0x02, 0x40]);
            self.frames.push(Frame::If);
        }
        if let Some(target) = start {
            self.no_stack_left(target);
        }
        self.get(self.next);
        self.code.push(0x0E);
        unsigned(&mut self.code, blocks.len() as u64 - 1);
        for depth in 0..blocks.len() {
            unsigned(&mut self.code, depth as u64);
        }
        for block in blocks {
            self.code.push(0x0B);
            self.frames.pop();
            self.contents(block);
        }
        self.code.push(0x0B);
        self.frames.pop();
    }

    fn no_stack_left(&mut self, target: usize) {
        self.get(self.failed);
        self.open_if();
        // This can be in a loop.
        self.i32(0);
        self.set(self.failed);
        self.jump(usize::MAX, target);
        self.close_if();
    }

    fn open_if(&mut self) {
        self.code.extend_from_slice(&[0x04, 0x40]);
        self.frames.push(Frame::If);
    }

    fn close_if(&mut self) {
        self.code.push(0x0B);
        self.frames.pop();
    }

    fn jump(&mut self, from: usize, to: usize) {
        let place = |frame: &Frame| match frame {
            Frame::Before(block) | Frame::Loop(block) => *block == to,
            Frame::Dispatch => true,
            Frame::If => false,
        };
        let is_direct = !self.merges.contains(&to)
            && from != usize::MAX
            && self.order[to] > self.order[from]
            && self.frames.first() != Some(&Frame::Dispatch);
        if is_direct {
            return self.tree(to, None);
        }
        let depth = self.frames.iter().rev().position(place).expect("there is a frame for every jump");
        if self.frames.first() == Some(&Frame::Dispatch) {
            self.i32(self.order[to] as i32);
            self.set(self.next);
        }
        self.code.push(0x0C);
        unsigned(&mut self.code, depth as u64);
    }

    fn contents(&mut self, block: usize) {
        let function = self.function;
        for instruction in &function.blocks[block].instructions {
            self.instruction(instruction);
        }
        match function.blocks[block].terminator {
            Terminator::Jump(to) => self.jump(block, to.0 as usize),
            Terminator::Branch { condition, then_block, else_block } => {
                self.read(condition, I32);
                self.open_if();
                self.jump(block, then_block.0 as usize);
                self.code.push(0x05);
                self.jump(block, else_block.0 as usize);
                self.close_if();
            }
            Terminator::Return(value) => {
                if !self.is_entry {
                    if !function.is_leaf {
                        self.stack(0x6A);
                    }
                    self.read(value, value_type(function.ret));
                }
                self.code.push(0x0F);
            }
            Terminator::Yield(_) | Terminator::Unreachable => self.code.push(0x00),
        }
    }

    /// Follows the report of an error.
    fn fail(&mut self, target: Option<BlockId>) {
        match target {
            Some(target) => self.jump(usize::MAX, target.0 as usize),
            None => self.code.push(0x00),
        }
    }

    // ---- Instructions ----

    fn i32(&mut self, n: i32) {
        self.code.push(0x41);
        signed(&mut self.code, n as i64);
    }

    fn i64(&mut self, n: i64) {
        self.code.push(0x42);
        signed(&mut self.code, n);
    }

    fn get(&mut self, variable: u32) {
        self.code.push(0x20);
        unsigned(&mut self.code, variable as u64);
    }

    fn set(&mut self, variable: u32) {
        self.code.push(0x21);
        unsigned(&mut self.code, variable as u64);
    }

    fn global(&mut self, op: u8, global: u32) {
        self.code.push(op);
        unsigned(&mut self.code, global as u64);
    }

    /// A load or store.
    fn memory(&mut self, op: u8, offset: u32) {
        self.code.extend_from_slice(&[op, 2]);
        unsigned(&mut self.code, offset as u64);
    }

    fn type_of(&self, reg: Reg) -> u8 {
        self.registers[reg.0 as usize].0
    }

    fn read(&mut self, reg: Reg, ty: u8) {
        let (from, variable) = self.registers[reg.0 as usize];
        self.get(variable);
        convert(&mut self.code, from, ty);
    }

    fn write(&mut self, reg: Reg) {
        self.set(self.registers[reg.0 as usize].1);
    }

    fn call(&mut self, index: usize) {
        self.code.push(0x10);
        unsigned(&mut self.code, index as u64);
    }

    fn runtime(&mut self, function: &'static RuntimeFn) {
        let index = self.shared.imports.iter().position(|known| known.name == function.name);
        self.call(index.expect("collected before"));
    }

    fn overflow_if(&mut self, line: u32, target: Option<BlockId>) {
        self.open_if();
        self.i64(line as i64);
        self.runtime(&rt::OVERFLOW);
        self.fail(target);
        self.close_if();
    }

    /// Does operations on integers without a call if all numbers are small, like the
    /// function with this name in `src/codegen`. If it returns true, the code for other
    /// numbers must follow, and `close_if`.
    fn small_ints(&mut self, dst: Option<Reg>, name: &str, args: &[Reg]) -> bool {
        let (Some(a), Some(name)) = (args.first().copied(), name.strip_prefix("py_big_")) else { return false };
        // `a` and `b` if they are numbers and not pointers
        let number = |t: &mut Self, reg: Reg| {
            t.read(reg, I64);
            t.i64(1);
            t.code.push(0x87);
        };
        let has_two = matches!(name, "add" | "sub" | "mul" | "compare" | "and" | "or" | "xor" | "floor_div" | "mod" | "shr");
        match name {
            "retain" | "release" | "to_int" | "to_float" | "from_int" | "int_compare" => {}
            _ if has_two => {}
            _ => return false,
        }
        let b = args.get(1).copied().unwrap_or(a);
        let write = |t: &mut Self| {
            if let Some(dst) = dst {
                t.write(dst);
            }
        };
        // Leaves whether the short way works, as the lowest bit of a number with 64
        // bits. Some results are already calculated for that.
        match name {
            "from_int" => {
                self.read(a, I64);
                self.i64(1);
                self.code.push(0x86);
                self.i64(1);
                self.code.push(0x84);
                write(self);
                // (dst ^ a) >= 0
                self.read(dst.expect("has a result"), I64);
                self.read(a, I64);
                self.i64(-1);
                self.code.extend_from_slice(&[0x85, 0x85]);
                self.i64(63);
                self.code.push(0x88);
            }
            "add" | "sub" => {
                let dst = dst.expect("has a result");
                self.read(a, I64);
                self.read(b, I64);
                self.i64(1);
                self.code.extend_from_slice(&[0x7D, if name == "add" { 0x7C } else { 0x7D }]);
                self.write(dst);
                // An overflow changes the sign, see `IntChecked`. The lowest bit of `b`
                // does not matter for that.
                self.read(a, I64);
                self.read(dst, I64);
                self.code.push(0x85);
                self.read(b, I64);
                self.read(if name == "add" { dst } else { a }, I64);
                self.code.extend_from_slice(&[0x85, 0x83]);
                self.i64(-1);
                self.code.push(0x85);
                self.i64(63);
                self.code.push(0x88);
            }
            "mul" => {
                // Both have less than 32 bits.
                for reg in [a, b] {
                    self.read(reg, I64);
                    self.i64(0xffff_fffe);
                    self.code.push(0x7C);
                    self.i64(0x1_ffff_fffe);
                    self.code.push(0x54);
                }
                self.code.extend_from_slice(&[0x71, 0xAD]);
            }
            "floor_div" | "mod" => {
                self.read(b, I64);
                self.i64(1);
                self.code.extend_from_slice(&[0x55, 0xAD]);
            }
            "shr" => {
                self.read(b, I64);
                self.i64(2 * 62 + 1);
                self.code.extend_from_slice(&[0x58, 0xAD]);
            }
            "int_compare" => {
                // The other one has less than 64 bits: (b + 2^62) >= 0, unsigned
                self.read(b, I64);
                self.i64(1 << 62);
                self.code.push(0x7C);
                self.i64(-1);
                self.code.push(0x85);
                self.i64(63);
                self.code.push(0x88);
            }
            _ => self.i64(1),
        }
        if name != "from_int" {
            self.read(a, I64);
            self.code.push(0x83);
        }
        if has_two {
            self.read(b, I64);
            self.code.push(0x83);
        }
        self.code.push(0xA7);
        self.i32(1);
        self.code.push(0x71);
        self.open_if();
        // 2n + 1
        let odd = |t: &mut Self| {
            t.i64(1);
            t.code.push(0x86);
            t.i64(1);
            t.code.push(0x84);
        };
        match name {
            "to_int" => number(self, a),
            "to_float" => {
                number(self, a);
                self.code.push(0xB9);
            }
            "mul" => {
                number(self, a);
                number(self, b);
                self.code.push(0x7E);
                odd(self);
            }
            "compare" | "int_compare" => {
                number(self, a);
                if name == "compare" { number(self, b) } else { self.read(b, I64) }
                self.code.push(0x7D);
            }
            "and" | "or" | "xor" => {
                self.read(a, I64);
                self.read(b, I64);
                match name {
                    "and" => self.code.push(0x83),
                    "or" => self.code.push(0x84),
                    _ => {
                        self.code.push(0x85);
                        self.i64(1);
                        self.code.push(0x84);
                    }
                }
            }
            "shr" => {
                self.read(a, I64);
                number(self, b);
                self.code.push(0x87);
                self.i64(1);
                self.code.push(0x84);
            }
            "floor_div" | "mod" => {
                // See `IntFloorDivConst` and `IntModConst`.
                number(self, a);
                number(self, b);
                self.code.push(if name == "mod" { 0x81 } else { 0x7F });
                number(self, a);
                number(self, b);
                self.code.push(0x81);
                self.i64(63);
                self.code.push(0x87);
                if name == "mod" {
                    number(self, b);
                    self.code.push(0x83);
                }
                self.code.push(0x7C);
                odd(self);
            }
            _ => {}
        }
        if !matches!(name, "retain" | "release" | "from_int" | "add" | "sub") {
            write(self);
        }
        self.code.push(0x05);
        true
    }

    fn instruction(&mut self, instruction: &Instruction) {
        use Instruction::*;
        match *instruction {
            ConstInt { dst, value } => {
                self.i64(value);
                self.write(dst);
            }
            ConstFloat { dst, value } => {
                self.code.push(0x44);
                self.code.extend_from_slice(&value.to_bits().to_le_bytes());
                self.write(dst);
            }
            ConstBool { dst, value } => {
                self.i32(value as i32);
                self.write(dst);
            }
            ConstStr { dst, value } => {
                self.global(0x23, BASE);
                self.i32(self.shared.strings[value.0 as usize] as i32);
                self.code.extend_from_slice(&[0x6A, 0xAD]);
                self.write(dst);
            }
            ConstNull { dst } => {
                self.i64(0);
                self.write(dst);
            }
            LoadLocal { dst, local } => {
                self.get(local.0);
                self.write(dst);
            }
            StoreLocal { local, src } => {
                self.read(src, value_type(self.function.locals[local.0 as usize]));
                self.set(local.0);
            }
            LoadGlobal { dst, global } => {
                self.global(0x23, FIRST_GLOBAL + global.0);
                self.write(dst);
            }
            StoreGlobal { global, src } => {
                self.read(src, value_type(self.shared.module.globals[global.0 as usize]));
                self.global(0x24, FIRST_GLOBAL + global.0);
            }
            IntChecked { dst, op, lhs, rhs, line, target } => {
                self.read(lhs, I64);
                self.read(rhs, I64);
                self.code.push(match op {
                    Arith::Add => 0x7C,
                    Arith::Sub => 0x7D,
                    Arith::Mul => 0x7E,
                });
                self.write(dst);
                if op == Arith::Mul {
                    // Numbers of 32 bits are safe: sign_extend(x) == x.
                    for (i, reg) in [lhs, rhs].into_iter().enumerate() {
                        self.read(reg, I64);
                        self.code.push(0xC4);
                        self.read(reg, I64);
                        self.code.push(0x52);
                        if i == 1 {
                            self.code.push(0x72);
                        }
                    }
                    self.open_if();
                    self.read(lhs, I64);
                    self.read(rhs, I64);
                    self.call(self.shared.imports.len() + self.shared.module.functions.len());
                    self.overflow_if(line, target);
                    self.close_if();
                    return;
                }
                // Signs: the result differs from both operands, or from the
                // first one if the operands differ.
                self.read(lhs, I64);
                self.read(dst, I64);
                self.code.push(0x85);
                self.read(rhs, I64);
                self.read(if op == Arith::Add { dst } else { lhs }, I64);
                self.code.extend_from_slice(&[0x85, 0x83, 0x42, 0, 0x53]);
                self.overflow_if(line, target);
            }
            IntBits { dst, op, lhs, rhs } => {
                let ty = self.type_of(lhs);
                self.read(lhs, ty);
                self.read(rhs, ty);
                let (narrow, wide) = match op {
                    Bits::And => (0x71, 0x83),
                    Bits::Or => (0x72, 0x84),
                    Bits::Xor => (0x73, 0x85),
                    Bits::Shr => (0x75, 0x87),
                };
                self.code.push(if ty == I32 { narrow } else { wide });
                self.write(dst);
            }
            IntAddWrap { dst, lhs, rhs } => {
                self.read(lhs, I64);
                self.read(rhs, I64);
                self.code.push(0x7C);
                self.write(dst);
            }
            // See `src/codegen` for both.
            IntFloorDivConst { dst, lhs, divisor } => {
                self.read(lhs, I64);
                self.i64(divisor);
                self.code.push(0x7F);
                self.read(lhs, I64);
                self.i64(divisor);
                self.code.push(0x81);
                self.i64(63);
                self.code.extend_from_slice(&[0x87, 0x7C]);
                self.write(dst);
            }
            IntModConst { dst, lhs, divisor } => {
                self.read(lhs, I64);
                self.i64(divisor);
                self.code.push(0x81);
                self.write(dst);
                self.read(dst, I64);
                self.read(dst, I64);
                self.i64(63);
                self.code.push(0x87);
                self.i64(divisor);
                self.code.extend_from_slice(&[0x83, 0x7C]);
                self.write(dst);
            }
            FloatArith { dst, op, lhs, rhs } => {
                self.read(lhs, F64);
                self.read(rhs, F64);
                self.code.push(match op {
                    Arith::Add => 0xA0,
                    Arith::Sub => 0xA1,
                    Arith::Mul => 0xA2,
                });
                self.write(dst);
            }
            FloatNeg { dst, src } => {
                self.read(src, F64);
                self.code.push(0x9A);
                self.write(dst);
            }
            FloatAbs { dst, src } => {
                self.read(src, F64);
                self.code.push(0x99);
                self.write(dst);
            }
            IntCompare { dst, op, lhs, rhs } => {
                let ty = if (self.type_of(lhs), self.type_of(rhs)) == (I32, I32) { I32 } else { I64 };
                self.read(lhs, ty);
                self.read(rhs, ty);
                let code = match op {
                    CompareOp::Eq => 0x46,
                    CompareOp::Ne => 0x47,
                    CompareOp::Lt => 0x48,
                    CompareOp::Gt => 0x4A,
                    CompareOp::Le => 0x4C,
                    CompareOp::Ge => 0x4E,
                };
                self.code.push(if ty == I32 { code } else { code + 0x0B });
                self.write(dst);
            }
            FloatCompare { dst, op, lhs, rhs } => {
                self.read(lhs, F64);
                self.read(rhs, F64);
                self.code.push(match op {
                    CompareOp::Eq => 0x61,
                    CompareOp::Ne => 0x62,
                    CompareOp::Lt => 0x63,
                    CompareOp::Gt => 0x64,
                    CompareOp::Le => 0x65,
                    CompareOp::Ge => 0x66,
                });
                self.write(dst);
            }
            ListLen { dst, list } => {
                self.read(list, I32);
                self.memory(0x35, LEN);
                self.write(dst);
            }
            ListItems { dst, list } => {
                self.read(list, I32);
                self.memory(0x28, LIST_ITEMS);
                self.write(dst);
            }
            ListItem { dst, list, index, write, line, target, positive, parts } => {
                let length = |t: &mut Self| match parts {
                    Some((len, _)) => t.read(len, I64),
                    None => {
                        t.read(list, I32);
                        t.memory(0x35, LEN);
                    }
                };
                self.read(index, I64);
                if !positive {
                    // index + (index < 0 ? len : 0)
                    length(self);
                    self.i64(0);
                    self.read(index, I64);
                    self.i64(0);
                    self.code.extend_from_slice(&[0x53, 0x1B, 0x7C]);
                }
                self.set(self.index);
                self.get(self.index);
                length(self);
                self.code.push(0x5A);
                self.open_if();
                self.i32(write as i32);
                self.i64(line as i64);
                self.runtime(&rt::INDEX_ERROR);
                self.fail(target);
                self.close_if();
                match parts {
                    Some((_, items)) => self.read(items, I32),
                    None => {
                        self.read(list, I32);
                        self.memory(0x28, LIST_ITEMS);
                    }
                }
                self.get(self.index);
                self.code.push(0xA7);
                self.i32(3);
                self.code.extend_from_slice(&[0x74, 0x6A]);
                self.write(dst);
            }
            TupleItem { dst, tuple, index } => {
                self.read(tuple, I32);
                self.i32(TUPLE_ITEMS as i32 + 8 * index as i32);
                self.code.push(0x6A);
                self.write(dst);
            }
            LoadItem { dst, address, ty } => {
                self.read(address, I32);
                self.memory(
                    match value_type(ty) {
                        I32 => 0x28,
                        I64 => 0x29,
                        _ => 0x2B,
                    },
                    0,
                );
                self.write(dst);
            }
            StoreItem { address, src } => {
                self.read(address, I32);
                self.read(src, I64);
                self.memory(0x37, 0);
            }
            ToItem { dst, src } => {
                self.read(src, I64);
                self.write(dst);
            }
            FromItem { dst, src, ty } => {
                self.read(src, value_type(ty));
                self.write(dst);
            }
            FunctionAddress { dst, function } => {
                let place = self.shared.table.iter().position(|known| *known == function).expect("collected before");
                self.global(0x23, TABLE);
                self.i32(place as i32);
                self.code.extend_from_slice(&[0x6A, 0xAD]);
                self.write(dst);
            }
            BoolNot { dst, src } => {
                self.read(src, I32);
                self.code.push(0x45);
                self.write(dst);
            }
            BoolToInt { dst, src } => {
                self.read(src, I64);
                self.write(dst);
            }
            IntToFloat { dst, src } => {
                self.read(src, I64);
                self.code.push(0xB9);
                self.write(dst);
            }
            Call { dst, function, ref args } => {
                let callee = &self.shared.module.functions[function.0 as usize];
                for (arg, ty) in args.iter().zip(&callee.locals) {
                    self.read(*arg, value_type(*ty));
                }
                self.call(self.shared.imports.len() + function.0 as usize);
                self.write(dst);
            }
            CallRuntime { dst, function, ref args } => {
                let (params, results) = &self.shared.exports[function.name];
                let is_short = self.small_ints(dst, function.name, args);
                for (arg, ty) in args.iter().zip(params) {
                    self.read(*arg, *ty);
                }
                self.runtime(function);
                match (dst, results.first()) {
                    (Some(dst), Some(ty)) => {
                        let to = self.type_of(dst);
                        convert(&mut self.code, *ty, to);
                        self.write(dst);
                    }
                    (None, Some(_)) => self.code.push(0x1A),
                    _ => {}
                }
                if is_short {
                    self.close_if();
                }
            }
            CheckRaised { target } => {
                self.global(0x23, RAISED);
                self.memory(0x28, 0);
                self.open_if();
                self.fail(Some(target));
                self.close_if();
            }
        }
    }
}
