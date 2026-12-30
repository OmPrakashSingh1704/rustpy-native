//! Named tuples: `Point = namedtuple("Point", "x y")`, and classes that derive
//! from `NamedTuple`.
//!
//! The fields of a class must be known at compile time. So the loader replaces
//! such a statement by the definition of an ordinary class, whose method
//! [`TUPLE`] returns the fields as a tuple. By this method, the type checker
//! knows that it can use an object as a tuple.

use crate::error::{err, Pos, Result};
use crate::lexer;
use crate::parser::{self, ast::*};
use std::collections::HashSet;

/// The method that returns all fields. No program can contain its name.
pub const TUPLE: &str = "@tuple";

/// Methods that raise an error, for fields without a hash or an order.
pub const UNHASHABLE: &str = "@unhashable";
pub const UNORDERED: &str = "@unordered";

/// Ends the name of a class that another one derives its fields from.
pub const BASE_MARK: &str = "!base";

const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or",
    "pass", "raise", "return", "try", "while", "with", "yield",
];

struct Field {
    name: String,
    annotation: Option<Annotation>,
    default: Option<Expr>,
}

/// What a module calls `namedtuple` and `NamedTuple`.
#[derive(Default)]
struct Names {
    functions: HashSet<String>,
    classes: HashSet<String>,
}

impl Names {
    fn of(body: &[Stmt]) -> Names {
        let mut names = Names::default();
        for stmt in body {
            match &stmt.kind {
                StmtKind::Import(list) => {
                    for item in list {
                        let module = item.alias.as_ref().unwrap_or(&item.name);
                        match item.name.as_str() {
                            "collections" => names.functions.insert(format!("{module}.namedtuple")),
                            "typing" => names.classes.insert(format!("{module}.NamedTuple")),
                            _ => false,
                        };
                    }
                }
                StmtKind::ImportFrom { level: 0, module, names: list } => {
                    for item in list {
                        let name = item.alias.as_ref().unwrap_or(&item.name).clone();
                        match (module.as_str(), item.name.as_str()) {
                            ("collections", "namedtuple") => names.functions.insert(name),
                            ("collections", "*") => names.functions.insert("namedtuple".into()),
                            ("typing", "NamedTuple") => names.classes.insert(name),
                            ("typing", "*") => names.classes.insert("NamedTuple".into()),
                            _ => false,
                        };
                    }
                }
                _ => {}
            }
        }
        names
    }

    /// The arguments if this is a call of `namedtuple`.
    #[allow(clippy::type_complexity)]
    fn call<'e>(&self, expr: &'e Expr) -> Option<(&'e [Expr], &'e [(String, Expr)])> {
        let (name, args, keywords) = match &expr.kind {
            ExprKind::Call { function, args, keywords } => (function.clone(), args, keywords),
            ExprKind::MethodCall { object, method, args, keywords } => (format!("{}.{method}", object.dotted()?), args, keywords),
            _ => return None,
        };
        self.functions.contains(&name).then_some((args, keywords))
    }
}

/// Reports a use of `namedtuple` that [`expand`] did not replace.
pub fn check(name: &str, pos: Pos) -> Result<()> {
    if name != "namedtuple¦collections" || pos.in_library() {
        return Ok(());
    }
    err(pos, "namedtuple() only works as in 'Name = namedtuple(\"Name\", \"field field\")' at the top level, and as the base of a class")
}

/// Annotations without a value only mean something in named tuples.
fn forget_annotations(body: &mut [Stmt]) {
    for stmt in body {
        match &mut stmt.kind {
            StmtKind::Declare { .. } => stmt.kind = StmtKind::Pass,
            StmtKind::ClassDef(def) => forget_annotations(&mut def.body),
            _ => {}
        }
    }
}

/// Replaces the definitions of named tuples at the top level of a module.
pub fn expand(body: &mut Vec<Stmt>) -> Result<()> {
    let names = Names::of(body);
    let mut index = 0;
    while index < body.len() {
        let pos = body[index].pos;
        let mut before = None;
        match &mut body[index].kind {
            StmtKind::Assign { name, value, .. } => {
                if let Some((args, keywords)) = names.call(value) {
                    let (title, fields) = fields_of_call(args, keywords, value.pos)?;
                    body[index].kind = StmtKind::ClassDef(class(name.clone(), Some(title), fields, pos)?);
                }
            }
            StmtKind::ClassDef(def) => {
                let hidden = format!("{}{BASE_MARK}", def.name);
                if let Some(call) = def.made_base.take() {
                    let Some((args, keywords)) = names.call(&call) else {
                        return err(call.pos, "expected the name of a base class, or a call of namedtuple()");
                    };
                    let (_, fields) = fields_of_call(args, keywords, call.pos)?;
                    before = Some(class(hidden.clone(), None, fields, pos)?);
                    let base = def.bases.iter_mut().find(|(name, _)| name.is_empty()).expect("the place of the call");
                    base.0 = hidden;
                } else if let Some(at) = def.bases.iter().position(|(name, _)| names.classes.contains(name)) {
                    if def.bases.len() > 1 {
                        return err(def.bases[1 - at.min(1)].1, "a class that derives from NamedTuple cannot have other base classes");
                    }
                    def.bases[at].0 = hidden.clone();
                    let fields = fields_of_class(&mut def.body, pos)?;
                    before = Some(class(hidden, None, fields, pos)?);
                }
            }
            _ => {}
        }
        if let Some(def) = before {
            body.insert(index, Stmt { kind: StmtKind::ClassDef(def), pos });
            index += 1;
        }
        index += 1;
    }
    forget_annotations(body);
    Ok(())
}

fn fields_of_call(args: &[Expr], keywords: &[(String, Expr)], pos: Pos) -> Result<(String, Vec<Field>)> {
    let named = |name: &str| keywords.iter().find(|(keyword, _)| keyword == name).map(|(_, value)| value);
    if let Some((name, value)) = keywords.iter().find(|(name, _)| !["typename", "field_names", "rename", "defaults", "module"].contains(&name.as_str())) {
        return err(value.pos, format!("namedtuple() has no argument '{name}'"));
    }
    let (Some(title), Some(list), true) = (args.first().or(named("typename")), args.get(1).or(named("field_names")), args.len() <= 2) else {
        return err(pos, "namedtuple() takes the name of the class and the names of its fields");
    };
    let ExprKind::Str(title) = &title.kind else { return err(title.pos, "the name of a namedtuple must be written as a string") };
    let written = "the names of the fields must be written as strings, because they must be known at compile time";
    let mut found: Vec<String> = match &list.kind {
        ExprKind::Str(text) => text.replace(',', " ").split_whitespace().map(String::from).collect(),
        ExprKind::List(items) | ExprKind::Tuple(items) => {
            let text = |item: &Expr| if let ExprKind::Str(text) = &item.kind { Ok(text.clone()) } else { err(item.pos, written) };
            items.iter().map(text).collect::<Result<_>>()?
        }
        _ => return err(list.pos, written),
    };
    let rename = match named("rename").map(|value| &value.kind) {
        None | Some(ExprKind::Bool(false)) => false,
        Some(ExprKind::Bool(true)) => true,
        Some(_) => return err(pos, "'rename' must be True or False here"),
    };
    let mut seen = HashSet::new();
    for (i, name) in found.iter_mut().enumerate() {
        let is_name = name.chars().enumerate().all(|(i, c)| c == '_' || c.is_alphabetic() || i > 0 && c.is_alphanumeric());
        let problem = if name.is_empty() || !is_name {
            Some("Type names and field names must be valid identifiers")
        } else if KEYWORDS.contains(&name.as_str()) {
            Some("Type names and field names cannot be a keyword")
        } else if name.starts_with('_') {
            Some("Field names cannot start with an underscore")
        } else if seen.contains(name) {
            Some("Encountered duplicate field name")
        } else {
            None
        };
        match problem {
            Some(_) if rename => *name = format!("_{i}"),
            Some(problem) => return err(list.pos, format!("{problem}: '{name}'")),
            None => {}
        }
        seen.insert(name.clone());
    }
    let defaults = match named("defaults").map(|value| (&value.kind, value.pos)) {
        None | Some((ExprKind::None, _)) => Vec::new(),
        Some((ExprKind::List(items) | ExprKind::Tuple(items), pos)) => {
            if items.len() > found.len() {
                return err(pos, "Got more default values than field names");
            }
            items.clone()
        }
        Some((_, pos)) => return err(pos, "the defaults of a namedtuple must be written as a tuple or list"),
    };
    let first = found.len() - defaults.len();
    let mut defaults = defaults.into_iter();
    let field = |(i, name)| Field { name, annotation: None, default: if i < first { None } else { defaults.next() } };
    Ok((title.clone(), found.into_iter().enumerate().map(field).collect()))
}

/// Takes the fields out of the body of a class.
fn fields_of_class(body: &mut Vec<Stmt>, pos: Pos) -> Result<Vec<Field>> {
    let mut fields: Vec<Field> = Vec::new();
    let mut rest = Vec::new();
    for stmt in std::mem::take(body) {
        let (name, annotation, default) = match stmt.kind {
            StmtKind::Declare { name, annotation } => (name, annotation, None),
            StmtKind::Assign { name, annotation: Some(annotation), value } => (name, annotation, Some(value)),
            _ => {
                rest.push(stmt);
                continue;
            }
        };
        if name.starts_with('_') {
            return err(stmt.pos, format!("Field names cannot start with an underscore: '{name}'"));
        }
        if default.is_none() && fields.last().is_some_and(|field| field.default.is_some()) {
            return err(stmt.pos, format!("Non-default namedtuple field {name} cannot follow default fields"));
        }
        fields.push(Field { name, annotation: Some(annotation), default });
    }
    if rest.is_empty() {
        rest.push(Stmt { kind: StmtKind::Pass, pos });
    }
    *body = rest;
    Ok(fields)
}

/// The class for a named tuple. `title` is the name that `repr` shows if it is
/// not the one of the class.
fn class(name: String, title: Option<String>, fields: Vec<Field>, pos: Pos) -> Result<ClassDef> {
    let list = |form: &dyn Fn(&str) -> String| fields.iter().map(|field| form(&field.name)).collect::<Vec<_>>().join(", ");
    let tuple = |items: String| if fields.len() == 1 { format!("({items},)") } else { format!("({items})") };
    let values = tuple(list(&|name| format!("self.{name}")));
    let mut text = format!("class C:\n    _fields = {}\n", tuple(list(&|name| format!("'{name}'"))));
    text += &format!("    def __init__(self, {}):\n        pass\n", list(&|name| name.into()));
    for field in &fields {
        text += &format!("        self.{0} = {0}\n", field.name);
    }
    text += &format!("    def tuple_(self):\n        return {values}\n");
    text += &format!("    def __len__(self):\n        return {}\n", fields.len());
    for operator in ["eq", "lt", "le", "gt", "ge"] {
        let symbol = match operator {
            "eq" => "==",
            "lt" => "<",
            "le" => "<=",
            "gt" => ">",
            _ => ">=",
        };
        let other = tuple(list(&|name| format!("other.{name}")));
        text += &format!("    def __{operator}__(self, other):\n        return {values} {symbol} {other}\n");
    }
    text += &format!("    def __hash__(self):\n        return hash({values})\n");
    text += "    def unhashable_(self):\n        raise TypeError('unhashable type in a named tuple')\n";
    text += "    def unordered_(self, other):\n        raise TypeError('the fields of these named tuples have no order')\n";
    let title = match title {
        Some(title) if title != name => title,
        _ => "{type(self).__name__}".into(),
    };
    text += &format!("    def __repr__(self):\n        return f\"{title}({})\"\n", list(&|name| format!("{name}={{self.{name}!r}}")));
    if !fields.is_empty() {
        text += &format!("    def _asdict(self):\n        return {{{}}}\n", list(&|name| format!("'{name}': self.{name}")));
        let targets = tuple(list(&|name| name.into()));
        let arguments = list(&|name| name.into());
        text += &format!("    @classmethod\n    def _make(cls, iterable):\n        {targets} = iterable\n        return cls({arguments})\n");
    }
    for method in ["count", "index"] {
        if !fields.is_empty() && !fields.iter().any(|field| field.name == method) {
            text += &format!("    def {method}(self, value, /):\n        return {values}.{method}(value)\n");
        }
    }

    let mut tokens = lexer::tokenize(&text)?;
    tokens.iter_mut().for_each(|token| token.pos = pos);
    let StmtKind::ClassDef(mut def) = parser::parse(&tokens)?.body.remove(0).kind else { unreachable!("the text is a class") };
    def.name = name;
    for stmt in &mut def.body {
        let StmtKind::FunctionDef(method) = &mut stmt.kind else { continue };
        match method.name.as_str() {
            "tuple_" => method.name = TUPLE.into(),
            "unhashable_" => method.name = UNHASHABLE.into(),
            "unordered_" => method.name = UNORDERED.into(),
            "__init__" => {
                for (param, field) in method.params[1..].iter_mut().zip(&fields) {
                    param.annotation = field.annotation.clone();
                    param.default = field.default.clone();
                }
            }
            _ => {}
        }
    }
    Ok(def)
}
