//! What a name means at a place, if an import and something else give it a meaning.
//!
//! The rest of the compiler knows one meaning for a name in a whole scope, and
//! variables that change. Imported functions, classes and modules are neither: they are
//! replaced by what they stand for. So this follows the statements of a scope in the
//! order in which they run, and finds what each name can stand for at every statement.
//! Most often that is one thing. Otherwise `modules.rs` rejects the program.

use crate::error::Pos;
use crate::parser::ast::*;
use crate::semantic::{assigned_names, target_names};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// The names that exist without an import.
const BUILTINS: &[&str] = &[
    "abs", "aiter", "all", "anext", "any", "ascii", "bin", "bool", "breakpoint", "bytearray", "bytes", "callable", "chr",
    "classmethod", "compile", "complex", "delattr", "dict", "dir", "divmod", "enumerate", "eval", "exec", "exit", "filter",
    "float", "format", "frozenset", "getattr", "globals", "hasattr", "hash", "help", "hex", "id", "input", "int",
    "isinstance", "issubclass", "iter", "len", "list", "locals", "map", "max", "memoryview", "min", "next", "object", "oct",
    "open", "ord", "pow", "print", "property", "quit", "range", "repr", "reversed", "round", "set", "setattr", "slice",
    "sorted", "staticmethod", "str", "sum", "super", "tuple", "type", "vars", "zip",
    "ArithmeticError", "AssertionError", "AttributeError", "BaseException", "BaseExceptionGroup", "BlockingIOError",
    "BrokenPipeError", "BufferError", "ChildProcessError", "ConnectionAbortedError", "ConnectionError",
    "ConnectionRefusedError", "ConnectionResetError", "EOFError", "EnvironmentError", "Exception", "ExceptionGroup",
    "FileExistsError", "FileNotFoundError", "FloatingPointError", "GeneratorExit", "IOError", "ImportError", "IndexError",
    "InterruptedError", "IsADirectoryError", "KeyError", "KeyboardInterrupt", "LookupError", "MemoryError",
    "ModuleNotFoundError", "NameError", "NotADirectoryError", "NotImplemented", "NotImplementedError", "OSError",
    "OverflowError", "PermissionError", "ProcessLookupError", "PythonFinalizationError", "RecursionError",
    "ReferenceError", "RuntimeError", "StopAsyncIteration", "StopIteration", "SyntaxError", "SystemError", "SystemExit",
    "TimeoutError", "TypeError", "UnboundLocalError", "UnicodeDecodeError", "UnicodeEncodeError", "UnicodeError",
    "UnicodeTranslateError", "ValueError", "WindowsError", "ZeroDivisionError",
];

/// Whether a name has a meaning without a definition or an import.
pub fn is_builtin(name: &str) -> bool {
    BUILTINS.contains(&name)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Meaning<T> {
    /// Nothing yet, or a builtin.
    Unbound,
    /// The variable of the scope itself.
    Own,
    /// What an import gives, or one of the definitions with that name.
    Is(T),
}

/// What each name can stand for. Names that are missing are unbound.
#[derive(Clone)]
struct State<T> {
    names: HashMap<String, Vec<Meaning<T>>>,
    /// Whether nothing gets here, as after `return`.
    dead: bool,
}

impl<T> Default for State<T> {
    fn default() -> State<T> {
        State { names: HashMap::new(), dead: false }
    }
}

impl<T: Clone + PartialEq> State<T> {
    fn dead() -> State<T> {
        State { dead: true, ..State::default() }
    }

    fn bind(&mut self, name: &str, meaning: Meaning<T>) {
        self.names.insert(name.into(), vec![meaning]);
    }

    /// Adds what the names can stand for elsewhere.
    fn merge(&mut self, other: &State<T>) {
        if other.dead {
            return;
        }
        if self.dead {
            self.clone_from(other);
            return;
        }
        for (name, known) in &mut self.names {
            if !other.names.contains_key(name) && !known.contains(&Meaning::Unbound) {
                known.push(Meaning::Unbound);
            }
        }
        for (name, more) in &other.names {
            let known = self.names.entry(name.clone()).or_insert_with(|| vec![Meaning::Unbound]);
            more.iter().for_each(|meaning| {
                if !known.contains(meaning) {
                    known.push(meaning.clone());
                }
            });
        }
    }
}

/// What the import statements of a scope give, by the places of the statements.
pub type Imports<T> = HashMap<(u32, u32), Vec<(String, Meaning<T>)>>;

/// The names that functions and classes have in the program, and what they then stand
/// for, by the names that the loader gave them. Others are variables of the scope.
pub type Definitions<T> = HashMap<String, (String, T)>;

pub fn key(pos: Pos) -> (u32, u32) {
    (pos.line, pos.col)
}

/// The meanings of the names in a module or function.
pub struct Flow<T> {
    imports: Imports<T>,
    definitions: Definitions<T>,
    /// What holds before the definitions.
    places: RefCell<HashMap<String, State<T>>>,
    /// What holds whenever a function or the methods of a class can run, for definitions
    /// in blocks. Other branches do not matter to them.
    later_of: HashMap<String, State<T>>,
    /// While that is worked out: the definition where the walk starts.
    start: Option<String>,
    /// The names that this is about: those that an import or definition gives a meaning.
    tracked: HashSet<String>,
    /// Those of them that are also variables.
    variables: HashSet<String>,
    /// Names that other scopes change as well, at any time.
    shared: HashSet<String>,
    /// Before the statement that is being resolved.
    now: State<T>,
    /// Whenever a function that the current statement defines can run.
    later: State<T>,
    /// The same for every statement directly in the scope.
    all_later: Vec<State<T>>,
    /// At the start of the blocks that follow in the current statement, from the last.
    blocks: Vec<State<T>>,
    /// At the end of the scope.
    end: State<T>,
    /// Whether the statements are those of a class, whose names are not in this scope.
    pub in_class: bool,
}

/// What to go back to after a block.
pub struct Outer<T>(Vec<State<T>>);

/// What holds after a statement.
pub struct After<T>(Option<(State<T>, State<T>)>);

impl<T: Clone + PartialEq> Flow<T> {
    /// `own` are the names that have a meaning from the start, such as parameters.
    pub fn new<'a>(body: &[Stmt], imports: Imports<T>, definitions: Definitions<T>, shared: HashSet<String>, own: impl Iterator<Item = &'a String>) -> Flow<T> {
        let given = imports.values().flatten().filter(|(_, meaning)| matches!(meaning, Meaning::Is(_)));
        let given = given.map(|(name, _)| name).chain(definitions.values().map(|(name, _)| name));
        let tracked: HashSet<String> = given.cloned().collect();
        let mut flow = Flow {
            imports,
            definitions,
            places: RefCell::default(),
            later_of: HashMap::new(),
            start: None,
            tracked,
            variables: HashSet::new(),
            shared,
            now: State::default(),
            later: State::default(),
            all_later: Vec::new(),
            blocks: Vec::new(),
            end: State::default(),
            in_class: false,
        };
        if flow.tracked.is_empty() {
            return flow;
        }
        assigned_names(body, &mut flow.variables);
        let imported = flow.imports.values().flatten().filter(|(_, meaning)| *meaning == Meaning::Own);
        flow.variables.extend(imported.map(|(name, _)| name.clone()));
        let mut inside = Vec::new();
        definitions_in(body, &mut inside);
        flow.variables.extend(inside.into_iter().filter(|name| !flow.definitions.contains_key(*name)).cloned());
        for name in own.filter(|name| flow.tracked.contains(*name)) {
            flow.now.bind(name, Meaning::Own);
            flow.variables.insert(name.clone());
        }
        // What holds while each statement runs, and then from there to the end.
        let mut state = flow.now.clone();
        for stmt in body {
            let mut seen = State::dead();
            if can_call(stmt) {
                seen.merge(&state);
            }
            state = flow.step(stmt, state, &mut seen).1;
            flow.all_later.push(seen);
        }
        flow.end = state;
        let mut later = flow.end.clone();
        for seen in flow.all_later.iter_mut().rev() {
            later.merge(seen);
            seen.clone_from(&later);
        }
        for (index, stmt) in body.iter().enumerate() {
            let mut inside = Vec::new();
            stmt.parts().1.into_iter().for_each(|block| definitions_in(block, &mut inside));
            for name in inside.into_iter().filter(|name| flow.definitions.contains_key(*name)) {
                flow.start = Some(name.clone());
                let mut later = State::dead();
                let mut state = flow.step(stmt, State::dead(), &mut later).1;
                for stmt in &body[index + 1..] {
                    if can_call(stmt) {
                        later.merge(&state);
                    }
                    state = flow.step(stmt, state, &mut later).1;
                }
                later.merge(&state);
                flow.later_of.insert(name.clone(), later);
            }
        }
        flow.start = None;
        flow
    }

    /// For a module that has run.
    pub fn ended(imports: &HashMap<String, T>) -> Flow<T> {
        let mut flow = Flow::new(&[], HashMap::new(), HashMap::new(), HashSet::new(), std::iter::empty());
        for (name, binding) in imports {
            flow.tracked.insert(name.clone());
            flow.now.bind(name, Meaning::Is(binding.clone()));
        }
        flow.later = flow.now.clone();
        flow
    }

    pub fn is_tracked(&self, name: &str) -> bool {
        self.tracked.contains(name)
    }

    /// Whether the scope has a variable of that name.
    pub fn is_variable(&self, name: &str) -> bool {
        self.variables.contains(name)
    }

    /// Whether an import also assigns a variable of that name.
    pub fn has_variable(&self, name: &str) -> bool {
        self.imports.values().flatten().any(|(given, meaning)| given == name && *meaning == Meaning::Own)
    }

    /// What a name can stand for here, or inside a function that is defined here.
    pub fn meanings(&self, name: &str, later: bool) -> Vec<Meaning<T>> {
        self.find(if later { &self.later } else { &self.now }, name)
    }

    /// What a name can stand for where a definition is.
    pub fn at(&self, name: &str, definition: &str) -> Option<Vec<Meaning<T>>> {
        if !self.tracked.contains(name) {
            return None;
        }
        self.places.borrow().get(definition).map(|state| self.find(state, name))
    }

    /// Whether a name can have no meaning at the end.
    pub fn is_unsure(&self, name: &str) -> bool {
        self.find(&self.end, name).contains(&Meaning::Unbound)
    }

    /// The names that a statement gives a meaning other than a variable.
    pub fn given(&self, stmt: &Stmt) -> Vec<(String, T)> {
        match &stmt.kind {
            StmtKind::Import(_) | StmtKind::ImportFrom { .. } => {
                let found = self.imports.get(&key(stmt.pos)).into_iter().flatten();
                found.filter_map(|(name, meaning)| if let Meaning::Is(it) = meaning { Some((name.clone(), it.clone())) } else { None }).collect()
            }
            StmtKind::FunctionDef(FunctionDef { name, .. }) | StmtKind::ClassDef(ClassDef { name, .. }) => {
                self.definitions.get(name).cloned().into_iter().collect()
            }
            _ => Vec::new(),
        }
    }

    /// What the names stand for at the end.
    pub fn at_end(&self) -> impl Iterator<Item = (&String, Vec<Meaning<T>>)> {
        self.tracked.iter().map(|name| (name, self.find(&self.end, name)))
    }

    fn find(&self, state: &State<T>, name: &str) -> Vec<Meaning<T>> {
        let mut found = state.names.get(name).cloned().unwrap_or_else(|| vec![Meaning::Unbound]);
        if self.shared.contains(name) && !found.contains(&Meaning::Own) {
            found.push(Meaning::Own);
        }
        found
    }

    /// Goes to a statement. `index` is its number if it is directly in the scope.
    pub fn enter(&mut self, stmt: &Stmt, index: Option<usize>) -> After<T> {
        if self.tracked.is_empty() || self.in_class {
            return After(None);
        }
        if let Some(later) = index.and_then(|index| self.all_later.get(index)) {
            self.later = later.clone();
        }
        let outer = self.later.clone();
        if let StmtKind::FunctionDef(FunctionDef { name, .. }) | StmtKind::ClassDef(ClassDef { name, .. }) = &stmt.kind {
            if let Some(later) = self.later_of.get(name) {
                self.later = later.clone();
            }
        }
        let (mut blocks, after) = self.step(stmt, self.now.clone(), &mut State::dead());
        blocks.reverse();
        self.blocks = blocks;
        After(Some((after, outer)))
    }

    /// Goes to the end of the statement.
    pub fn leave(&mut self, after: After<T>) {
        if let Some(after) = after.0 {
            (self.now, self.later) = after;
        }
    }

    /// Goes to the expressions that belong to the next block.
    pub fn next_block(&mut self) {
        if let Some(state) = self.blocks.last() {
            self.now = state.clone();
        }
    }

    pub fn enter_block(&mut self) -> Outer<T> {
        if !self.in_class {
            self.next_block();
            self.blocks.pop();
        }
        Outer(std::mem::take(&mut self.blocks))
    }

    pub fn leave_block(&mut self, outer: Outer<T>) {
        self.blocks = outer.0;
    }

    /// Follows the statements of a block. Adds everything that holds between them to `seen`.
    fn walk(&self, body: &[Stmt], mut state: State<T>, seen: &mut State<T>) -> State<T> {
        seen.merge(&state);
        for stmt in body {
            state = self.step(stmt, state, seen).1;
            seen.merge(&state);
        }
        state
    }

    fn bind_own(&self, state: &mut State<T>, names: HashSet<String>) {
        names.iter().filter(|name| self.tracked.contains(*name)).for_each(|name| state.bind(name, Meaning::Own));
    }

    /// What holds at the start of each block in a statement, and after the statement.
    fn step(&self, stmt: &Stmt, before: State<T>, seen: &mut State<T>) -> (Vec<State<T>>, State<T>) {
        let mut targets = HashSet::new();
        match &stmt.kind {
            StmtKind::Import(_) | StmtKind::ImportFrom { .. } => {
                let mut state = before;
                for (name, meaning) in self.imports.get(&key(stmt.pos)).into_iter().flatten() {
                    if self.tracked.contains(name) {
                        state.bind(name, meaning.clone());
                    }
                }
                (Vec::new(), state)
            }
            StmtKind::FunctionDef(FunctionDef { name, .. }) | StmtKind::ClassDef(ClassDef { name, .. }) => {
                let mut state = before;
                if self.start.is_none() {
                    self.places.borrow_mut().insert(name.clone(), state.clone());
                }
                if let Some((visible, meaning)) = self.definitions.get(name) {
                    match self.places.borrow().get(name) {
                        Some(place) if self.start.as_ref() == Some(name) => {
                            state.clone_from(place);
                            state.dead = false;
                        }
                        _ => {}
                    }
                    state.bind(visible, Meaning::Is(meaning.clone()));
                } else {
                    self.bind_own(&mut state, HashSet::from([name.clone()]));
                }
                (Vec::new(), state)
            }
            StmtKind::Delete(names) => {
                let mut state = before;
                names.iter().for_each(|name| target_names(name, &mut targets));
                targets.iter().filter(|name| self.tracked.contains(*name)).for_each(|name| state.bind(name, Meaning::Unbound));
                (Vec::new(), state)
            }
            StmtKind::Return(_) | StmtKind::Raise { .. } | StmtKind::Break | StmtKind::Continue => {
                (Vec::new(), State { dead: true, ..before })
            }
            StmtKind::If { body, else_body, .. } => {
                let mut after = self.walk(body, before.clone(), seen);
                after.merge(&self.walk(else_body, before.clone(), seen));
                (vec![before.clone(), before], after)
            }
            StmtKind::While { body, else_body, .. } | StmtKind::For { body, else_body, .. } => {
                if let StmtKind::For { target, .. } = &stmt.kind {
                    target_names(target, &mut targets);
                }
                let mut start = before.clone();
                self.bind_own(&mut start, targets.clone());
                // The body can run again, and can end anywhere.
                let mut all = before;
                self.walk(body, start, &mut all);
                let mut start = all.clone();
                self.bind_own(&mut start, targets);
                self.walk(body, start.clone(), &mut all);
                let mut after = self.walk(else_body, all.clone(), seen);
                after.merge(&all);
                seen.merge(&all);
                (vec![start, all], after)
            }
            StmtKind::With { target, body, .. } => {
                target.iter().for_each(|target| target_names(target, &mut targets));
                let mut start = before;
                self.bind_own(&mut start, targets);
                let mut all = State::dead();
                let mut after = self.walk(body, start.clone(), &mut all);
                if !only_imports(body) {
                    // The manager can stop an exception.
                    after.merge(&all);
                }
                seen.merge(&all);
                (vec![start], after)
            }
            StmtKind::Try { body, handlers, else_body, finally_body } => {
                let mut all = State::dead();
                let end = self.walk(body, before.clone(), &mut all);
                let mut blocks = vec![before];
                let mut after = self.walk(else_body, end.clone(), &mut all);
                // A module that does not exist is an error of the compiler, so imports
                // alone never lead to a handler.
                let can_fail = !only_imports(body);
                let caught = if can_fail { all.clone() } else { end.clone() };
                let mut unused = State::dead();
                for handler in handlers {
                    let done = self.walk(&handler.body, caught.clone(), if can_fail { &mut all } else { &mut unused });
                    if can_fail {
                        after.merge(&done);
                    }
                    blocks.push(caught.clone());
                }
                blocks.push(end.clone());
                let last = if can_fail || !only_imports(else_body) { all.clone() } else { after.clone() };
                let after = self.walk(finally_body, after, &mut all);
                blocks.push(last);
                seen.merge(&all);
                (blocks, after)
            }
            _ => {
                let mut state = before;
                assigned_names(std::slice::from_ref(stmt), &mut targets);
                self.bind_own(&mut state, targets);
                (Vec::new(), state)
            }
        }
    }
}

/// Collects the names of the functions and classes in a block.
fn definitions_in<'a>(body: &'a [Stmt], out: &mut Vec<&'a String>) {
    for stmt in body {
        if let StmtKind::FunctionDef(FunctionDef { name, .. }) | StmtKind::ClassDef(ClassDef { name, .. }) = &stmt.kind {
            out.push(name);
        }
        stmt.parts().1.into_iter().for_each(|block| definitions_in(block, out));
    }
}

fn only_imports(body: &[Stmt]) -> bool {
    body.iter().all(|stmt| matches!(stmt.kind, StmtKind::Import(_) | StmtKind::ImportFrom { .. } | StmtKind::Pass))
}

/// Whether a statement can call functions that are defined before it.
fn can_call(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Import(_) | StmtKind::ImportFrom { .. } | StmtKind::Pass | StmtKind::Global(_) | StmtKind::Nonlocal(_) | StmtKind::Declare { .. } => false,
        StmtKind::Expr(value) | StmtKind::Assign { value, .. } => !is_plain(value),
        StmtKind::FunctionDef(def) => !def.decorators.is_empty() || def.params.iter().any(|param| param.default.as_ref().is_some_and(|e| !is_plain(e))),
        StmtKind::ClassDef(def) => !def.decorators.is_empty() || !def.bases.is_empty() || def.body.iter().any(can_call),
        _ => true,
    }
}

/// Whether an expression always gives the same and calls nothing.
pub fn is_plain(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Integer(_) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Bool(_) | ExprKind::None | ExprKind::Name(_) => true,
        ExprKind::Lambda(def) => def.params.iter().all(|param| param.default.is_none()),
        _ => false,
    }
}
