//! The syntax tree produced by the parser. It carries no type information.

use crate::error::Pos;

#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub pos: Pos,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    Expr(Expr),
    /// The annotation only matters if it helps to type an empty list.
    Assign { name: String, annotation: Option<Annotation>, value: Expr },
    /// `name op= value`
    AugAssign { name: String, op: BinaryOp, value: Expr },
    /// `base[index] = value`
    AssignIndex { base: Expr, index: Expr, value: Expr },
    /// `base[index] op= value`
    AugAssignIndex { base: Expr, index: Expr, op: BinaryOp, value: Expr },
    /// `object.name = value`
    AssignAttribute { object: Expr, name: String, annotation: Option<Annotation>, value: Expr },
    /// `object.name op= value`
    AugAssignAttribute { object: Expr, name: String, op: BinaryOp, value: Expr },
    If { condition: Expr, body: Vec<Stmt>, else_body: Vec<Stmt> },
    While { condition: Expr, body: Vec<Stmt>, else_body: Vec<Stmt> },
    /// `del` of names and of items.
    Delete(Vec<Expr>),
    /// `a, b = value` or `a = b = value`. The target is a tuple of names,
    /// items, attributes and tuples, or a chain of all those.
    Unpack { target: Expr, value: Expr },
    /// The target is a name, or a tuple of names, starred names and tuples.
    For { target: Expr, iterable: Expr, body: Vec<Stmt>, else_body: Vec<Stmt> },
    FunctionDef(FunctionDef),
    ClassDef(ClassDef),
    Return(Option<Expr>),
    /// `raise value from cause`. Without a value, raises the exception that is
    /// being handled again.
    Raise { value: Option<Expr>, cause: Option<Expr> },
    Assert { condition: Expr, message: Option<Expr> },
    Try { body: Vec<Stmt>, handlers: Vec<Handler>, else_body: Vec<Stmt>, finally_body: Vec<Stmt> },
    /// `with manager as target`. Several managers become nested statements.
    With { manager: Expr, target: Option<Expr>, body: Vec<Stmt> },
    Global(Vec<String>),
    Nonlocal(Vec<String>),
    Break,
    Continue,
    Pass,
}

/// `except classes as name`
#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    /// The names of the classes; `None` to handle everything.
    pub classes: Option<Vec<(String, Pos)>>,
    pub name: Option<String>,
    pub body: Vec<Stmt>,
    pub pos: Pos,
}

/// A type annotation such as `dict[str, int]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Annotation {
    /// Empty for annotations of any other form.
    pub name: String,
    pub args: Vec<Annotation>,
}

/// `for target in iterable if condition ...` inside a comprehension.
#[derive(Debug, Clone, PartialEq)]
pub struct Clause {
    pub target: Expr,
    pub iterable: Expr,
    pub conditions: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionDef {
    pub name: String,
    pub params: Vec<Param>,
    pub body: Vec<Stmt>,
    /// From top to bottom; the last one is applied first.
    pub decorators: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub kind: ParamKind,
    pub annotation: Option<Annotation>,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    Plain,
    /// Before a `/`.
    PositionalOnly,
    /// After `*` or `*args`.
    KeywordOnly,
    /// `*args`
    Rest,
    /// `**kwargs`
    KeywordRest,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassDef {
    pub name: String,
    pub base: Option<String>,
    /// Methods, class variables, `pass` and docstrings.
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub pos: Pos,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Integer(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    None,
    Name(String),
    Unary { op: UnaryOp, operand: Box<Expr> },
    Binary { left: Box<Expr>, op: BinaryOp, right: Box<Expr> },
    /// `first op1 e1 op2 e2 ...`; each operand is evaluated at most once.
    Compare { first: Box<Expr>, rest: Vec<(CompareOp, Expr)> },
    /// Short-circuiting `and` / `or`.
    Logical { left: Box<Expr>, op: LogicalOp, right: Box<Expr> },
    /// `then_value if condition else else_value`
    Conditional { condition: Box<Expr>, then_value: Box<Expr>, else_value: Box<Expr> },
    Call { function: String, args: Vec<Expr>, keywords: Vec<(String, Expr)> },
    /// Calls the value of an expression that is not just a name.
    CallValue { callee: Box<Expr>, args: Vec<Expr>, keywords: Vec<(String, Expr)> },
    /// A function without a name, whose body is one `return`.
    Lambda(Box<FunctionDef>),
    List(Vec<Expr>),
    Tuple(Vec<Expr>),
    FString(Vec<FStringPart>),
    Dict(Vec<(Expr, Expr)>),
    /// `[element for ...]`, or `{element: value for ...}` if there is a value.
    Comprehension { element: Box<Expr>, value: Option<Box<Expr>>, clauses: Vec<Clause> },
    Index { base: Box<Expr>, index: Box<Expr> },
    Slice { base: Box<Expr>, lower: Option<Box<Expr>>, upper: Option<Box<Expr>>, step: Option<Box<Expr>> },
    Attribute { object: Box<Expr>, name: String },
    /// `left is right` or `left is not right`
    Is { left: Box<Expr>, right: Box<Expr>, negated: bool },
    /// The name `**` stands for `**value`, which comes last.
    MethodCall { object: Box<Expr>, method: String, args: Vec<Expr>, keywords: Vec<(String, Expr)> },
    /// `item in container` or `item not in container`
    Contains { item: Box<Expr>, container: Box<Expr>, negated: bool },
    /// `name := value`
    Named { name: String, value: Box<Expr> },
    /// `*value` as an argument of a call, or `*target` in the target of an
    /// assignment or loop.
    Starred(Box<Expr>),
    /// The targets of `a = b = value`, from left to right.
    Chain(Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum FStringPart {
    Text(String),
    /// `{value!conversion:spec}`
    Value { value: Expr, conversion: Option<char>, spec: Vec<FStringPart> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Pos,
    Not,
    Invert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicalOp {
    And,
    Or,
}

impl BinaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::FloorDiv => "//",
            BinaryOp::Mod => "%",
            BinaryOp::Pow => "**",
            BinaryOp::BitAnd => "&",
            BinaryOp::BitOr => "|",
            BinaryOp::BitXor => "^",
            BinaryOp::Shl => "<<",
            BinaryOp::Shr => ">>",
        }
    }
}

impl Expr {
    /// The expressions directly inside this one.
    pub fn children(&self) -> Vec<&Expr> {
        fn parts<'a>(list: &'a [FStringPart], out: &mut Vec<&'a Expr>) {
            for part in list {
                if let FStringPart::Value { value, spec, .. } = part {
                    out.push(value);
                    parts(spec, out);
                }
            }
        }
        let mut out: Vec<&Expr> = Vec::new();
        match &self.kind {
            ExprKind::Integer(_) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Bool(_) | ExprKind::None
            | ExprKind::Name(_) => {}
            ExprKind::Unary { operand: e, .. }
            | ExprKind::Attribute { object: e, .. }
            | ExprKind::Named { value: e, .. }
            | ExprKind::Starred(e) => out.push(e),
            ExprKind::Binary { left, right, .. }
            | ExprKind::Logical { left, right, .. }
            | ExprKind::Is { left, right, .. }
            | ExprKind::Contains { item: left, container: right, .. }
            | ExprKind::Index { base: left, index: right } => out.extend([&**left, &**right]),
            ExprKind::Compare { first, rest } => {
                out.push(first);
                out.extend(rest.iter().map(|(_, e)| e));
            }
            ExprKind::Conditional { condition, then_value, else_value } => {
                out.extend([&**condition, &**then_value, &**else_value]);
            }
            ExprKind::Call { args, keywords, .. } => {
                out.extend(args);
                out.extend(keywords.iter().map(|(_, e)| e));
            }
            ExprKind::Lambda(def) => {
                out.extend(def.params.iter().filter_map(|param| param.default.as_ref()));
                out.extend(def.body.iter().flat_map(|stmt| stmt.parts().0));
            }
            ExprKind::MethodCall { object, args, keywords, .. } | ExprKind::CallValue { callee: object, args, keywords } => {
                out.push(object);
                out.extend(args);
                out.extend(keywords.iter().map(|(_, e)| e));
            }
            ExprKind::List(items) | ExprKind::Tuple(items) | ExprKind::Chain(items) => out.extend(items),
            ExprKind::FString(list) => parts(list, &mut out),
            ExprKind::Dict(items) => items.iter().for_each(|(k, v)| out.extend([k, v])),
            ExprKind::Comprehension { element, value, clauses } => {
                for clause in clauses {
                    out.push(&clause.iterable);
                    out.extend(&clause.conditions);
                }
                out.push(element);
                out.extend(value.as_deref());
            }
            ExprKind::Slice { base, lower, upper, step } => {
                out.push(base);
                out.extend(lower.as_deref());
                out.extend(upper.as_deref());
                out.extend(step.as_deref());
            }
        }
        out
    }
}

impl Stmt {
    /// The expressions directly in this statement, without the targets of
    /// assignments, and the blocks in it. Nested definitions are left out.
    pub fn parts(&self) -> (Vec<&Expr>, Vec<&[Stmt]>) {
        match &self.kind {
            StmtKind::Expr(e) | StmtKind::Assign { value: e, .. } | StmtKind::AugAssign { value: e, .. }
            | StmtKind::Unpack { value: e, .. } | StmtKind::Return(Some(e)) => (vec![e], vec![]),
            StmtKind::AssignIndex { base, index, value } | StmtKind::AugAssignIndex { base, index, value, .. } => {
                (vec![base, index, value], vec![])
            }
            StmtKind::AssignAttribute { object, value, .. } | StmtKind::AugAssignAttribute { object, value, .. } => {
                (vec![object, value], vec![])
            }
            StmtKind::Delete(targets) => (targets.iter().collect(), vec![]),
            StmtKind::Raise { value, cause } => (value.iter().chain(cause).collect(), vec![]),
            StmtKind::Assert { condition, message } => (std::iter::once(condition).chain(message).collect(), vec![]),
            StmtKind::Try { body, handlers, else_body, finally_body } => {
                let mut blocks = vec![&body[..]];
                blocks.extend(handlers.iter().map(|handler| &handler.body[..]));
                blocks.extend([&else_body[..], &finally_body[..]]);
                (vec![], blocks)
            }
            StmtKind::With { manager, body, .. } => (vec![manager], vec![body]),
            StmtKind::If { condition: e, body, else_body }
            | StmtKind::While { condition: e, body, else_body }
            | StmtKind::For { iterable: e, body, else_body, .. } => (vec![e], vec![body, else_body]),
            StmtKind::FunctionDef(_) | StmtKind::ClassDef(_) | StmtKind::Return(None) | StmtKind::Global(_)
            | StmtKind::Nonlocal(_)
            | StmtKind::Break | StmtKind::Continue | StmtKind::Pass => (vec![], vec![]),
        }
    }
}
