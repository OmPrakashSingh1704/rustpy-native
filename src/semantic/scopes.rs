//! Works out which variables nested functions and lambdas use of the functions
//! around them, before any types are known.
//!
//! A function value carries its captured variables along. A variable that
//! certainly has its final value when the first function that uses it is
//! created is captured by value. All others live in a cell on the heap that the
//! functions share.
//!
//! A nested function that is only ever defined once is not captured by others.
//! They create it anew from what it captures, which they then capture as well.
//! Otherwise, a nested function that calls itself would refer to itself in a
//! circle, and never be freed.

use super::*;

/// A variable that a function uses of a function around it.
#[derive(Clone, Debug)]
pub(super) struct Capture {
    /// The name in the source.
    pub visible: String,
    /// The name in the function that has the variable. They only differ for
    /// variables of comprehensions.
    pub name: String,
    /// The function that has the variable; empty for the module.
    pub owner: String,
    pub cell: bool,
    /// Not a variable, but the default of a parameter. It is evaluated when the
    /// function value is created. The variable `name` only stands for its type.
    pub default: bool,
}

impl Capture {
    /// What the variable is called in functions that capture it.
    pub fn hidden(&self) -> String {
        format!("{}@{}", self.name, self.owner)
    }

    /// What the variable is called in `function`.
    pub fn name_in(&self, function: &str) -> String {
        if self.owner == function { self.name.clone() } else { self.hidden() }
    }
}

/// The name under which a nested or decorated function is known.
pub(super) fn nested_key(name: &str, pos: Pos) -> String {
    format!("{name}@{}:{}", pos.line, pos.col)
}

/// The name for the default of a parameter of a nested function.
pub(super) fn default_capture(function: &str, param: &str) -> String {
    format!("{param}@{function}")
}

/// The part of a function's name that is in the source.
pub(super) fn label(key: &str) -> &str {
    key.split(['@', MODULE_MARK]).next().unwrap()
}

/// The suffix for the variables of one clause of a comprehension.
pub(super) fn clause_scope(pos: Pos, clause: usize) -> String {
    format!("@{}:{}:{clause}", pos.line, pos.col)
}

/// Collects the functions defined in a block, but not those inside them.
pub(super) fn definitions<'a>(body: &'a [ast::Stmt], out: &mut Vec<(&'a ast::FunctionDef, Pos)>) {
    for stmt in body {
        if let ast::StmtKind::FunctionDef(def) = &stmt.kind {
            out.push((def, stmt.pos));
        }
        stmt.parts().1.into_iter().for_each(|block| definitions(block, out));
    }
}

/// Collects the names in `nonlocal` statements. With `nested`, also those of
/// functions inside.
pub(super) fn nonlocal_names(body: &[ast::Stmt], nested: bool, out: &mut HashSet<String>) {
    for stmt in body {
        match &stmt.kind {
            ast::StmtKind::Nonlocal(names) => out.extend(names.iter().cloned()),
            ast::StmtKind::FunctionDef(def) if nested => nonlocal_names(&def.body, true, out),
            _ => {}
        }
        stmt.parts().1.into_iter().for_each(|block| nonlocal_names(block, nested, out));
    }
}

/// A function that is being walked. The first frame is the module.
struct Frame {
    key: String,
    locals: HashSet<String>,
    globals: HashSet<String>,
    /// Functions that are defined once, by name.
    fixed: HashMap<String, String>,
    /// The variables of enclosing comprehensions, like [`Context::scopes`].
    scopes: Vec<(String, String)>,
    /// The index of the current statement of the body.
    statement: isize,
}

/// What is remembered about a function after walking it.
#[derive(Default)]
struct Facts {
    parent: String,
    /// The statement of the parent that contains the function.
    statement: isize,
    captures: Vec<Capture>,
    /// Functions of enclosing functions that this one refers to, by name.
    functions: HashMap<String, String>,
    /// The index of the last statement of the body that assigns a variable, or
    /// in which it is assigned. For parameters, at least -1.
    last: HashMap<String, isize>,
    /// Variables that certainly have a value after that statement.
    definite: HashSet<String>,
}

struct Scanner<'a, 'b> {
    functions: &'b mut HashMap<String, Source<'a>>,
    frames: Vec<Frame>,
    facts: HashMap<String, Facts>,
    /// The functions in the order they were found.
    order: Vec<String>,
    /// Variables assigned through `nonlocal`, by function and name.
    reassigned: HashSet<(String, String)>,
}

enum Binding {
    Variable { name: String, owner: usize },
    Function { key: String, owner: usize },
}

/// Adds all nested functions and lambdas to `functions` and completes what is
/// known about scopes. Returns the variables of the module that need cells.
pub(super) fn scan<'a>(module: &'a ast::Module, functions: &mut HashMap<String, Source<'a>>) -> Result<HashSet<String>> {
    let root = Frame {
        key: String::new(),
        locals: HashSet::new(),
        globals: HashSet::new(),
        fixed: HashMap::new(),
        scopes: Vec::new(),
        statement: 0,
    };
    let mut scanner =
        Scanner { functions, frames: vec![root], facts: HashMap::new(), order: Vec::new(), reassigned: HashSet::new() };
    for stmt in &module.body {
        match &stmt.kind {
            ast::StmtKind::FunctionDef(def) if def.decorators.is_empty() => {
                scanner.function(def, def.name.clone(), stmt.pos)?;
            }
            ast::StmtKind::ClassDef(class) => scanner.class(class)?,
            _ => scanner.statement(stmt)?,
        }
    }
    Ok(scanner.finish())
}

impl<'a> Scanner<'a, '_> {
    fn class(&mut self, class: &'a ast::ClassDef) -> Result<()> {
        class.decorators.iter().try_for_each(|expr| self.expr(expr))?;
        for item in &class.body {
            match &item.kind {
                ast::StmtKind::FunctionDef(def) => {
                    let (key, _, others) = classes::method_parts(&class.name, def)?;
                    others.iter().try_for_each(|expr| self.expr(expr))?;
                    let key = if others.is_empty() { key } else { nested_key(&def.name, item.pos) };
                    self.function(def, key, item.pos)?;
                }
                ast::StmtKind::ClassDef(inner) => self.class(inner)?,
                _ => self.statement(item)?,
            }
        }
        Ok(())
    }

    fn function(&mut self, def: &'a ast::FunctionDef, key: String, pos: Pos) -> Result<()> {
        let defaults = || def.params.iter().filter_map(|param| Some((param, param.default.as_ref()?)));
        defaults().try_for_each(|(_, default)| self.expr(default))?;
        let mut captures = Vec::new();
        if key.contains('@') {
            // The defaults of other functions are module variables.
            for (param, _) in defaults().filter(|(_, default)| !calls::is_constant(default)) {
                let (name, owner) = (default_capture(&key, &param.name), self.frames.last().unwrap().key.clone());
                captures.push(Capture { visible: String::new(), name, owner, cell: false, default: true });
            }
        }
        if !self.functions.contains_key(&key) {
            self.functions.insert(key.clone(), Source::new(def, pos)?);
        }
        let outer = self.frames.last().unwrap();
        let (parent, statement) = (outer.key.clone(), outer.statement);
        let source = &self.functions[&key];

        let mut defs = Vec::new();
        definitions(&def.body, &mut defs);
        let (mut assigned, mut rebound) = (HashSet::new(), HashSet::new());
        assigned_names(&def.body, &mut assigned);
        nonlocal_names(&def.body, true, &mut rebound);
        let is_fixed = |(def, _): &&(&ast::FunctionDef, Pos)| {
            let name = &def.name;
            def.decorators.is_empty()
                && def.params.iter().all(|param| param.default.as_ref().map_or(true, calls::is_constant))
                && source.locals.contains(name)
                && !source.def.params.iter().any(|param| param.name == *name)
                && !assigned.contains(name)
                && !rebound.contains(name)
                && defs.iter().filter(|(other, _)| other.name == *name).count() == 1
        };
        let fixed = defs.iter().filter(is_fixed).map(|(def, pos)| (def.name.clone(), nested_key(&def.name, *pos))).collect();

        let mut last: HashMap<String, isize> = def.params.iter().map(|param| (param.name.clone(), -1)).collect();
        let mut definite: HashSet<String> = last.keys().cloned().collect();
        for (i, stmt) in def.body.iter().enumerate() {
            let mut names = HashSet::new();
            assigned_names(std::slice::from_ref(stmt), &mut names);
            let mut inner = Vec::new();
            definitions(std::slice::from_ref(stmt), &mut inner);
            names.extend(inner.iter().map(|(def, _)| def.name.clone()));
            let (exprs, blocks) = stmt.parts();
            // A `:=` may be in a part that is not evaluated.
            let mut uncertain = HashSet::new();
            exprs.into_iter().for_each(|expr| named_names(expr, &mut uncertain));
            for name in names {
                last.insert(name.clone(), i as isize);
                if blocks.is_empty() && !uncertain.contains(&name) {
                    definite.insert(name);
                }
            }
        }
        let mut deleted = HashSet::new();
        deleted_names(&def.body, &mut deleted);
        definite.retain(|name| !deleted.contains(name));

        let nonlocals = source.nonlocals.clone();
        let frame = Frame {
            key: key.clone(),
            locals: source.locals.clone(),
            globals: source.globals.clone(),
            fixed,
            scopes: Vec::new(),
            statement: 0,
        };
        self.facts.insert(key.clone(), Facts { parent, statement, last, definite, captures, ..Facts::default() });
        self.order.push(key);
        self.frames.push(frame);
        for name in nonlocals {
            let Some(Binding::Variable { name, owner }) = self.name(&name) else {
                return err(pos, format!("no variable '{name}' for 'nonlocal' in the functions around this one"));
            };
            self.reassigned.insert((self.frames[owner].key.clone(), name));
        }
        for (i, stmt) in def.body.iter().enumerate() {
            self.frames.last_mut().unwrap().statement = i as isize;
            self.statement(stmt)?;
        }
        self.frames.pop();
        Ok(())
    }

    fn statement(&mut self, stmt: &'a ast::Stmt) -> Result<()> {
        match &stmt.kind {
            ast::StmtKind::FunctionDef(def) => {
                def.decorators.iter().try_for_each(|expr| self.expr(expr))?;
                self.function(def, nested_key(&def.name, stmt.pos), stmt.pos)?;
            }
            ast::StmtKind::Unpack { target, .. } | ast::StmtKind::For { target, .. } => self.target(target)?,
            _ => {}
        }
        if let ast::StmtKind::With { target: Some(target), .. } = &stmt.kind {
            self.target(target)?;
        }
        if let ast::StmtKind::Try { body, handlers, else_body, finally_body } = &stmt.kind {
            body.iter().try_for_each(|stmt| self.statement(stmt))?;
            for handler in handlers {
                handler.classes.iter().flatten().try_for_each(|class| self.expr(class))?;
                let outer = self.frames.last().unwrap().scopes.len();
                if let Some(name) = &handler.name {
                    let hidden = exceptions::hidden_name(name, handler.pos);
                    self.frames.last_mut().unwrap().scopes.push((name.clone(), hidden));
                }
                handler.body.iter().try_for_each(|stmt| self.statement(stmt))?;
                self.frames.last_mut().unwrap().scopes.truncate(outer);
            }
            return else_body.iter().chain(finally_body).try_for_each(|stmt| self.statement(stmt));
        }
        let (exprs, blocks) = stmt.parts();
        exprs.into_iter().try_for_each(|expr| self.expr(expr))?;
        blocks.into_iter().flatten().try_for_each(|stmt| self.statement(stmt))
    }

    fn target(&mut self, target: &'a ast::Expr) -> Result<()> {
        match &target.kind {
            ast::ExprKind::Name(_) => Ok(()),
            ast::ExprKind::Starred(target) => self.target(target),
            ast::ExprKind::Tuple(targets) | ast::ExprKind::Chain(targets) => targets.iter().try_for_each(|target| self.target(target)),
            _ => self.expr(target),
        }
    }

    fn expr(&mut self, expr: &'a ast::Expr) -> Result<()> {
        match &expr.kind {
            ast::ExprKind::Name(name) | ast::ExprKind::Named { name, .. } => {
                self.name(name);
            }
            ast::ExprKind::Call { function, .. } => {
                self.name(function);
            }
            ast::ExprKind::Lambda(def) => return self.function(def, nested_key(&def.name, expr.pos), expr.pos),
            ast::ExprKind::Generator { element, clauses } => return self.comprehension(expr.pos, element, None, clauses),
            ast::ExprKind::Comprehension { element, value, clauses } => {
                return self.comprehension(expr.pos, element, value.as_deref(), clauses);
            }
            _ => {}
        }
        expr.children().into_iter().try_for_each(|child| self.expr(child))
    }

    fn comprehension(
        &mut self,
        pos: Pos,
        element: &'a ast::Expr,
        value: Option<&'a ast::Expr>,
        clauses: &'a [ast::Clause],
    ) -> Result<()> {
        // In the order of `Analyzer::comprehension`.
        let outer = self.frames.last().unwrap().scopes.len();
        for (i, clause) in clauses.iter().enumerate() {
            self.expr(&clause.iterable)?;
            let scope = clause_scope(pos, i);
            let mut names = HashSet::new();
            target_names(&clause.target, &mut names);
            let hidden = names.into_iter().map(|name| (name.clone(), format!("{name}{scope}")));
            self.frames.last_mut().unwrap().scopes.extend(hidden);
            clause.conditions.iter().try_for_each(|condition| self.expr(condition))?;
        }
        self.expr(element)?;
        value.into_iter().try_for_each(|value| self.expr(value))?;
        self.frames.last_mut().unwrap().scopes.truncate(outer);
        Ok(())
    }

    /// Notes the use of a name. Returns what it refers to if that belongs to a
    /// function around the current one, or to a comprehension there.
    fn name(&mut self, name: &str) -> Option<Binding> {
        let (current, outer) = self.frames.split_last().unwrap();
        let is_own = current.scopes.iter().any(|(visible, _)| visible == name) || current.locals.contains(name);
        if is_own || current.globals.contains(name) {
            return None;
        }
        let mut found = None;
        for (owner, frame) in outer.iter().enumerate().rev() {
            if let Some((_, hidden)) = frame.scopes.iter().rev().find(|(visible, _)| visible == name) {
                found = Some(Binding::Variable { name: hidden.clone(), owner });
            } else if let Some(key) = frame.fixed.get(name) {
                found = Some(Binding::Function { key: key.clone(), owner });
            } else if frame.locals.contains(name) {
                found = Some(Binding::Variable { name: name.to_string(), owner });
            }
            if found.is_some() || frame.globals.contains(name) {
                break;
            }
        }
        match &found {
            Some(Binding::Variable { name: variable, owner }) => {
                let capture = Capture {
                    visible: name.to_string(),
                    name: variable.clone(),
                    owner: self.frames[*owner].key.clone(),
                    cell: false,
                    default: false,
                };
                for frame in &self.frames[owner + 1..] {
                    add(&mut self.facts.get_mut(&frame.key).unwrap().captures, &capture);
                }
            }
            Some(Binding::Function { key, owner }) => {
                for frame in &self.frames[owner + 1..] {
                    self.facts.get_mut(&frame.key).unwrap().functions.insert(name.to_string(), key.clone());
                }
            }
            None => {}
        }
        found
    }

    /// Passes captures on to the functions that need them to create others.
    fn finish(mut self) -> HashSet<String> {
        loop {
            let mut changed = false;
            for key in &self.order {
                let facts = &self.facts[key];
                let mut missing: Vec<(String, Capture)> = Vec::new();
                for other in facts.functions.values() {
                    let needed = self.facts[other].captures.iter().filter(|c| c.owner != *key);
                    missing.extend(needed.map(|c| (key.clone(), c.clone())));
                }
                if !facts.parent.is_empty() {
                    let needed = facts.captures.iter().filter(|c| c.owner != facts.parent);
                    missing.extend(needed.map(|c| (facts.parent.clone(), c.clone())));
                }
                for (function, mut capture) in missing {
                    // The function itself may use the name for something else.
                    let known = &mut self.facts.get_mut(&function).unwrap().captures;
                    if !known.iter().any(|c| (&c.name, &c.owner) == (&capture.name, &capture.owner)) {
                        capture.visible.clear();
                        known.push(capture);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        // The first statement of the owner after which a variable may be used
        // by another function.
        let mut first: HashMap<(String, String), isize> = HashMap::new();
        for key in &self.order {
            for capture in self.facts[key].captures.iter().filter(|c| !c.default) {
                let mut child = &self.facts[key];
                while child.parent != capture.owner {
                    child = &self.facts[&child.parent];
                }
                let at = first.entry((capture.owner.clone(), capture.name.clone())).or_insert(isize::MAX);
                *at = child.statement.min(*at);
            }
        }
        let is_cell = |(owner, name): &(String, String)| {
            let is_final = self.facts.get(owner).is_some_and(|facts| {
                let last = facts.last.get(name);
                facts.definite.contains(name) && last.is_some_and(|at| *at < first[&(owner.clone(), name.clone())])
            });
            !is_final || self.reassigned.contains(&(owner.clone(), name.clone()))
        };
        let mut module_cells = HashSet::new();
        for variable in first.keys().filter(|variable| is_cell(variable)) {
            match self.functions.get_mut(&variable.0) {
                Some(source) => source.cells.insert(variable.1.clone()),
                None => module_cells.insert(variable.1.clone()),
            };
        }
        for key in &self.order {
            let facts = &self.facts[key];
            let mut captures = facts.captures.clone();
            for capture in captures.iter_mut().filter(|c| !c.default) {
                capture.cell = is_cell(&(capture.owner.clone(), capture.name.clone()));
            }
            let source = self.functions.get_mut(key).unwrap();
            source.parent = facts.parent.clone();
            source.captures = captures;
            source.outer = facts.functions.clone();
        }
        module_cells
    }
}

fn add(captures: &mut Vec<Capture>, new: &Capture) {
    match captures.iter_mut().find(|c| (&c.name, &c.owner) == (&new.name, &new.owner)) {
        Some(known) => known.visible = new.visible.clone(),
        None => captures.push(new.clone()),
    }
}
