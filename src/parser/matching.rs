//! The `match` statement.
//!
//! It becomes `if` statements right here, so that the later stages know nothing
//! about patterns. For example,
//!
//! ```text
//! match command:
//!     case ["go", where] if where != here:
//!         ...
//!     case int(n):
//!         ...
//! ```
//!
//! is the same as
//!
//! ```text
//! if @sequence(command) and @len(command) == 2 and command[0] == "go"
//!         and @bind(where := command[1]) and where != here:
//!     ...
//! elif @class(command, int) and @bind(hidden := @get(command, int, 0, 1)):
//!     n = hidden
//!     ...
//! ```
//!
//! What starts with [`MATCH`] is for `semantic/matching.rs`, which needs the
//! types for it. Names only get their values once the whole pattern fits.

use super::*;

/// Before the names of what only matters for patterns.
pub const MATCH: &str = "match@";

/// Those whose second argument is a class.
pub const ASKS: &[&str] = &["match@class", "match@has", "match@get"];

/// Every case is one more level of `else`.
const MAX_CASES: usize = 1000;

struct Pattern {
    kind: PatternKind,
    pos: Pos,
}

enum PatternKind {
    Wildcard,
    Capture(String),
    /// Fits what is equal to the value.
    Value(Expr),
    /// `None`, `True` or `False`.
    Singleton(Expr),
    As(Box<Pattern>, String),
    Or(Vec<Pattern>),
    /// One item can be a [`PatternKind::Star`].
    Sequence(Vec<Pattern>),
    /// `*name`, or `*_` without a name.
    Star(Option<String>),
    /// The last part is `**rest`.
    Mapping(Vec<(Expr, Pattern)>, Option<String>),
    Class { class: Expr, positional: Vec<Pattern>, keywords: Vec<(String, Pattern)> },
}

/// What a pattern looks at.
enum Subject {
    /// The name of a variable.
    One(Expr),
    /// The items of a tuple that is written out after `match`, in variables. It is
    /// only made if a pattern needs it as a whole.
    Items(Vec<Expr>, Pos),
}

impl Subject {
    fn whole(&self) -> Expr {
        match self {
            Subject::One(name) => name.clone(),
            Subject::Items(items, pos) => Expr { kind: ExprKind::Tuple(items.clone()), pos: *pos },
        }
    }
}

fn call(name: &str, args: Vec<Expr>, pos: Pos) -> Expr {
    Expr { kind: ExprKind::Call { function: format!("{MATCH}{name}"), args, keywords: Vec::new() }, pos }
}

fn integer(n: usize, pos: Pos) -> Expr {
    Expr { kind: ExprKind::Integer(n as i64), pos }
}

/// A condition that assigns a name and always holds.
fn bind(name: &str, value: Expr, pos: Pos) -> Expr {
    let named = Expr { kind: ExprKind::Named { name: name.into(), value: Box::new(value) }, pos };
    call("bind", vec![named], pos)
}

fn compare(left: Expr, op: CompareOp, right: Expr, pos: Pos) -> Expr {
    Expr { kind: ExprKind::Compare { first: Box::new(left), rest: vec![(op, right)] }, pos }
}

/// `a and (b and c)`, so that what follows a test that cannot hold is never typed.
fn all(tests: Vec<Expr>, pos: Pos) -> Expr {
    let and = |right, left| logical(left, LogicalOp::And, right);
    tests.into_iter().rev().reduce(and).unwrap_or(Expr { kind: ExprKind::Bool(true), pos })
}

fn add_name(names: &mut Vec<String>, name: &str, pos: Pos) -> Result<()> {
    if names.iter().any(|known| known == name) {
        return err(pos, format!("multiple assignments to name '{name}' in pattern"));
    }
    names.push(name.into());
    Ok(())
}

impl Pattern {
    /// Collects the names that get values. Checks what the grammar leaves open.
    fn names(&self, names: &mut Vec<String>) -> Result<()> {
        match &self.kind {
            PatternKind::Wildcard | PatternKind::Value(_) | PatternKind::Singleton(_) => {}
            PatternKind::Capture(name) => add_name(names, name, self.pos)?,
            PatternKind::Star(name) => name.iter().try_for_each(|name| add_name(names, name, self.pos))?,
            PatternKind::As(inner, name) => {
                inner.names(names)?;
                add_name(names, name, self.pos)?;
            }
            PatternKind::Or(choices) => {
                let mut first: Option<Vec<String>> = None;
                for (i, choice) in choices.iter().enumerate() {
                    if i + 1 < choices.len() {
                        choice.not_last()?;
                    }
                    let mut own = Vec::new();
                    choice.names(&mut own)?;
                    own.sort();
                    if first.as_ref().is_some_and(|first| *first != own) {
                        return err(self.pos, "alternative patterns bind different names");
                    }
                    first.get_or_insert(own);
                }
                first.iter().flatten().try_for_each(|name| add_name(names, name, self.pos))?;
            }
            PatternKind::Sequence(items) => items.iter().try_for_each(|item| item.names(names))?,
            PatternKind::Mapping(items, rest) => {
                items.iter().try_for_each(|(_, item)| item.names(names))?;
                rest.iter().try_for_each(|name| add_name(names, name, self.pos))?;
            }
            PatternKind::Class { positional, keywords, .. } => {
                let keywords = keywords.iter().map(|(_, pattern)| pattern);
                positional.iter().chain(keywords).try_for_each(|pattern| pattern.names(names))?;
            }
        }
        Ok(())
    }

    /// The part that fits everything, if the pattern does.
    fn catch_all(&self) -> Option<&Pattern> {
        match &self.kind {
            PatternKind::Wildcard | PatternKind::Capture(_) => Some(self),
            PatternKind::As(inner, _) => inner.catch_all(),
            PatternKind::Or(choices) => choices.last().and_then(Pattern::catch_all),
            _ => None,
        }
    }

    /// Checks that something can follow.
    fn not_last(&self) -> Result<()> {
        match self.catch_all() {
            Some(Pattern { kind: PatternKind::Capture(name), pos }) => {
                err(*pos, format!("name capture '{name}' makes remaining patterns unreachable"))
            }
            Some(pattern) => err(pattern.pos, "wildcard makes remaining patterns unreachable"),
            None => Ok(()),
        }
    }

    /// Whether the items of a tuple are enough, or a copy of it does.
    fn takes_items(&self) -> bool {
        match &self.kind {
            PatternKind::Sequence(_) | PatternKind::Wildcard | PatternKind::Capture(_) => true,
            PatternKind::As(inner, _) => inner.takes_items(),
            PatternKind::Or(choices) => choices.iter().all(Pattern::takes_items),
            _ => false,
        }
    }
}

/// Makes the condition of a case.
struct Tests {
    /// For hidden variables.
    place: Pos,
    count: usize,
    tests: Vec<Expr>,
    /// What gets a value at the end.
    bound: Vec<(String, Expr)>,
}

impl Tests {
    fn hidden(&mut self) -> String {
        self.count += 1;
        format!("{MATCH}{}:{}:{}", self.place.line, self.place.col, self.count)
    }

    /// Looks at a part of the subject.
    fn part(&mut self, pattern: Pattern, value: Expr) {
        match pattern.kind {
            PatternKind::Wildcard => {}
            PatternKind::Capture(name) => self.bound.push((name, value)),
            _ => {
                let value = self.keep(value);
                self.pattern(pattern, &Subject::One(value));
            }
        }
    }

    /// Evaluates a part now, and gives the variable that holds it.
    fn keep(&mut self, value: Expr) -> Expr {
        let (name, pos) = (self.hidden(), value.pos);
        self.tests.push(bind(&name, value, pos));
        Expr { kind: ExprKind::Name(name), pos }
    }

    fn pattern(&mut self, pattern: Pattern, subject: &Subject) {
        let pos = pattern.pos;
        match pattern.kind {
            PatternKind::Wildcard => {}
            PatternKind::Star(_) => unreachable!("only in sequences"),
            PatternKind::Capture(name) => self.bound.push((name, subject.whole())),
            PatternKind::Value(value) => self.tests.push(call("equals", vec![subject.whole(), value], pos)),
            PatternKind::Singleton(value) if value.kind != ExprKind::None => {
                // 1 is equal to True.
                self.tests.push(call("bool", vec![subject.whole()], pos));
                self.tests.push(compare(subject.whole(), CompareOp::Eq, value, pos));
            }
            PatternKind::Singleton(value) => {
                let kind = ExprKind::Is { left: Box::new(subject.whole()), right: Box::new(value), negated: false };
                self.tests.push(Expr { kind, pos });
            }
            PatternKind::As(inner, name) => {
                self.pattern(*inner, subject);
                self.bound.push((name, subject.whole()));
            }
            PatternKind::Or(choices) => self.choices(choices, subject, pos),
            PatternKind::Sequence(items) => match subject {
                Subject::One(name) => self.sequence(items, name, pos),
                Subject::Items(values, _) => self.items(items, values, pos),
            },
            PatternKind::Mapping(items, rest) => {
                let subject = subject.whole();
                self.tests.push(call("mapping", vec![subject.clone()], pos));
                let mut keys = vec![subject.clone()];
                for (key, item) in items {
                    self.tests.push(call("has_key", vec![subject.clone(), key.clone()], key.pos));
                    keys.push(key.clone());
                    let pos = item.pos;
                    let value = ExprKind::Index { base: Box::new(subject.clone()), index: Box::new(key) };
                    self.part(item, Expr { kind: value, pos });
                }
                if let Some(rest) = rest {
                    self.bound.push((rest, call("others", keys, pos)));
                }
            }
            PatternKind::Class { class, positional, keywords } => {
                let subject = subject.whole();
                self.tests.push(call("class", vec![subject.clone(), class.clone()], pos));
                let count = positional.len();
                let named = |name| vec![Expr { kind: ExprKind::Str(name), pos }, integer(count, pos)];
                let places = positional.into_iter().enumerate().map(|(i, item)| (vec![integer(i, pos), integer(count, pos)], item));
                let parts: Vec<_> = places.chain(keywords.into_iter().map(|(name, item)| (named(name), item))).collect();
                // All are read first, which can call properties.
                let mut read = Vec::new();
                for (place, item) in parts {
                    let args: Vec<Expr> = [subject.clone(), class.clone()].into_iter().chain(place).collect();
                    self.tests.push(call("has", args.clone(), item.pos));
                    read.push((self.keep(call("get", args, item.pos)), item));
                }
                for (value, item) in read {
                    self.pattern(item, &Subject::One(value));
                }
            }
        }
    }

    fn choices(&mut self, choices: Vec<Pattern>, subject: &Subject, pos: Pos) {
        let mut names = Vec::new();
        choices[0].names(&mut names).expect("checked before");
        let hidden: Vec<String> = names.iter().map(|_| self.hidden()).collect();
        let mut alternatives = Vec::new();
        for choice in choices {
            let outer = (std::mem::take(&mut self.tests), std::mem::take(&mut self.bound));
            self.pattern(choice, subject);
            for (name, value) in std::mem::take(&mut self.bound) {
                let at = names.iter().position(|known| *known == name).expect("all have the same names");
                self.tests.push(bind(&hidden[at], value, pos));
            }
            alternatives.push(all(std::mem::take(&mut self.tests), pos));
            (self.tests, self.bound) = outer;
        }
        self.tests.extend(alternatives.into_iter().reduce(|left, right| logical(left, LogicalOp::Or, right)));
        for (name, hidden) in names.into_iter().zip(hidden) {
            self.bound.push((name, Expr { kind: ExprKind::Name(hidden), pos }));
        }
    }

    fn sequence(&mut self, items: Vec<Pattern>, subject: &Expr, pos: Pos) {
        self.tests.push(call("sequence", vec![subject.clone()], pos));
        let count = items.len();
        let star = items.iter().position(|item| matches!(item.kind, PatternKind::Star(_)));
        let op = if star.is_some() { CompareOp::Ge } else { CompareOp::Eq };
        let least = count - star.is_some() as usize;
        if star.is_none() || least > 0 {
            let exact = Expr { kind: ExprKind::Bool(star.is_none()), pos };
            self.tests.push(call("fits", vec![subject.clone(), integer(least, pos), exact], pos));
            self.tests.push(compare(call("len", vec![subject.clone()], pos), op, integer(least, pos), pos));
        }
        for (i, item) in items.into_iter().enumerate() {
            if let PatternKind::Star(name) = item.kind {
                if let Some(name) = name {
                    let args = vec![subject.clone(), integer(i, pos), integer(count - i - 1, pos)];
                    self.bound.push((name, call("rest", args, item.pos)));
                }
                continue;
            }
            // Those after the star count from the end.
            let index = if star.is_some_and(|star| star < i) { i as i64 - count as i64 } else { i as i64 };
            let index = Box::new(Expr { kind: ExprKind::Integer(index), pos });
            let item_pos = item.pos;
            self.part(item, Expr { kind: ExprKind::Index { base: Box::new(subject.clone()), index }, pos: item_pos });
        }
    }

    /// A sequence pattern for a tuple whose items are in variables.
    fn items(&mut self, items: Vec<Pattern>, values: &[Expr], pos: Pos) {
        let star = items.iter().position(|item| matches!(item.kind, PatternKind::Star(_)));
        let least = items.len() - star.is_some() as usize;
        if if star.is_some() { values.len() < least } else { values.len() != least } {
            self.tests.push(call("never", Vec::new(), pos));
            // The names must exist all the same.
            let nothing = || Expr { kind: ExprKind::None, pos };
            let mut names = Vec::new();
            items.iter().for_each(|item| item.names(&mut names).expect("checked before"));
            self.bound.extend(names.into_iter().map(|name| (name, nothing())));
            return;
        }
        let mut values = values.iter().cloned();
        for item in items {
            let pos = item.pos;
            if let PatternKind::Star(name) = item.kind {
                let rest = values.len() + 1 - (least + 1 - star.expect("this is one"));
                let rest: Vec<Expr> = values.by_ref().take(rest).collect();
                self.bound.extend(name.map(|name| (name, Expr { kind: ExprKind::List(rest), pos })));
                continue;
            }
            self.pattern(item, &Subject::One(values.next().expect("counted before")));
        }
    }
}

struct Case {
    pattern: Pattern,
    guard: Option<Expr>,
    body: Vec<Stmt>,
    pos: Pos,
}

impl Parser<'_> {
    fn at_word(&self, word: &str) -> bool {
        matches!(self.kind(), TokenKind::Identifier(name) if name == word)
    }

    /// Parses a `match` statement, if there is one. `match` can also be any name.
    pub(super) fn match_statement(&mut self, out: &mut Vec<Stmt>) -> Result<bool> {
        let start = self.index;
        if !self.at_word("match") {
            return Ok(false);
        }
        self.advance();
        use TokenKind::*;
        // Two names cannot follow each other otherwise.
        let is_certain = matches!(
            self.kind(),
            Identifier(_) | Integer(_) | BigInteger(_) | Float(_) | Imaginary(_) | Str(_) | Bytes(_) | FStringStart | True | False
                | None | Lambda | Await | LeftBrace | Tilde
        ) || self.at(&Not) && self.tokens.get(self.index + 1).is_some_and(|next| next.kind != In);
        let subject = self.items(|p| p.named_expression());
        let has_cases = subject.is_ok() && self.tokens[self.index..].iter().map(|token| &token.kind).take(4).eq([&Colon, &Newline, &Indent, &Identifier("case".into())]);
        if !has_cases {
            if is_certain {
                subject?;
                self.expect(&Colon)?;
                self.expect(&Newline)?;
                self.expect(&Indent)?;
                return err(self.pos(), format!("expected 'case', found {}", self.kind().describe()));
            }
            self.index = start;
            return Ok(false);
        }
        let subject = subject?;
        if let ExprKind::Starred(_) = subject.kind {
            return err(subject.pos, "can't use starred expression here");
        }
        (0..3).for_each(|_| self.advance());
        self.blocks += 1;
        let cases = self.cases();
        self.blocks -= 1;
        self.as_conditions(subject, cases?, out);
        Ok(true)
    }

    fn cases(&mut self) -> Result<Vec<Case>> {
        let mut cases: Vec<Case> = Vec::new();
        while !self.eat(&TokenKind::Dedent) {
            let pos = self.pos();
            if !self.at_word("case") {
                return err(pos, format!("expected 'case', found {}", self.kind().describe()));
            }
            if let Some(last) = cases.last().filter(|last| last.guard.is_none()) {
                last.pattern.not_last()?;
            }
            if cases.len() >= MAX_CASES {
                return err(pos, format!("a match statement with more than {MAX_CASES} cases is not supported"));
            }
            self.advance();
            let pattern = self.open_pattern()?;
            pattern.names(&mut Vec::new())?;
            let guard = if self.eat(&TokenKind::If) { Some(self.named_expression()?) } else { None };
            let body = self.nested(|p| p.block())?;
            cases.push(Case { pattern, guard, body, pos });
        }
        Ok(cases)
    }

    fn as_conditions(&self, subject: Expr, cases: Vec<Case>, out: &mut Vec<Stmt>) {
        let is_plain = |items: &[Expr]| !items.is_empty() && !items.iter().any(|item| matches!(item.kind, ExprKind::Starred(_)));
        let subject = match subject.kind {
            ExprKind::Tuple(items) if is_plain(&items) && cases.iter().all(|case| case.pattern.takes_items()) => {
                // All are evaluated before any is looked at.
                let direct: Vec<bool> = items.iter().map(|item| self.stays(item, &cases)).collect();
                let constant = |e: &Expr| matches!(e.kind, ExprKind::Name(_)) || e.children().is_empty() && !matches!(e.kind, ExprKind::Lambda(_));
                let simple = items.iter().all(constant);
                let named = items.into_iter().enumerate().zip(direct);
                let names = named.map(|((i, item), direct)| self.subject(item, direct && simple, i, out)).collect();
                Subject::Items(names, subject.pos)
            }
            kind => {
                let subject = Expr { kind, pos: subject.pos };
                let direct = self.stays(&subject, &cases);
                Subject::One(self.subject(subject, direct, 0, out))
            }
        };
        // The body can change the subject in place, if nothing else refers to it.
        let names = match &subject {
            Subject::One(name) => std::slice::from_ref(name),
            Subject::Items(names, _) => &names[..],
        };
        let is_hidden = |e: &&Expr| matches!(&e.kind, ExprKind::Name(name) if name.starts_with(MATCH));
        let hidden: Vec<Expr> = names.iter().filter(is_hidden).cloned().collect();
        let mut rest: Vec<Stmt> = Vec::new();
        for case in cases.into_iter().rev() {
            let pos = case.pos;
            let mut tests = Tests { place: pos, count: 0, tests: Vec::new(), bound: Vec::new() };
            tests.pattern(case.pattern, &subject);
            let mut body = case.body;
            let Tests { mut tests, bound, .. } = tests;
            if !hidden.is_empty() {
                body.insert(0, Stmt { kind: StmtKind::Delete(hidden.clone()), pos });
            }
            match case.guard {
                // The names keep their values if it does not hold.
                Some(guard) => {
                    tests.extend(bound.into_iter().map(|(name, value)| bind(&name, value, pos)));
                    tests.push(guard);
                }
                None => {
                    let assign = |(name, value)| Stmt { kind: StmtKind::Assign { name, annotation: None, value }, pos };
                    body.splice(0..0, bound.into_iter().map(assign));
                }
            }
            if tests.is_empty() {
                // Nothing can follow this case.
                rest = body;
                continue;
            }
            rest = vec![Stmt { kind: StmtKind::If { condition: all(tests, pos), body, else_body: rest }, pos }];
        }
        out.append(&mut rest);
    }

    /// Evaluates the subject, and gives the variable that holds it.
    fn subject(&self, value: Expr, direct: bool, index: usize, out: &mut Vec<Stmt>) -> Expr {
        let pos = value.pos;
        if direct {
            // It can be missing.
            out.push(Stmt { kind: StmtKind::Expr(value.clone()), pos });
            return value;
        }
        let name = format!("{MATCH}{}:{}:{index}", pos.line, pos.col);
        out.push(Stmt { kind: StmtKind::Assign { name: name.clone(), annotation: None, value }, pos });
        Expr { kind: ExprKind::Name(name), pos }
    }

    /// Whether the subject is a variable that keeps its value until a case is chosen.
    /// Then what the patterns say about types holds for the variable itself.
    fn stays(&self, subject: &Expr, cases: &[Case]) -> bool {
        let ExprKind::Name(name) = &subject.kind else { return false };
        fn assigns(expr: &Expr, name: &str) -> bool {
            matches!(&expr.kind, ExprKind::Named { name: target, .. } if target == name) || expr.children().into_iter().any(|e| assigns(e, name))
        }
        let calls = |kind: &ExprKind| {
            matches!(kind, ExprKind::Call { .. } | ExprKind::CallValue { .. } | ExprKind::MethodCall { .. } | ExprKind::Yield(_) | ExprKind::YieldFrom(_) | ExprKind::Await(_))
        };
        let changes = |case: &Case| {
            let mut names = Vec::new();
            case.pattern.names(&mut names).expect("checked before");
            // Other code could change a variable that is not one of the function.
            names.contains(name) || case.guard.as_ref().is_some_and(|guard| assigns(guard, name) || !self.params.contains(name) && guard.has(calls))
        };
        !cases.iter().any(changes) && !self.is_shared(name)
    }

    /// Whether any function in the file declares a name as `global` or `nonlocal`.
    fn is_shared(&self, name: &str) -> bool {
        self.tokens.split(|token| matches!(token.kind, TokenKind::Newline | TokenKind::Semicolon)).any(|line| {
            let start = line.iter().position(|token| matches!(token.kind, TokenKind::Global | TokenKind::Nonlocal));
            start.is_some_and(|start| line[start..].iter().any(|token| matches!(&token.kind, TokenKind::Identifier(other) if self.mangled(other) == name)))
        })
    }

    // ---- Patterns ----

    /// Parses the pattern of a case, which can be a sequence without brackets.
    fn open_pattern(&mut self) -> Result<Pattern> {
        let pos = self.pos();
        let first = self.item_pattern()?;
        if !self.at(&TokenKind::Comma) {
            return if let PatternKind::Star(_) = first.kind { err(pos, "a pattern with a star must be in a sequence") } else { Ok(first) };
        }
        let mut items = vec![first];
        while self.eat(&TokenKind::Comma) {
            if matches!(self.kind(), TokenKind::Colon | TokenKind::If) {
                break;
            }
            items.push(self.item_pattern()?);
        }
        sequence(items, pos)
    }

    /// Parses an item of a sequence.
    fn item_pattern(&mut self) -> Result<Pattern> {
        let pos = self.pos();
        if !self.eat(&TokenKind::Star) {
            return self.pattern();
        }
        let name = self.identifier()?;
        Ok(Pattern { kind: PatternKind::Star((name != "_").then_some(name)), pos })
    }

    fn pattern(&mut self) -> Result<Pattern> {
        // As deep as an expression.
        self.depth += 1;
        let result = self.nested(|p| p.pattern_inside());
        self.depth -= 1;
        result
    }

    fn pattern_inside(&mut self) -> Result<Pattern> {
        let pos = self.pos();
        let mut choices = vec![self.closed_pattern()?];
        while self.eat(&TokenKind::Pipe) {
            choices.push(self.closed_pattern()?);
        }
        let pattern = if choices.len() == 1 { choices.remove(0) } else { Pattern { kind: PatternKind::Or(choices), pos } };
        if !self.eat(&TokenKind::As) {
            return Ok(pattern);
        }
        let at = self.pos();
        let name = self.identifier()?;
        if name == "_" {
            return err(at, "cannot use '_' as a target");
        }
        if matches!(self.kind(), TokenKind::Dot | TokenKind::LeftParen) {
            return err(at, "invalid pattern target");
        }
        Ok(Pattern { kind: PatternKind::As(Box::new(pattern), name), pos })
    }

    fn closed_pattern(&mut self) -> Result<Pattern> {
        let pos = self.pos();
        let kind = match self.kind() {
            TokenKind::LeftParen | TokenKind::LeftBracket => {
                let is_group = self.at(&TokenKind::LeftParen);
                let end = if is_group { TokenKind::RightParen } else { TokenKind::RightBracket };
                self.advance();
                let mut items = Vec::new();
                let mut comma = false;
                while !self.at(&end) {
                    items.push(self.item_pattern()?);
                    comma = self.eat(&TokenKind::Comma);
                    if !comma {
                        break;
                    }
                }
                self.expect(&end)?;
                if is_group && items.len() == 1 && !comma {
                    let inner = items.remove(0);
                    return if let PatternKind::Star(_) = inner.kind { err(inner.pos, "a pattern with a star must be in a sequence") } else { Ok(inner) };
                }
                return sequence(items, pos);
            }
            TokenKind::LeftBrace => return self.mapping_pattern(),
            TokenKind::Identifier(_) => return self.name_pattern(),
            TokenKind::None | TokenKind::True | TokenKind::False => PatternKind::Singleton(self.atom()?),
            _ => PatternKind::Value(self.literal()?),
        };
        Ok(Pattern { kind, pos })
    }

    /// Parses a number or text.
    fn literal(&mut self) -> Result<Expr> {
        let pos = self.pos();
        let number = |p: &mut Self| -> Result<Expr> {
            match p.kind() {
                TokenKind::Integer(_) | TokenKind::BigInteger(_) | TokenKind::Float(_) | TokenKind::Imaginary(_) => p.atom(),
                _ => err(p.pos(), format!("expected a number, found {}", p.kind().describe())),
            }
        };
        let left = match self.kind() {
            TokenKind::Str(_) | TokenKind::Bytes(_) | TokenKind::FStringStart => {
                let start = self.index;
                let text = self.string()?;
                if self.tokens[start..self.index].iter().any(|token| token.kind == TokenKind::FStringStart) {
                    return err(pos, "patterns may only match literals and attribute lookups");
                }
                return Ok(text);
            }
            TokenKind::Minus => {
                self.advance();
                let operand = Box::new(number(self)?);
                Expr { kind: ExprKind::Unary { op: UnaryOp::Neg, operand }, pos }
            }
            TokenKind::Integer(_) | TokenKind::BigInteger(_) | TokenKind::Float(_) | TokenKind::Imaginary(_) => number(self)?,
            other => return err(pos, format!("expected a pattern, found {}", other.describe())),
        };
        let op = match self.kind() {
            TokenKind::Plus => BinaryOp::Add,
            TokenKind::Minus => BinaryOp::Sub,
            _ => return Ok(left),
        };
        let is_imaginary = |e: &Expr| matches!(e.kind, ExprKind::Imaginary(_));
        if is_imaginary(&left) || matches!(&left.kind, ExprKind::Unary { operand, .. } if is_imaginary(operand)) {
            return err(pos, "real number required in complex literal");
        }
        self.advance();
        let right = number(self)?;
        if !is_imaginary(&right) {
            return err(right.pos, "imaginary number required in complex literal");
        }
        Ok(Expr { kind: ExprKind::Binary { left: Box::new(left), op, right: Box::new(right) }, pos })
    }

    /// Parses what starts with a name: one that gets a value, a value such as
    /// `Color.RED`, or a class.
    fn name_pattern(&mut self) -> Result<Pattern> {
        let pos = self.pos();
        let name = self.identifier()?;
        let is_plain = !matches!(self.kind(), TokenKind::Dot | TokenKind::LeftParen);
        if is_plain {
            let kind = if name == "_" { PatternKind::Wildcard } else { PatternKind::Capture(name) };
            return Ok(Pattern { kind, pos });
        }
        let mut value = Expr { kind: ExprKind::Name(name), pos };
        while self.eat(&TokenKind::Dot) {
            value = Expr { kind: ExprKind::Attribute { object: Box::new(value), name: self.identifier()? }, pos };
        }
        if !self.eat(&TokenKind::LeftParen) {
            return Ok(Pattern { kind: PatternKind::Value(value), pos });
        }
        let (mut positional, mut keywords) = (Vec::new(), Vec::<(String, Pattern)>::new());
        while !self.at(&TokenKind::RightParen) {
            let at = self.pos();
            let is_keyword = self.tokens.get(self.index + 1).is_some_and(|next| next.kind == TokenKind::Equal);
            if let (TokenKind::Identifier(name), true) = (self.kind().clone(), is_keyword) {
                if keywords.iter().any(|(known, _)| *known == name) {
                    return err(at, format!("attribute name repeated in class pattern: {name}"));
                }
                self.advance();
                self.advance();
                keywords.push((name, self.pattern()?));
            } else if keywords.is_empty() {
                positional.push(self.pattern()?);
            } else {
                return err(at, "positional patterns follow keyword patterns");
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RightParen)?;
        Ok(Pattern { kind: PatternKind::Class { class: value, positional, keywords }, pos })
    }

    fn mapping_pattern(&mut self) -> Result<Pattern> {
        let pos = self.pos();
        self.advance();
        let (mut items, mut rest) = (Vec::<(Expr, Pattern)>::new(), None);
        while !self.at(&TokenKind::RightBrace) {
            let at = self.pos();
            if rest.is_some() {
                return err(at, "nothing can follow '**' in a pattern");
            }
            if self.eat(&TokenKind::DoubleStar) {
                let name = self.identifier()?;
                if name == "_" {
                    return err(at, "'**_' is not allowed in a pattern, and not needed");
                }
                rest = Some(name);
            } else {
                let key = match self.kind() {
                    TokenKind::None | TokenKind::True | TokenKind::False => self.atom()?,
                    TokenKind::Identifier(_) => match self.name_pattern()?.kind {
                        PatternKind::Value(value) => value,
                        _ => return err(at, "mapping pattern keys may only match literals and attribute lookups"),
                    },
                    _ => self.literal()?,
                };
                if items.iter().any(|(known, _)| is_same(known, &key)) {
                    return err(at, "mapping pattern checks duplicate key");
                }
                self.expect(&TokenKind::Colon)?;
                items.push((key, self.pattern()?));
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RightBrace)?;
        Ok(Pattern { kind: PatternKind::Mapping(items, rest), pos })
    }
}

/// Whether two keys are clearly the same.
fn is_same(a: &Expr, b: &Expr) -> bool {
    let number = |e: &Expr| match e.kind {
        ExprKind::Integer(n) => Some(n as f64),
        ExprKind::Bool(b) => Some(b as i64 as f64),
        ExprKind::Float(n) => Some(n),
        _ => None,
    };
    match (&a.kind, &b.kind) {
        (ExprKind::Integer(a), ExprKind::Integer(b)) => a == b,
        _ if number(a).is_some() => number(a) == number(b),
        (ExprKind::Attribute { .. }, ExprKind::Attribute { .. }) => a.dotted() == b.dotted(),
        (ExprKind::Unary { operand: a, .. }, ExprKind::Unary { operand: b, .. }) => is_same(a, b),
        (a, b) => a == b,
    }
}

fn sequence(items: Vec<Pattern>, pos: Pos) -> Result<Pattern> {
    let mut stars = items.iter().filter(|item| matches!(item.kind, PatternKind::Star(_)));
    if let Some(second) = stars.nth(1) {
        return err(second.pos, "multiple starred expressions in sequence pattern");
    }
    Ok(Pattern { kind: PatternKind::Sequence(items), pos })
}
