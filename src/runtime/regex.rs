// The engine behind the module `re`. A pattern is parsed into a tree, which
// becomes a list of instructions. Matching goes through these and keeps what it
// can still try on a stack, so long texts need no recursion.
//
// The compiler itself uses the parser too, to count the groups of a pattern.
pub mod regex {
    use super::{is_decimal, is_space, is_word};
    use std::collections::{HashMap, HashSet};

    pub const IGNORECASE: i64 = 2;
    pub const MULTILINE: i64 = 8;
    pub const DOTALL: i64 = 16;
    pub const UNICODE: i64 = 32;
    pub const VERBOSE: i64 = 64;
    pub const ASCII: i64 = 256;

    const FOREVER: usize = usize::MAX;
    /// Repeats of larger parts are written out up to this many instructions.
    const MOST_COPIED: usize = 2000;
    /// Groups inside groups. Parsing them is recursive.
    const DEEPEST: usize = 200;

    pub struct Error {
        pub message: String,
        /// In characters.
        pub at: usize,
    }

    type Result<T> = std::result::Result<T, Error>;

    fn err<T>(at: usize, message: impl Into<String>) -> Result<T> {
        Err(Error { message: message.into(), at })
    }

    // ---- Characters ----

    #[derive(Clone, Copy, PartialEq)]
    enum Class {
        Digit,
        Space,
        Word,
    }

    impl Class {
        fn has(self, c: char, ascii: bool) -> bool {
            match self {
                Class::Digit if ascii => c.is_ascii_digit(),
                Class::Space if ascii => matches!(c, ' ' | '\t'..='\r'),
                Class::Word if ascii => c.is_ascii_alphanumeric() || c == '_',
                Class::Digit => is_decimal(c),
                Class::Space => is_space(c),
                Class::Word => c == '_' || if c.is_ascii() { c.is_ascii_alphanumeric() } else { is_word(c) },
            }
        }
    }

    /// Lower-case characters that are the same without regard to case, although
    /// `lower` does not say so.
    const SAME: &[&[u32]] = &[
        &[0x69, 0x131],
        &[0x73, 0x17f],
        &[0xb5, 0x3bc],
        &[0x345, 0x3b9, 0x1fbe],
        &[0x390, 0x1fd3],
        &[0x3b0, 0x1fe3],
        &[0x3b2, 0x3d0],
        &[0x3b5, 0x3f5],
        &[0x3b8, 0x3d1],
        &[0x3ba, 0x3f0],
        &[0x3c0, 0x3d6],
        &[0x3c1, 0x3f1],
        &[0x3c2, 0x3c3],
        &[0x3c6, 0x3d5],
        &[0x432, 0x1c80],
        &[0x434, 0x1c81],
        &[0x43e, 0x1c82],
        &[0x441, 0x1c83],
        &[0x442, 0x1c84, 0x1c85],
        &[0x44a, 0x1c86],
        &[0x463, 0x1c87],
        &[0x1c88, 0xa64b],
        &[0x1e61, 0x1e9b],
        &[0xfb05, 0xfb06],
    ];

    fn lower(c: char, ascii: bool) -> char {
        if ascii || c.is_ascii() {
            return c.to_ascii_lowercase();
        }
        c.to_lowercase().next().unwrap_or(c)
    }

    /// Characters that stand for others of the same letter.
    fn fold(c: char, ascii: bool) -> char {
        let c = lower(c, ascii);
        if ascii || c.is_ascii() {
            return c;
        }
        let same = SAME.iter().find(|same| same.contains(&(c as u32)));
        same.and_then(|same| char::from_u32(same[0])).unwrap_or(c)
    }

    #[derive(Clone, Default)]
    pub struct Set {
        negated: bool,
        /// In order, without overlaps.
        ranges: Vec<(u32, u32)>,
        /// The class, whether it is negated, and whether it is limited to ASCII.
        classes: Vec<(Class, bool, bool)>,
        /// Characters are folded before they are looked up. `Some(true)` only
        /// folds ASCII letters.
        folds: Option<bool>,
        /// The answers for the first 256 characters.
        quick: [u64; 4],
    }

    impl Set {
        /// Sorts the ranges and works out the quick answers.
        fn finish(mut self) -> Set {
            if let Some(ascii) = self.folds {
                let mut folded: Vec<u32> = Vec::new();
                for &(from, to) in &self.ranges {
                    let known = |c: &u32| char::from_u32(*c).map(|c| fold(c, ascii) as u32);
                    folded.extend((from..=to).filter_map(|c| known(&c).or(Some(c))));
                }
                folded.sort_unstable();
                folded.dedup();
                self.ranges.clear();
                for c in folded {
                    match self.ranges.last_mut() {
                        Some((_, to)) if *to + 1 == c => *to = c,
                        _ => self.ranges.push((c, c)),
                    }
                }
            }
            self.ranges.sort_unstable();
            let mut merged: Vec<(u32, u32)> = Vec::new();
            for (from, to) in std::mem::take(&mut self.ranges) {
                match merged.last_mut() {
                    Some((_, end)) if from <= end.saturating_add(1) => *end = to.max(*end),
                    _ => merged.push((from, to)),
                }
            }
            self.ranges = merged;
            for c in 0..256u32 {
                if self.look_up(char::from_u32(c).expect("a small number")) {
                    self.quick[c as usize / 64] |= 1 << (c % 64);
                }
            }
            self
        }

        fn look_up(&self, c: char) -> bool {
            // Classes ask for the lower-case letter.
            let (c, plain) = match self.folds {
                Some(ascii) => (fold(c, ascii), lower(c, ascii)),
                None => (c, c),
            };
            let n = c as u32;
            let at = self.ranges.partition_point(|(from, _)| *from <= n);
            let inside = at > 0 && n <= self.ranges[at - 1].1
                || self.classes.iter().any(|(class, negated, ascii)| class.has(plain, *ascii) != *negated);
            inside != self.negated
        }

        fn has(&self, c: char) -> bool {
            let n = c as usize;
            if n < 256 { self.quick[n / 64] >> (n % 64) & 1 == 1 } else { self.look_up(c) }
        }
    }

    // ---- The tree ----

    #[derive(Clone, Copy, PartialEq)]
    enum At {
        /// `\A`, and `^` without MULTILINE
        Start,
        LineStart,
        /// `$` without MULTILINE
        End,
        LineEnd,
        /// `\Z`
        VeryEnd,
        /// `\b` with whether it is limited to ASCII, and `\B`
        Boundary(bool),
        NoBoundary(bool),
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Mode {
        Greedy,
        Lazy,
        Possessive,
    }

    #[derive(Clone)]
    enum Node {
        Char(char),
        /// Anything but a new line.
        Any,
        All,
        Set(Box<Set>),
        At(At),
        Group(usize, Box<Node>),
        /// Of a group without a number, which can be repeated as a whole.
        Plain(Box<Node>),
        Sequence(Vec<Node>),
        Either(Vec<Node>),
        Repeat { node: Box<Node>, least: usize, most: usize, mode: Mode },
        Look { node: Box<Node>, ahead: bool, negated: bool },
        Atomic(Box<Node>),
        /// The text of a group. `Some(true)` only folds ASCII letters.
        Same(usize, Option<bool>),
        If { group: usize, yes: Box<Node>, no: Box<Node> },
    }

    impl Node {
        /// The least and the largest number of characters.
        fn width(&self, groups: &[(usize, usize)]) -> (usize, usize) {
            match self {
                Node::Char(_) | Node::Any | Node::All | Node::Set(_) => (1, 1),
                Node::At(_) | Node::Look { .. } => (0, 0),
                Node::Group(_, node) | Node::Plain(node) | Node::Atomic(node) => node.width(groups),
                Node::Sequence(nodes) => nodes.iter().map(|node| node.width(groups)).fold((0, 0), |a, b| {
                    (a.0.saturating_add(b.0), a.1.saturating_add(b.1))
                }),
                Node::Either(nodes) => {
                    let widths = nodes.iter().map(|node| node.width(groups));
                    widths.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or((0, 0))
                }
                Node::Repeat { node, least, most, .. } => {
                    let (low, high) = node.width(groups);
                    (low.saturating_mul(*least), if high == 0 { 0 } else { high.saturating_mul(*most) })
                }
                Node::Same(group, _) => groups[*group],
                Node::If { yes, no, .. } => {
                    let (a, b) = (yes.width(groups), no.width(groups));
                    (a.0.min(b.0), a.1.max(b.1))
                }
            }
        }

        /// Whether a match can leave out a group. `optional` says whether this
        /// node can be left out itself.
        fn can_miss(&self, optional: bool) -> bool {
            match self {
                Node::Group(_, node) => optional || node.can_miss(optional),
                Node::Plain(node) | Node::Atomic(node) => node.can_miss(optional),
                Node::Sequence(nodes) => nodes.iter().any(|node| node.can_miss(optional)),
                Node::Either(nodes) => nodes.iter().any(|node| node.can_miss(true)),
                Node::Repeat { node, least, .. } => node.can_miss(optional || *least == 0),
                Node::Look { node, negated, .. } => node.can_miss(optional || *negated),
                Node::If { yes, no, .. } => yes.can_miss(true) || no.can_miss(true),
                _ => false,
            }
        }

        /// Whether this always is one character.
        fn is_single(&self) -> bool {
            match self {
                Node::Char(_) | Node::Any | Node::All | Node::Set(_) => true,
                Node::Plain(node) => node.is_single(),
                Node::Sequence(nodes) => nodes.len() == 1 && nodes[0].is_single(),
                _ => false,
            }
        }

        /// Adds the characters below 256 that a match can start with. Returns
        /// whether a match can be empty.
        fn starts(&self, out: &mut [bool; 256]) -> bool {
            match self {
                Node::Char(c) => {
                    if let Some(known) = out.get_mut(*c as usize) {
                        *known = true;
                    }
                    false
                }
                Node::Any => {
                    (0..256).filter(|c| *c != 10).for_each(|c| out[c] = true);
                    false
                }
                Node::All => {
                    out.fill(true);
                    false
                }
                Node::Set(set) => {
                    (0..256).filter(|c| set.has(*c as u8 as char)).for_each(|c| out[c] = true);
                    false
                }
                Node::At(_) | Node::Look { .. } => true,
                Node::Group(_, node) | Node::Plain(node) | Node::Atomic(node) => node.starts(out),
                Node::Sequence(nodes) => nodes.iter().all(|node| node.starts(out)),
                Node::Either(nodes) => nodes.iter().fold(false, |empty, node| node.starts(out) | empty),
                Node::Repeat { node, least, .. } => node.starts(out) || *least == 0,
                Node::Same(..) | Node::If { .. } => {
                    out.fill(true);
                    true
                }
            }
        }
    }

    // ---- Parsing ----

    struct Parser<'p> {
        chars: &'p [char],
        at: usize,
        flags: i64,
        /// The names of the groups with their numbers.
        names: Vec<(String, usize)>,
        /// The widths of finished groups; `None` while a group is open.
        widths: Vec<Option<(usize, usize)>>,
        /// Inside a lookbehind, groups opened in there cannot be referred to.
        behind: Option<usize>,
        depth: usize,
        /// `(?(3)...)` can refer to groups that come later.
        checks: Vec<(usize, usize)>,
    }

    /// The flag for a letter such as the `i` in `(?i)`.
    fn flag(c: char) -> Option<i64> {
        Some(match c {
            'i' => IGNORECASE,
            'm' => MULTILINE,
            's' => DOTALL,
            'x' => VERBOSE,
            'a' => ASCII,
            'u' => UNICODE,
            _ => return None,
        })
    }

    /// As `repr` shows it, except for rare characters.
    fn quoted(text: &str) -> String {
        let text = text.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t");
        if text.contains('\'') && !text.contains('"') { format!("\"{text}\"") } else { format!("'{}'", text.replace('\'', "\\'")) }
    }

    /// What a parsed escape stands for.
    enum Escape {
        Char(char),
        Class(Class, bool),
        Node(Node),
    }

    impl Parser<'_> {
        fn peek(&self) -> Option<char> {
            self.chars.get(self.at).copied()
        }

        fn eat(&mut self, c: char) -> bool {
            let found = self.peek() == Some(c);
            self.at += found as usize;
            found
        }

        fn has(&self, flag: i64) -> bool {
            self.flags & flag != 0
        }

        fn folds(&self) -> Option<bool> {
            self.has(IGNORECASE).then(|| self.has(ASCII))
        }

        fn literal(&self, c: char) -> Node {
            let Some(ascii) = self.folds() else { return Node::Char(c) };
            let folded = fold(c, ascii);
            let has_case = folded != c || c.to_lowercase().next() != Some(c) || c.to_uppercase().next() != Some(c);
            if !has_case && !SAME.iter().any(|same| same.contains(&(c as u32))) {
                return Node::Char(c);
            }
            Node::Set(Box::new(Set { ranges: vec![(c as u32, c as u32)], folds: Some(ascii), ..Set::default() }.finish()))
        }

        /// Everything up to a `)` or the end.
        fn either(&mut self) -> Result<Node> {
            self.depth += 1;
            if self.depth > DEEPEST {
                return err(self.at, "too many groups inside each other");
            }
            let mut all = vec![self.sequence()?];
            while self.eat('|') {
                all.push(self.sequence()?);
            }
            self.depth -= 1;
            Ok(if all.len() == 1 { all.remove(0) } else { Node::Either(all) })
        }

        fn skip_blanks(&mut self) {
            while self.has(VERBOSE) {
                match self.peek() {
                    Some(' ' | '\t'..='\r') => self.at += 1,
                    Some('#') => {
                        while self.peek().is_some_and(|c| c != '\n') {
                            self.at += 1;
                        }
                    }
                    _ => return,
                }
            }
        }

        fn sequence(&mut self) -> Result<Node> {
            let mut nodes: Vec<Node> = Vec::new();
            // Whether the last node can be repeated, and why not.
            let mut problem = Some("nothing to repeat");
            loop {
                self.skip_blanks();
                let start = self.at;
                let Some(c) = self.peek() else { break };
                if c == '|' || c == ')' {
                    break;
                }
                self.at += 1;
                let node = match c {
                    '*' | '+' | '?' | '{' => {
                        let bounds = match c {
                            '*' => Some((0, FOREVER)),
                            '+' => Some((1, FOREVER)),
                            '?' => Some((0, 1)),
                            _ => self.bounds(start)?,
                        };
                        let Some((least, most)) = bounds else {
                            nodes.push(self.literal('{'));
                            problem = None;
                            continue;
                        };
                        if let Some(problem) = problem {
                            return err(start, problem);
                        }
                        let mode = if self.eat('?') {
                            Mode::Lazy
                        } else if self.eat('+') {
                            Mode::Possessive
                        } else {
                            Mode::Greedy
                        };
                        let node = Box::new(nodes.pop().expect("there is something to repeat"));
                        nodes.push(Node::Repeat { node, least, most, mode });
                        problem = Some("multiple repeat");
                        continue;
                    }
                    '.' if self.has(DOTALL) => Node::All,
                    '.' => Node::Any,
                    '^' if self.has(MULTILINE) => Node::At(At::LineStart),
                    '^' => Node::At(At::Start),
                    '$' if self.has(MULTILINE) => Node::At(At::LineEnd),
                    '$' => Node::At(At::End),
                    '[' => self.set(start)?,
                    '(' => match self.group(start)? {
                        Some(node) => node,
                        // A comment or flags, which leave no node.
                        None => continue,
                    },
                    '\\' => match self.escape(start, false)? {
                        Escape::Char(c) => self.literal(c),
                        Escape::Class(class, negated) => {
                            let classes = vec![(class, negated, self.has(ASCII))];
                            Node::Set(Box::new(Set { classes, folds: self.folds(), ..Set::default() }.finish()))
                        }
                        Escape::Node(node) => node,
                    },
                    c => self.literal(c),
                };
                problem = if let Node::At(_) = node { Some("nothing to repeat") } else { None };
                nodes.push(node);
            }
            Ok(if nodes.len() == 1 { nodes.remove(0) } else { Node::Sequence(nodes) })
        }

        fn number(&mut self) -> Option<usize> {
            let start = self.at;
            let mut value = 0usize;
            while let Some(digit) = self.peek().and_then(|c| c.to_digit(10)) {
                value = value.saturating_mul(10).saturating_add(digit as usize);
                self.at += 1;
            }
            (self.at > start).then_some(value)
        }

        /// What follows a `{`. `None` if it only stands for itself.
        fn bounds(&mut self, start: usize) -> Result<Option<(usize, usize)>> {
            let after = self.at;
            if self.peek() == Some('}') {
                return Ok(None);
            }
            let least = self.number();
            let most = if self.eat(',') { self.number() } else { Some(least.unwrap_or(0)) };
            if !self.eat('}') || least.is_none() && self.chars[after] != ',' {
                self.at = after;
                return Ok(None);
            }
            let (least, limit) = (least.unwrap_or(0), u32::MAX as usize);
            if least >= limit || most.is_some_and(|most| most >= limit) {
                return err(FOREVER, "OverflowError: the repetition number is too large");
            }
            let most = most.unwrap_or(FOREVER);
            if most < least {
                return err(start + 1, "min repeat greater than max repeat");
            }
            Ok(Some((least, most)))
        }

        fn hexadecimal(&mut self, start: usize, count: usize) -> Result<char> {
            let digits: String = self.chars[self.at..].iter().take(count).take_while(|c| c.is_ascii_hexdigit()).collect();
            self.at += digits.len();
            let escape: String = self.chars[start..self.at].iter().collect();
            if digits.len() != count {
                return err(start, format!("incomplete escape {escape}"));
            }
            let value = u32::from_str_radix(&digits, 16).expect("only digits");
            match char::from_u32(value) {
                Some(c) => Ok(c),
                None => err(start, format!("bad escape {escape}")),
            }
        }

        /// What follows a backslash.
        fn escape(&mut self, start: usize, in_set: bool) -> Result<Escape> {
            let Some(c) = self.peek() else { return err(start, "bad escape (end of pattern)") };
            self.at += 1;
            let ascii = self.has(ASCII);
            Ok(Escape::Char(match c {
                'd' => return Ok(Escape::Class(Class::Digit, false)),
                'D' => return Ok(Escape::Class(Class::Digit, true)),
                's' => return Ok(Escape::Class(Class::Space, false)),
                'S' => return Ok(Escape::Class(Class::Space, true)),
                'w' => return Ok(Escape::Class(Class::Word, false)),
                'W' => return Ok(Escape::Class(Class::Word, true)),
                'A' if !in_set => return Ok(Escape::Node(Node::At(At::Start))),
                'Z' if !in_set => return Ok(Escape::Node(Node::At(At::VeryEnd))),
                'b' if !in_set => return Ok(Escape::Node(Node::At(At::Boundary(ascii)))),
                'B' if !in_set => return Ok(Escape::Node(Node::At(At::NoBoundary(ascii)))),
                'a' => '\x07',
                'b' => '\x08',
                'f' => '\x0c',
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                'v' => '\x0b',
                'x' => self.hexadecimal(start, 2)?,
                'u' => self.hexadecimal(start, 4)?,
                'U' => self.hexadecimal(start, 8)?,
                '0'..='9' => {
                    let octal = |c: Option<&char>| c.and_then(|c| c.to_digit(8));
                    let (first, second) = (octal(self.chars.get(self.at)), octal(self.chars.get(self.at + 1)));
                    let value = c.to_digit(10).expect("a digit");
                    if c == '0' || in_set {
                        // Up to three octal digits.
                        if value > 7 {
                            return err(start, format!("bad escape \\{c}"));
                        }
                        let mut value = value;
                        for digit in [first, second.filter(|_| first.is_some())].into_iter().flatten() {
                            value = value * 8 + digit;
                            self.at += 1;
                        }
                        return self.octal(start, value).map(Escape::Char);
                    }
                    if let (Some(first), Some(second), true) = (first, second, value < 8) {
                        self.at += 2;
                        return self.octal(start, value * 64 + first * 8 + second).map(Escape::Char);
                    }
                    let mut group = value as usize;
                    if let Some(digit) = self.peek().and_then(|c| c.to_digit(10)) {
                        self.at += 1;
                        group = group * 10 + digit as usize;
                    }
                    return self.reference(group, start + 1, start).map(Escape::Node);
                }
                'N' => return err(start, "names of characters as in \\N{...} are not supported"),
                c if c.is_ascii_alphabetic() => return err(start, format!("bad escape \\{c}")),
                c => c,
            }))
        }

        fn octal(&self, start: usize, value: u32) -> Result<char> {
            if value > 0o377 {
                let escape: String = self.chars[start..self.at].iter().collect();
                return err(start, format!("octal escape value {escape} outside of range 0-0o377"));
            }
            Ok(char::from_u32(value).expect("a small number"))
        }

        /// The text of a group.
        fn reference(&mut self, group: usize, at: usize, open_at: usize) -> Result<Node> {
            match self.widths.get(group) {
                Some(Some(_)) if group > 0 => {}
                Some(None) => return err(open_at, "cannot refer to an open group"),
                _ => return err(at, format!("invalid group reference {group}")),
            }
            if self.behind.is_some_and(|first| group >= first) {
                return err(at, "cannot refer to group defined in the same lookbehind subpattern");
            }
            Ok(Node::Same(group, self.folds()))
        }

        /// What follows a `[`.
        fn set(&mut self, start: usize) -> Result<Node> {
            let mut set = Set { negated: self.eat('^'), folds: self.folds(), ..Set::default() };
            let first = self.at;
            loop {
                let from = self.at;
                let Some(c) = self.peek() else { return err(start, "unterminated character set") };
                self.at += 1;
                if c == ']' && from != first {
                    break;
                }
                let low = if c == '\\' { self.escape(from, true)? } else { Escape::Char(c) };
                let is_range = self.peek() == Some('-');
                if !is_range {
                    self.add(&mut set, low);
                    continue;
                }
                self.at += 1;
                let next = self.at;
                let Some(c) = self.peek() else { return err(start, "unterminated character set") };
                self.at += 1;
                if c == ']' {
                    self.add(&mut set, low);
                    self.add(&mut set, Escape::Char('-'));
                    break;
                }
                let high = if c == '\\' { self.escape(next, true)? } else { Escape::Char(c) };
                match (low, high) {
                    (Escape::Char(low), Escape::Char(high)) if low <= high => set.ranges.push((low as u32, high as u32)),
                    _ => {
                        let text: String = self.chars[from..self.at].iter().collect();
                        return err(from, format!("bad character range {text}"));
                    }
                }
            }
            Ok(Node::Set(Box::new(set.finish())))
        }

        fn add(&self, set: &mut Set, item: Escape) {
            match item {
                Escape::Char(c) => set.ranges.push((c as u32, c as u32)),
                Escape::Class(class, negated) => set.classes.push((class, negated, self.has(ASCII))),
                Escape::Node(_) => unreachable!("not in a set"),
            }
        }

        /// A name that ends with a certain character.
        fn name(&mut self, end: char) -> Result<String> {
            let start = self.at;
            let what = "missing group name";
            let Some(len) = self.chars[start..].iter().position(|c| *c == end) else {
                if start == self.chars.len() {
                    return err(start, what);
                }
                return err(start, format!("missing {end}, unterminated name"));
            };
            if len == 0 {
                return err(start, what);
            }
            self.at += len + 1;
            Ok(self.chars[start..start + len].iter().collect())
        }

        fn is_name(name: &str) -> bool {
            name.chars().enumerate().all(|(i, c)| c == '_' || c.is_alphabetic() || i > 0 && is_word(c))
        }

        /// What follows a `(`. `None` for comments and flags.
        fn group(&mut self, start: usize) -> Result<Option<Node>> {
            let unknown = |parser: &Self, end: usize| {
            // An escape counts as one character.
            let end = if parser.chars.get(end - 1) == Some(&'\\') { end + 1 } else { end };
                let text: String = parser.chars[start + 1..end.min(parser.chars.len())].iter().collect();
                err(start + 1, format!("unknown extension {text}"))
            };
            if !self.eat('?') {
                return self.numbered(start, None).map(Some);
            }
            let Some(c) = self.peek() else { return err(self.at, "unexpected end of pattern") };
            self.at += 1;
            Ok(Some(match c {
                ':' => Node::Plain(Box::new(self.closed(start)?)),
                '>' => Node::Atomic(Box::new(self.closed(start)?)),
                '=' | '!' => Node::Look { node: Box::new(self.closed(start)?), ahead: true, negated: c == '!' },
                '#' => {
                    while !self.eat(')') {
                        if self.peek().is_none() {
                            return err(start, "missing ), unterminated comment");
                        }
                        self.at += 1;
                    }
                    return Ok(None);
                }
                'P' => match self.peek() {
                    Some('<') => {
                        self.at += 1;
                        let at = self.at;
                        let name = self.name('>')?;
                        if !Self::is_name(&name) {
                            return err(at, format!("bad character in group name {}", quoted(&name)));
                        }
                        return self.numbered(start, Some((name, at))).map(Some);
                    }
                    Some('=') => {
                        self.at += 1;
                        let at = self.at;
                        let name = self.name(')')?;
                        if !Self::is_name(&name) {
                            return err(at, format!("bad character in group name {}", quoted(&name)));
                        }
                        let Some(group) = self.names.iter().find(|(known, _)| *known == name).map(|(_, group)| *group) else {
                            return err(at, format!("unknown group name {}", quoted(&name)));
                        };
                        self.reference(group, at, at)?
                    }
                    Some(_) => return unknown(self, self.at + 1),
                    None => return err(self.at, "unexpected end of pattern"),
                },
                '<' => {
                    let Some(kind) = self.peek() else { return err(self.at, "unexpected end of pattern") };
                    if kind != '=' && kind != '!' {
                        return unknown(self, self.at + 1);
                    }
                    self.at += 1;
                    let around = self.behind;
                    self.behind = around.or(Some(self.widths.len()));
                    let node = self.closed(start)?;
                    self.behind = around;
                    Node::Look { node: Box::new(node), ahead: false, negated: kind == '!' }
                }
                '(' => {
                    let at = self.at;
                    let name = self.name(')')?;
                    let group = if name.bytes().all(|c| c.is_ascii_digit()) {
                        let group: usize = name.parse().unwrap_or(FOREVER);
                        if group == 0 {
                            return err(at, "bad group number");
                        }
                        self.checks.push((group, at));
                        group
                    } else if !Self::is_name(&name) {
                        return err(at, format!("bad character in group name {}", quoted(&name)));
                    } else {
                        let Some(known) = self.names.iter().find(|(known, _)| *known == name) else {
                            return err(at, format!("unknown group name {}", quoted(&name)));
                        };
                        known.1
                    };
                    let known = self.widths.get(group);
                    if self.behind.is_some() && !matches!(known, Some(Some(_))) {
                        return err(self.at, "cannot refer to an open group");
                    }
                    if self.behind.is_some_and(|first| group >= first) {
                        return err(at, "cannot refer to group defined in the same lookbehind subpattern");
                    }
                    if let Some(None) = known {
                        // In CPython, this depends on what was tried before.
                        return err(at, "a condition about the group that it is in is not supported");
                    }
                    let yes = self.sequence()?;
                    let no = if self.eat('|') { self.sequence()? } else { Node::Sequence(Vec::new()) };
                    if self.peek() == Some('|') {
                        return err(self.at, "conditional backref with more than two branches");
                    }
                    if !self.eat(')') {
                        return err(start, "missing ), unterminated subpattern");
                    }
                    Node::If { group, yes: Box::new(yes), no: Box::new(no) }
                }
                c if c == '-' || c == 'L' || flag(c).is_some() => {
                    self.at -= 1;
                    return self.set_flags(start);
                }
                _ => return unknown(self, self.at),
            }))
        }

        /// The rest of a group up to its `)`.
        fn closed(&mut self, start: usize) -> Result<Node> {
            // Flags in a group end with it.
            let flags = self.flags;
            let node = self.either()?;
            self.flags = flags;
            if !self.eat(')') {
                return err(start, "missing ), unterminated subpattern");
            }
            Ok(node)
        }

        fn numbered(&mut self, start: usize, name: Option<(String, usize)>) -> Result<Node> {
            let group = self.widths.len();
            self.widths.push(None);
            if let Some((name, at)) = name {
                if let Some((_, other)) = self.names.iter().find(|(known, _)| *known == name) {
                    return err(at, format!("redefinition of group name {} as group {group}; was group {other}", quoted(&name)));
                }
                self.names.push((name, group));
            }
            let node = self.closed(start)?;
            let widths: Vec<_> = self.widths.iter().map(|width| width.unwrap_or((0, FOREVER))).collect();
            self.widths[group] = Some(node.width(&widths));
            Ok(Node::Group(group, Box::new(node)))
        }

        /// `(?i)` at the start of the pattern, or `(?i-m:...)`.
        fn set_flags(&mut self, start: usize) -> Result<Option<Node>> {
            let (mut on, mut off) = (0, 0);
            let mut removing = false;
            loop {
                let Some(c) = self.peek() else {
                    return err(self.at, if removing && off == 0 { "missing flag" } else { "missing -, : or )" });
                };
                let at = self.at;
                self.at += 1;
                match c {
                    ')' if !removing => {
                        if !self.only_flags_before(start) {
                            return err(start, "global flags not at the start of the expression");
                        }
                        self.flags |= on;
                        return Ok(None);
                    }
                    ':' if !removing || off != 0 => break,
                    '-' if !removing => removing = true,
                    'L' => return err(at, "bad inline flags: cannot use 'L' flag with a str pattern"),
                    c => {
                        let Some(flag) = flag(c) else {
                            let missing = if removing && off == 0 { "missing flag" } else { "missing -, : or )" };
                            return err(at, if c.is_ascii_alphabetic() { "unknown flag" } else { missing });
                        };
                        if removing && flag & (ASCII | UNICODE) != 0 {
                            return err(self.at, "bad inline flags: cannot turn off flags 'a', 'u' and 'L'");
                        }
                        if removing {
                            off |= flag;
                        } else {
                            on |= flag;
                        }
                    }
                }
            }
            if on & off != 0 {
                return err(self.at - 1, "bad inline flags: flag turned on and off");
            }
            let before = self.flags;
            if on & ASCII != 0 {
                self.flags &= !UNICODE;
            }
            if on & UNICODE != 0 {
                self.flags &= !ASCII;
            }
            self.flags = (self.flags | on) & !off;
            let node = self.closed(start)?;
            self.flags = before;
            Ok(Some(Node::Plain(Box::new(node))))
        }

        /// Whether there are only other flags, and blanks, before a place.
        fn only_flags_before(&self, end: usize) -> bool {
            let mut at = 0;
            while at < end {
                let rest = &self.chars[at..end];
                if self.has(VERBOSE) && rest[0].is_ascii_whitespace() {
                    at += 1;
                } else if rest.starts_with(&['(', '?']) {
                    let Some(len) = rest.iter().position(|c| *c == ')') else { return false };
                    if !rest[2..len].iter().all(|c| flag(*c).is_some()) {
                        return false;
                    }
                    at += len + 1;
                } else {
                    return false;
                }
            }
            true
        }
    }

    /// The tree of a pattern with its flags, and the names and widths of its groups.
    struct Tree {
        node: Node,
        flags: i64,
        names: Vec<(String, usize)>,
        widths: Vec<(usize, usize)>,
    }

    fn parse(pattern: &str, flags: i64) -> Result<Tree> {
        let chars: Vec<char> = pattern.chars().collect();
        if flags & ASCII != 0 && flags & UNICODE != 0 {
            return err(FOREVER, "ValueError: ASCII and UNICODE flags are incompatible");
        }
        let mut flags = flags;
        // Flags at the start count for the pattern as a whole.
        loop {
            let mut parser = Parser {
                chars: &chars, at: 0, flags, names: Vec::new(), widths: vec![None], behind: None, depth: 0, checks: Vec::new(),
            };
            let node = parser.either()?;
            if parser.at < chars.len() {
                return err(parser.at, "unbalanced parenthesis");
            }
            if chars.iter().rev().take_while(|c| **c == '\\').count() % 2 == 1 {
                // In a comment.
                return err(chars.len() - 1, "bad escape (end of pattern)");
            }
            if let Some((group, at)) = parser.checks.iter().find(|(group, _)| *group >= parser.widths.len()) {
                return err(*at, format!("invalid group reference {group}"));
            }
            if parser.flags & VERBOSE != flags & VERBOSE {
                // Blanks before the flag have no meaning either.
                flags = parser.flags;
                continue;
            }
            if parser.flags & ASCII == 0 {
                parser.flags |= UNICODE;
            }
            let widths = parser.widths.iter().map(|width| width.unwrap_or((0, FOREVER))).collect();
            return Ok(Tree { node, flags: parser.flags, names: parser.names, widths });
        }
    }

    /// The number of groups in a pattern, and whether a match can leave some of
    /// them out. `None` if it is not valid.
    #[allow(dead_code)]
    pub fn shape(pattern: &str, flags: i64) -> Option<(usize, bool)> {
        let tree = parse(pattern, flags).ok()?;
        Some((tree.widths.len() - 1, tree.node.can_miss(false)))
    }

    // ---- Instructions ----

    #[derive(Clone)]
    enum Op {
        Char(char),
        Any,
        All,
        Set(usize),
        At(At),
        /// Goes on at the first place, and if that fails at the second.
        Split(usize, usize),
        Jump(usize),
        /// Stores the position.
        Open(usize),
        Close(usize),
        /// Repeats the next instruction, which is one character.
        Many { least: usize, most: usize, lazy: bool },
        /// Before a loop whose parts can be empty: no round has started.
        Enter(usize),
        /// Such a loop starts another round only if the last one was not empty.
        /// The slot holds where that started.
        Again { slot: usize, exit: usize, lazy: bool },
        /// A loop that counts its rounds in the slot after `slot`.
        Count { slot: usize, least: usize, most: usize, exit: usize, lazy: bool },
        /// Runs what follows up to `Done`, and goes on at `next`. A lookbehind
        /// starts `back` characters earlier.
        Look { next: usize, negated: bool, back: usize },
        Atomic(usize),
        Same(usize, Option<bool>),
        If(usize, usize),
        Done,
    }

    pub struct Program {
        ops: Vec<Op>,
        sets: Vec<Set>,
        pub groups: usize,
        pub flags: i64,
        pub names: Vec<(String, usize)>,
        /// The number of slots: two for each group, one for the last group, and
        /// those of the loops.
        slots: usize,
        /// The slots with the starts of rounds.
        rounds: Vec<usize>,
        /// Other slots that decide what happens: those of groups that the pattern
        /// refers to, and the numbers of rounds.
        relevant: Vec<usize>,
        /// The characters below 256 that a match can start with.
        starts: Option<Box<[bool; 256]>>,
        /// Whether a match can only be at the start of the text.
        only_at_start: bool,
    }

    struct Builder {
        ops: Vec<Op>,
        sets: Vec<Set>,
        slots: usize,
        rounds: Vec<usize>,
        relevant: Vec<usize>,
        widths: Vec<(usize, usize)>,
    }

    impl Builder {
        fn push(&mut self, op: Op) -> usize {
            self.ops.push(op);
            self.ops.len() - 1
        }

        fn add(&mut self, node: &Node) -> Result<()> {
            match node {
                Node::Char(c) => drop(self.push(Op::Char(*c))),
                Node::Any => drop(self.push(Op::Any)),
                Node::All => drop(self.push(Op::All)),
                Node::Set(set) => {
                    self.sets.push((**set).clone());
                    self.push(Op::Set(self.sets.len() - 1));
                }
                Node::At(at) => drop(self.push(Op::At(*at))),
                Node::Group(group, node) => {
                    self.push(Op::Open(*group));
                    self.add(node)?;
                    self.push(Op::Close(*group));
                }
                Node::Plain(node) => self.add(node)?,
                Node::Sequence(nodes) => nodes.iter().try_for_each(|node| self.add(node))?,
                Node::Either(nodes) => {
                    let mut ends = Vec::new();
                    for (i, node) in nodes.iter().enumerate() {
                        if i + 1 == nodes.len() {
                            self.add(node)?;
                            break;
                        }
                        let split = self.push(Op::Done);
                        self.add(node)?;
                        ends.push(self.push(Op::Done));
                        self.ops[split] = Op::Split(split + 1, self.ops.len());
                    }
                    for end in ends {
                        self.ops[end] = Op::Jump(self.ops.len());
                    }
                }
                Node::Repeat { node, least, most, mode: Mode::Possessive } => {
                    let atomic = self.push(Op::Done);
                    self.repeat(node, *least, *most, false)?;
                    self.push(Op::Done);
                    self.ops[atomic] = Op::Atomic(self.ops.len());
                }
                Node::Repeat { node, least, most, mode } => self.repeat(node, *least, *most, *mode == Mode::Lazy)?,
                Node::Look { node, ahead, negated } => {
                    let (low, high) = node.width(&self.widths);
                    if !ahead && low != high {
                        return err(FOREVER, "look-behind requires fixed-width pattern");
                    }
                    let look = self.push(Op::Done);
                    self.add(node)?;
                    self.push(Op::Done);
                    self.ops[look] = Op::Look { next: self.ops.len(), negated: *negated, back: if *ahead { 0 } else { low } };
                }
                Node::Atomic(node) => {
                    let atomic = self.push(Op::Done);
                    self.add(node)?;
                    self.push(Op::Done);
                    self.ops[atomic] = Op::Atomic(self.ops.len());
                }
                Node::Same(group, folds) => {
                    self.relevant.extend([2 * group, 2 * group + 1]);
                    self.push(Op::Same(*group, *folds));
                }
                Node::If { group, yes, no } => {
                    self.relevant.extend([2 * group, 2 * group + 1]);
                    let start = self.push(Op::Done);
                    self.add(yes)?;
                    let end = self.push(Op::Done);
                    self.ops[start] = Op::If(*group, self.ops.len());
                    self.add(no)?;
                    self.ops[end] = Op::Jump(self.ops.len());
                }
            }
            Ok(())
        }

        fn repeat(&mut self, node: &Node, least: usize, most: usize, lazy: bool) -> Result<()> {
            if node.is_single() {
                self.push(Op::Many { least, most, lazy });
                return self.add(node);
            }
            let can_be_empty = node.width(&self.widths).0 == 0;
            let first = self.ops.len();
            let (slots, rounds) = (self.slots, self.rounds.len());
            // Try to write out all rounds.
            let copies = if most == FOREVER { least.saturating_add(1) } else { most };
            let slot = self.slots;
            self.slots += 2;
            if can_be_empty {
                self.rounds.push(slot);
            }
            let mut exits = Vec::new();
            let mut fits = true;
            for round in 0..copies {
                if self.ops.len() - first > MOST_COPIED {
                    fits = false;
                    break;
                }
                if round == least && can_be_empty {
                    self.push(Op::Enter(slot));
                }
                if round >= least {
                    exits.push(self.push(Op::Done));
                }
                self.add(node)?;
            }
            if fits {
                if most == FOREVER {
                    let start = *exits.last().expect("there is a last round");
                    self.push(Op::Jump(start));
                }
                let exit = self.ops.len();
                for at in exits {
                    self.ops[at] = match (can_be_empty, lazy) {
                        (true, _) => Op::Again { slot, exit, lazy },
                        (_, false) => Op::Split(at + 1, exit),
                        (_, true) => Op::Split(exit, at + 1),
                    };
                }
                return Ok(());
            }
            self.ops.truncate(first);
            self.slots = slots + 2;
            self.rounds.truncate(rounds);
            self.rounds.push(slot);
            self.relevant.push(slot + 1);
            self.push(Op::Enter(slot));
            let start = self.push(Op::Done);
            self.add(node)?;
            self.push(Op::Jump(start));
            self.ops[start] = Op::Count { slot, least, most, exit: self.ops.len(), lazy };
            Ok(())
        }
    }

    pub fn compile(pattern: &str, flags: i64) -> Result<Program> {
        let tree = parse(pattern, flags)?;
        let groups = tree.widths.len() - 1;
        let mut builder = Builder {
            ops: Vec::new(),
            sets: Vec::new(),
            slots: 2 * groups + 3,
            rounds: Vec::new(),
            relevant: Vec::new(),
            widths: tree.widths,
        };
        builder.add(&tree.node)?;
        builder.push(Op::Done);
        builder.relevant.sort_unstable();
        builder.relevant.dedup();
        let mut starts = Box::new([false; 256]);
        let can_be_empty = tree.node.starts(&mut starts);
        let only_at_start = matches!(builder.ops[0], Op::At(At::Start));
        Ok(Program {
            ops: builder.ops,
            sets: builder.sets,
            groups,
            flags: tree.flags,
            names: tree.names,
            slots: builder.slots,
            rounds: builder.rounds,
            relevant: builder.relevant,
            starts: (!can_be_empty).then_some(starts),
            only_at_start,
        })
    }

    // ---- Matching ----

    /// Text whose characters can be read by index.
    pub trait Text: Copy {
        fn len(self) -> usize;
        fn get(self, at: usize) -> char;
    }

    impl Text for &[u8] {
        fn len(self) -> usize {
            <[u8]>::len(self)
        }
        fn get(self, at: usize) -> char {
            self[at] as char
        }
    }

    impl Text for &[char] {
        fn len(self) -> usize {
            <[char]>::len(self)
        }
        fn get(self, at: usize) -> char {
            self[at]
        }
    }

    const NOWHERE: usize = usize::MAX;

    /// What to do when something fails.
    enum Frame {
        Try { op: usize, at: usize },
        /// Gives a slot its old value back.
        Slot { slot: usize, old: usize },
        /// A greedy repeat gives back one character, down to `low`.
        Less { op: usize, low: usize, at: usize },
        /// A lazy one takes one more, `left` times at most.
        More { op: usize, at: usize, left: usize },
    }

    /// The places from where a match was already tried. A second try would fail
    /// in the same way, and leaving it out makes sure that matching ends in a
    /// reasonable time. Only used once a match takes long.
    enum Seen {
        Bits(Vec<u64>),
        Set(HashSet<u64>),
        /// With the values of the relevant slots.
        Full(HashSet<Box<[usize]>>),
    }

    /// The steps before the places are stored.
    const PATIENCE: usize = 20_000;
    const MOST_BITS: u64 = 1 << 28;
    const MOST_SEEN: usize = 1 << 22;
    const MOST_FULL: usize = 1 << 20;

    impl Seen {
        /// Returns whether the place is new.
        fn insert<T: Text>(&mut self, matcher: &Matcher<T>, op: usize, at: usize) -> bool {
            let place = match self {
                Seen::Full(set) => {
                    let place = matcher.full_place(op, at);
                    return if set.len() < MOST_FULL { set.insert(place) } else { !set.contains(&place) };
                }
                _ => matcher.place(op, at),
            };
            match self {
                Seen::Bits(bits) => {
                    let (word, bit) = (&mut bits[place as usize / 64], 1 << (place % 64));
                    let is_new = *word & bit == 0;
                    *word |= bit;
                    is_new
                }
                Seen::Set(set) if set.len() < MOST_SEEN => set.insert(place),
                Seen::Set(set) => !set.contains(&place),
                Seen::Full(_) => unreachable!("is above"),
            }
        }
    }

    #[derive(Clone, Copy, PartialEq)]
    pub enum Goal {
        /// At the start of the range.
        Match,
        Full,
        Search,
    }

    pub struct Matcher<'p, T> {
        program: &'p Program,
        text: T,
        slots: Vec<usize>,
        stack: Vec<Frame>,
        /// Whether the match has to reach the end.
        full: bool,
        /// Where a match must not be empty.
        not_empty_at: usize,
    }

    impl<'p, T: Text> Matcher<'p, T> {
        pub fn new(program: &'p Program, text: T) -> Matcher<'p, T> {
            Matcher { program, text, slots: vec![NOWHERE; program.slots], stack: Vec::with_capacity(16), full: false, not_empty_at: NOWHERE }
        }

        /// Finds a match from a position on. Then `spans` has its groups.
        pub fn find(&mut self, from: usize, goal: Goal, not_empty_at: usize) -> bool {
            self.full = goal == Goal::Full;
            self.not_empty_at = not_empty_at;
            let (mut steps, mut seen) = (0, None);
            let len = self.text.len();
            let mut start = from;
            while start <= len {
                if let (Some(starts), true) = (&self.program.starts, goal == Goal::Search) {
                    while start < len && starts.get(self.text.get(start) as usize) == Some(&false) {
                        start += 1;
                    }
                    if start == len {
                        return false;
                    }
                }
                self.stack.clear();
                self.slots.fill(NOWHERE);
                if let Some(end) = self.run(0, start, true, &mut steps, &mut seen) {
                    self.slots[0] = start;
                    self.slots[1] = end;
                    return true;
                }
                if goal != Goal::Search || self.program.only_at_start {
                    return false;
                }
                start += 1;
            }
            false
        }

        /// The start and end of all groups, and the group that ended last. -1
        /// stands for none.
        pub fn push_spans(&self, out: &mut Vec<i64>) {
            for group in 0..=self.program.groups {
                let (start, end) = (self.slots[2 * group], self.slots[2 * group + 1]);
                let found = start != NOWHERE && end != NOWHERE;
                out.extend(if found { [start as i64, end as i64] } else { [-1, -1] });
            }
            let last = self.slots[2 * self.program.groups + 2];
            out.push(if last == NOWHERE { -1 } else { last as i64 });
        }

        pub fn groups(&self) -> usize {
            self.program.groups
        }

        pub fn span(&self, group: usize) -> Option<(usize, usize)> {
            let (start, end) = (self.slots[2 * group], self.slots[2 * group + 1]);
            (start != NOWHERE && end != NOWHERE).then_some((start, end))
        }

        fn store(&mut self, slot: usize, value: usize) {
            self.stack.push(Frame::Slot { slot, old: self.slots[slot] });
            self.slots[slot] = value;
        }

        fn is_word(&self, at: usize, ascii: bool) -> bool {
            at < self.text.len() && Class::Word.has(self.text.get(at), ascii)
        }

        fn is_at(&self, what: At, at: usize) -> bool {
            let len = self.text.len();
            match what {
                At::Start => at == 0,
                At::LineStart => at == 0 || self.text.get(at - 1) == '\n',
                At::End => at == len || at + 1 == len && self.text.get(at) == '\n',
                At::LineEnd => at == len || self.text.get(at) == '\n',
                At::VeryEnd => at == len,
                At::Boundary(ascii) => (at > 0 && self.is_word(at - 1, ascii)) != self.is_word(at, ascii),
                At::NoBoundary(ascii) => len > 0 && (at > 0 && self.is_word(at - 1, ascii)) == self.is_word(at, ascii),
            }
        }

        fn fits(&self, op: usize, at: usize) -> bool {
            at < self.text.len() && {
                let c = self.text.get(at);
                match &self.program.ops[op] {
                    Op::Char(wanted) => c == *wanted,
                    Op::Any => c != '\n',
                    Op::All => true,
                    Op::Set(set) => self.program.sets[*set].has(c),
                    _ => unreachable!("not a character"),
                }
            }
        }

        fn new_seen(&self) -> Seen {
            if !self.program.relevant.is_empty() || self.program.rounds.len() > 16 {
                return Seen::Full(HashSet::new());
            }
            let most = (self.program.ops.len() as u64) << self.program.rounds.len() as u64;
            match most.checked_mul(self.text.len() as u64 + 1) {
                Some(most) if most <= MOST_BITS => Seen::Bits(vec![0; most as usize / 64 + 1]),
                _ => Seen::Set(HashSet::new()),
            }
        }

        /// A number for the instruction, the position, and which loops are in a
        /// round that started here.
        fn place(&self, op: usize, at: usize) -> u64 {
            let rounds = &self.program.rounds;
            let started = rounds.iter().fold(0, |bits, slot| bits << 1 | (self.slots[*slot] == at) as u64);
            ((op as u64) << rounds.len() | started) * (self.text.len() as u64 + 1) + at as u64
        }

        fn full_place(&self, op: usize, at: usize) -> Box<[usize]> {
            let rounds = self.program.rounds.iter().map(|slot| (self.slots[*slot] == at) as usize);
            let relevant = self.program.relevant.iter().map(|slot| self.slots[*slot]);
            [op, at].into_iter().chain(rounds).chain(relevant).collect()
        }

        /// Runs instructions up to `Done` and returns the position. If that fails,
        /// all slots are as before.
        fn run(&mut self, op: usize, at: usize, outside: bool, steps: &mut usize, seen: &mut Option<Seen>) -> Option<usize> {
            let program = self.program;
            let base = self.stack.len();
            let (mut op, mut at) = (op, at);
            loop {
                let fine = match &program.ops[op] {
                    Op::Char(_) | Op::Any | Op::All | Op::Set(_) => {
                        let fits = self.fits(op, at);
                        op += 1;
                        at += 1;
                        fits
                    }
                    Op::At(what) => {
                        op += 1;
                        self.is_at(*what, at)
                    }
                    Op::Jump(to) => {
                        op = *to;
                        true
                    }
                    Op::Open(group) => {
                        self.store(2 * group, at);
                        op += 1;
                        true
                    }
                    Op::Close(group) => {
                        self.store(2 * group + 1, at);
                        self.store(2 * program.groups + 2, *group);
                        op += 1;
                        true
                    }
                    Op::Enter(slot) => {
                        self.store(*slot, NOWHERE);
                        self.store(slot + 1, 0);
                        op += 1;
                        true
                    }
                    Op::Same(group, folds) => {
                        op += 1;
                        match self.span(*group) {
                            None => false,
                            Some((start, end)) => {
                                let len = end - start;
                                let same = |a: char, b: char| match folds {
                                    None => a == b,
                                    Some(ascii) => a == b || fold(a, *ascii) == fold(b, *ascii),
                                };
                                let fits = at + len <= self.text.len()
                                    && (0..len).all(|i| same(self.text.get(start + i), self.text.get(at + i)));
                                at += len;
                                fits
                            }
                        }
                    }
                    Op::If(group, no) => {
                        op = if self.span(*group).is_some() { op + 1 } else { *no };
                        true
                    }
                    Op::Done => {
                        let wrong = outside && (self.full && at != self.text.len() || at == self.not_empty_at);
                        if !wrong {
                            return Some(at);
                        }
                        false
                    }
                    Op::Look { next, negated, back } => {
                        let start = self.stack.len();
                        let found = at >= *back && self.run(op + 1, at - back, false, &mut 0, &mut None).is_some();
                        if found && *negated {
                            while self.stack.len() > start {
                                if let Some(Frame::Slot { slot, old }) = self.stack.pop() {
                                    self.slots[slot] = old;
                                }
                            }
                        } else if found {
                            self.settle(start);
                        }
                        op = *next;
                        found != *negated
                    }
                    Op::Atomic(next) => {
                        let start = self.stack.len();
                        let end = self.run(op + 1, at, false, &mut 0, &mut None);
                        self.settle(start);
                        op = *next;
                        at = end.unwrap_or(at);
                        end.is_some()
                    }
                    choice => {
                        *steps += 1;
                        if *steps > PATIENCE && seen.is_none() {
                            *seen = Some(self.new_seen());
                        }
                        let is_new = match seen {
                            Some(seen) => seen.insert(self, op, at),
                            None => true,
                        };
                        is_new && match choice {
                            Op::Split(first, second) => {
                                self.stack.push(Frame::Try { op: *second, at });
                                op = *first;
                                true
                            }
                            Op::Again { slot, exit, lazy } => {
                                let (slot, exit) = (*slot, *exit);
                                if self.slots[slot] == at {
                                    op = exit;
                                } else if *lazy {
                                    // The round starts when the exit has failed.
                                    self.stack.push(Frame::More { op, at, left: 0 });
                                    op = exit;
                                } else {
                                    self.stack.push(Frame::Try { op: exit, at });
                                    self.store(slot, at);
                                    op += 1;
                                }
                                true
                            }
                            Op::Count { slot, least, most, exit, lazy } => {
                                let (slot, exit, count) = (*slot, *exit, self.slots[slot + 1]);
                                if count < *least {
                                    self.store(slot + 1, count + 1);
                                    op += 1;
                                } else if count >= *most || self.slots[slot] == at {
                                    op = exit;
                                } else if *lazy {
                                    self.stack.push(Frame::More { op, at, left: 0 });
                                    op = exit;
                                } else {
                                    self.stack.push(Frame::Try { op: exit, at });
                                    self.store(slot, at);
                                    self.store(slot + 1, count + 1);
                                    op += 1;
                                }
                                true
                            }
                            Op::Many { least, most, lazy } => {
                                let wanted = if *lazy { *least } else { *most };
                                let mut end = at;
                                while end - at < wanted && self.fits(op + 1, end) {
                                    end += 1;
                                }
                                let low = at.saturating_add(*least);
                                if end >= low {
                                    if *lazy && most > least {
                                        self.stack.push(Frame::More { op, at: end, left: most - least });
                                    } else if !*lazy && end > low {
                                        self.stack.push(Frame::Less { op, low, at: end });
                                    }
                                    op += 2;
                                    at = end;
                                    true
                                } else {
                                    false
                                }
                            }
                            _ => unreachable!("all others are above"),
                        }
                    }
                };
                if fine {
                    continue;
                }
                // Go back to the last choice.
                loop {
                    if self.stack.len() == base {
                        return None;
                    }
                    match self.stack.pop().expect("checked") {
                        Frame::Slot { slot, old } => self.slots[slot] = old,
                        Frame::Try { op: next, at: place } => {
                            (op, at) = (next, place);
                            break;
                        }
                        Frame::Less { op: many, low, at: end } => {
                            at = end - 1;
                            if at > low {
                                self.stack.push(Frame::Less { op: many, low, at });
                            }
                            op = many + 2;
                            break;
                        }
                        Frame::More { op: many, at: end, left } => match &program.ops[many] {
                            Op::Many { .. } => {
                                if self.fits(many + 1, end) {
                                    at = end + 1;
                                    if left > 1 {
                                        self.stack.push(Frame::More { op: many, at, left: if left == FOREVER { left } else { left - 1 } });
                                    }
                                    op = many + 2;
                                    break;
                                }
                            }
                            Op::Again { slot, .. } => {
                                self.store(*slot, end);
                                (op, at) = (many + 1, end);
                                break;
                            }
                            Op::Count { slot, .. } => {
                                self.store(*slot, end);
                                self.store(slot + 1, self.slots[slot + 1] + 1);
                                (op, at) = (many + 1, end);
                                break;
                            }
                            _ => unreachable!("only loops are lazy"),
                        },
                    }
                }
            }
        }

        /// Gives up the choices since a height of the stack, but not what is needed
        /// to restore the slots.
        fn settle(&mut self, start: usize) {
            let mut kept = start;
            for i in start..self.stack.len() {
                if let Frame::Slot { .. } = self.stack[i] {
                    self.stack.swap(kept, i);
                    kept += 1;
                }
            }
            self.stack.truncate(kept);
        }
    }

    // ---- Templates ----

    /// The parts of a replacement: text, and groups by number.
    pub enum Part {
        Text(String),
        Group(usize),
    }

    pub fn template(program: &Program, text: &str) -> Result<Vec<Part>> {
        let chars: Vec<char> = text.chars().collect();
        let mut parts = Vec::new();
        let mut plain = String::new();
        let mut at = 0;
        while at < chars.len() {
            let start = at;
            at += 1;
            if chars[start] != '\\' {
                plain.push(chars[start]);
                continue;
            }
            let Some(c) = chars.get(at).copied() else { return err(start, "bad escape (end of pattern)") };
            at += 1;
            let group = match c {
                'g' => {
                    if chars.get(at) != Some(&'<') {
                        return err(at, "missing <");
                    }
                    at += 1;
                    let Some(len) = chars[at..].iter().position(|c| *c == '>') else {
                        return err(at, if at == chars.len() { "missing group name" } else { "missing >, unterminated name" });
                    };
                    if len == 0 {
                        return err(at, "missing group name");
                    }
                    let name: String = chars[at..at + len].iter().collect();
                    let place = at;
                    at += len + 1;
                    if name.bytes().all(|c| c.is_ascii_digit()) {
                        let group: usize = name.parse().unwrap_or(FOREVER);
                        if group > program.groups {
                            return err(place, format!("invalid group reference {group}"));
                        }
                        group
                    } else if !Parser::is_name(&name) {
                        return err(place, format!("bad character in group name {}", quoted(&name)));
                    } else {
                        let Some((_, group)) = program.names.iter().find(|(known, _)| *known == name) else {
                            return err(FOREVER, format!("IndexError: unknown group name {}", quoted(&name)));
                        };
                        *group
                    }
                }
                '0'..='9' => {
                    let digit = |at: usize, base: u32| chars.get(at).and_then(|c| c.to_digit(base));
                    let value = c.to_digit(10).expect("a digit");
                    let code = if c == '0' {
                        let mut code = 0;
                        for _ in 0..2 {
                            if let Some(digit) = digit(at, 8) {
                                code = code * 8 + digit;
                                at += 1;
                            } else {
                                break;
                            }
                        }
                        Some(code)
                    } else if let (true, Some(second), Some(third)) = (value < 8, digit(at, 8), digit(at + 1, 8)) {
                        at += 2;
                        Some(value * 64 + second * 8 + third)
                    } else {
                        None
                    };
                    if let Some(code) = code {
                        if code > 0o377 {
                            let escape: String = chars[start..at].iter().collect();
                            return err(start, format!("octal escape value {escape} outside of range 0-0o377"));
                        }
                        plain.push(char::from_u32(code).expect("a small number"));
                        continue;
                    }
                    let mut group = value as usize;
                    if let Some(second) = digit(at, 10) {
                        group = group * 10 + second as usize;
                        at += 1;
                    }
                    if group > program.groups {
                        return err(start + 1, format!("invalid group reference {group}"));
                    }
                    group
                }
                _ => {
                    if c != '\\' && !c.is_ascii_alphabetic() {
                        // Both characters stay.
                        plain.push('\\');
                    }
                    plain.push(match c {
                        'a' => '\x07',
                        'b' => '\x08',
                        'f' => '\x0c',
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        'v' => '\x0b',
                        '\\' => '\\',
                        c if c.is_ascii_alphabetic() => return err(start, format!("bad escape \\{c}")),
                        c => c,
                    });
                    continue;
                }
            };
            if !plain.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut plain)));
            }
            parts.push(Part::Group(group));
        }
        if !plain.is_empty() {
            parts.push(Part::Text(plain));
        }
        Ok(parts)
    }

    /// What the program has compiled. It is kept until the end.
    #[derive(Default)]
    pub struct Patterns {
        pub all: Vec<&'static Program>,
        /// By the text and the flags.
        pub known: HashMap<(String, i64), usize>,
        pub templates: Vec<&'static [Part]>,
        pub known_templates: HashMap<(usize, String), usize>,
        /// The last error and its place, or -1.
        pub error: (String, i64),
        /// How many parts the last replacement replaced.
        pub replaced: i64,
        /// The last text that is not ASCII, with its characters.
        pub decoded: (String, Vec<char>),
    }
}
