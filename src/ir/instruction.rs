//! The compiler's own instruction set.
//!
//! A function is a list of basic blocks. Registers are assigned exactly once.
//! Locals are mutable and are the only way to carry a value around a loop or
//! out of a branch; the code generator turns them into SSA form.

use crate::parser::ast::CompareOp;
use crate::runtime::RuntimeFn;
use std::fmt;

/// Machine-level types. Python's `None` is an `I64` that is always 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    I64,
    F64,
    Bool,
    /// A pointer to a reference-counted string, list or dict.
    Ptr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Reg(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StringId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FuncId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId(pub u32);

pub struct Module {
    /// `functions[0]` is the program's top-level code.
    pub functions: Vec<Function>,
    pub globals: Vec<Ty>,
    pub strings: Vec<String>,
}

pub struct Function {
    pub name: String,
    /// The first `params` locals are the parameters.
    pub params: usize,
    pub locals: Vec<Ty>,
    pub ret: Ty,
    pub registers: u32,
    pub blocks: Vec<Block>,
    /// Where to go if there is no stack left for the function. Only set in
    /// programs that can catch errors.
    pub unwind: Option<BlockId>,
}

pub struct Block {
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    ConstInt { dst: Reg, value: i64 },
    ConstFloat { dst: Reg, value: f64 },
    ConstBool { dst: Reg, value: bool },
    ConstStr { dst: Reg, value: StringId },
    /// The null pointer, held by string variables before their first assignment.
    ConstNull { dst: Reg },
    LoadLocal { dst: Reg, local: LocalId },
    StoreLocal { local: LocalId, src: Reg },
    LoadGlobal { dst: Reg, global: GlobalId },
    StoreGlobal { global: GlobalId, src: Reg },
    /// Integer arithmetic that reports an OverflowError, and then goes to
    /// `target`. Without one, errors end the program.
    IntChecked { dst: Reg, op: Arith, lhs: Reg, rhs: Reg, line: u32, target: Option<BlockId> },
    /// Bitwise operations on two ints or two bools. `Shr` needs a right side
    /// from 0 to 63.
    IntBits { dst: Reg, op: Bits, lhs: Reg, rhs: Reg },
    /// Integer addition that wraps around.
    IntAddWrap { dst: Reg, lhs: Reg, rhs: Reg },
    /// Floor division by a positive constant.
    IntFloorDivConst { dst: Reg, lhs: Reg, divisor: i64 },
    /// Modulo by a positive constant.
    IntModConst { dst: Reg, lhs: Reg, divisor: i64 },
    FloatArith { dst: Reg, op: Arith, lhs: Reg, rhs: Reg },
    FloatNeg { dst: Reg, src: Reg },
    FloatAbs { dst: Reg, src: Reg },
    IntCompare { dst: Reg, op: CompareOp, lhs: Reg, rhs: Reg },
    FloatCompare { dst: Reg, op: CompareOp, lhs: Reg, rhs: Reg },
    /// The length of a list, dict or tuple, the length of a string in bytes,
    /// or the class of an object.
    ListLen { dst: Reg, list: Reg },
    /// The address of a list item, after checking the index and resolving a
    /// negative one. Valid until the list changes. Errors go to `target`.
    ListItem { dst: Reg, list: Reg, index: Reg, write: bool, line: u32, target: Option<BlockId> },
    /// The address of a tuple item that is known to exist, or of an
    /// attribute, which objects store in the same way.
    TupleItem { dst: Reg, tuple: Reg, index: usize },
    LoadItem { dst: Reg, address: Reg, ty: Ty },
    StoreItem { address: Reg, src: Reg },
    /// Converts a value to the 64 bits that represent it as a list item.
    ToItem { dst: Reg, src: Reg },
    FromItem { dst: Reg, src: Reg, ty: Ty },
    /// The address of a compiled function, for the runtime to call.
    FunctionAddress { dst: Reg, function: FuncId },
    BoolNot { dst: Reg, src: Reg },
    BoolToInt { dst: Reg, src: Reg },
    IntToFloat { dst: Reg, src: Reg },
    Call { dst: Reg, function: FuncId, args: Vec<Reg> },
    CallRuntime { dst: Option<Reg>, function: &'static RuntimeFn, args: Vec<Reg> },
    /// Goes to `target` if an exception is pending, and otherwise on.
    CheckRaised { target: BlockId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arith {
    Add,
    Sub,
    Mul,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bits {
    And,
    Or,
    Xor,
    Shr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminator {
    Jump(BlockId),
    Branch { condition: Reg, then_block: BlockId, else_block: BlockId },
    Return(Reg),
    Unreachable,
}

// ---- Printing, for `rustpy emit ir` ----

macro_rules! display_id {
    ($($id:ident $prefix:literal),*) => {
        $(impl fmt::Display for $id {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!($prefix, "{}"), self.0)
            }
        })*
    };
}
display_id!(Reg "r", LocalId "$", GlobalId "@", StringId "str", FuncId "fn", BlockId "block");

fn list(regs: &[Reg]) -> String {
    regs.iter().map(Reg::to_string).collect::<Vec<_>>().join(", ")
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, text) in self.strings.iter().enumerate() {
            writeln!(f, "str{i} = {text:?}")?;
        }
        for (i, ty) in self.globals.iter().enumerate() {
            writeln!(f, "@{i}: {ty:?}")?;
        }
        for (i, function) in self.functions.iter().enumerate() {
            writeln!(f, "\nfn{i} {function}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let locals: Vec<String> =
            self.locals.iter().enumerate().map(|(i, ty)| format!("${i}: {ty:?}")).collect();
        let (params, rest) = locals.split_at(self.params);
        writeln!(f, "{}({}) -> {:?}", self.name, params.join(", "), self.ret)?;
        if !rest.is_empty() {
            writeln!(f, "  locals {}", rest.join(", "))?;
        }
        for (i, block) in self.blocks.iter().enumerate() {
            writeln!(f, "block{i}:")?;
            for instruction in &block.instructions {
                writeln!(f, "    {instruction}")?;
            }
            writeln!(f, "    {}", block.terminator)?;
        }
        Ok(())
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Instruction::*;
        match self {
            ConstInt { dst, value } => write!(f, "{dst} = CONST {value}"),
            ConstFloat { dst, value } => write!(f, "{dst} = CONST {value:?}"),
            ConstBool { dst, value } => write!(f, "{dst} = CONST {value}"),
            ConstStr { dst, value } => write!(f, "{dst} = CONST {value}"),
            ConstNull { dst } => write!(f, "{dst} = CONST null"),
            LoadLocal { dst, local } => write!(f, "{dst} = LOAD {local}"),
            StoreLocal { local, src } => write!(f, "STORE {local}, {src}"),
            LoadGlobal { dst, global } => write!(f, "{dst} = LOAD {global}"),
            StoreGlobal { global, src } => write!(f, "STORE {global}, {src}"),
            IntChecked { dst, op, lhs, rhs, line, .. } => {
                write!(f, "{dst} = INT_{} {lhs}, {rhs}  ; line {line}", op.name())
            }
            IntBits { dst, op, lhs, rhs } => write!(f, "{dst} = BITS_{} {lhs}, {rhs}", format!("{op:?}").to_uppercase()),
            IntAddWrap { dst, lhs, rhs } => write!(f, "{dst} = INT_ADD_WRAP {lhs}, {rhs}"),
            IntFloorDivConst { dst, lhs, divisor } => write!(f, "{dst} = INT_FLOOR_DIV {lhs}, {divisor}"),
            IntModConst { dst, lhs, divisor } => write!(f, "{dst} = INT_MOD {lhs}, {divisor}"),
            FloatArith { dst, op, lhs, rhs } => write!(f, "{dst} = FLOAT_{} {lhs}, {rhs}", op.name()),
            FloatNeg { dst, src } => write!(f, "{dst} = FLOAT_NEG {src}"),
            FloatAbs { dst, src } => write!(f, "{dst} = FLOAT_ABS {src}"),
            IntCompare { dst, op, lhs, rhs } => write!(f, "{dst} = INT_{op:?} {lhs}, {rhs}"),
            FloatCompare { dst, op, lhs, rhs } => write!(f, "{dst} = FLOAT_{op:?} {lhs}, {rhs}"),
            ListLen { dst, list } => write!(f, "{dst} = LIST_LEN {list}"),
            ListItem { dst, list, index, write, line, .. } => {
                let access = if *write { "write" } else { "read" };
                write!(f, "{dst} = LIST_ITEM {list}, {index}  ; {access}, line {line}")
            }
            TupleItem { dst, tuple, index } => write!(f, "{dst} = TUPLE_ITEM {tuple}, {index}"),
            LoadItem { dst, address, ty } => write!(f, "{dst} = LOAD_ITEM {address} as {ty:?}"),
            StoreItem { address, src } => write!(f, "STORE_ITEM {address}, {src}"),
            ToItem { dst, src } => write!(f, "{dst} = TO_ITEM {src}"),
            FromItem { dst, src, ty } => write!(f, "{dst} = FROM_ITEM {src} as {ty:?}"),
            FunctionAddress { dst, function } => write!(f, "{dst} = ADDRESS {function}"),
            BoolNot { dst, src } => write!(f, "{dst} = NOT {src}"),
            BoolToInt { dst, src } => write!(f, "{dst} = BOOL_TO_INT {src}"),
            IntToFloat { dst, src } => write!(f, "{dst} = INT_TO_FLOAT {src}"),
            Call { dst, function, args } => write!(f, "{dst} = CALL {function}({})", list(args)),
            CallRuntime { dst: Some(dst), function, args } => {
                write!(f, "{dst} = CALL {}({})", function.name, list(args))
            }
            CallRuntime { dst: None, function, args } => write!(f, "CALL {}({})", function.name, list(args)),
            CheckRaised { target } => write!(f, "CHECK_RAISED {target}"),
        }
    }
}

impl Arith {
    fn name(self) -> &'static str {
        match self {
            Arith::Add => "ADD",
            Arith::Sub => "SUB",
            Arith::Mul => "MUL",
        }
    }
}

impl fmt::Display for Terminator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Terminator::Jump(block) => write!(f, "JUMP {block}"),
            Terminator::Branch { condition, then_block, else_block } => {
                write!(f, "BRANCH {condition}, {then_block}, {else_block}")
            }
            Terminator::Return(value) => write!(f, "RETURN {value}"),
            Terminator::Unreachable => f.write_str("UNREACHABLE"),
        }
    }
}
