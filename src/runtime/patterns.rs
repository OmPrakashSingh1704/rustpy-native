
// ---- The module `re`, see also `regex.rs` ----

fn is_decimal(c: char) -> bool {
    decimal_value(c).is_some()
}

/// Whether `\w` matches a character other than an underscore.
fn is_word(c: char) -> bool {
    is_in(&ALPHANUMERIC, c)
}

struct PatternsCell(std::cell::UnsafeCell<Option<regex::Patterns>>);
// The program has one thread.
unsafe impl Sync for PatternsCell {}
static PATTERNS: PatternsCell = PatternsCell(std::cell::UnsafeCell::new(None));

fn patterns() -> &'static mut regex::Patterns {
    unsafe { (*PATTERNS.0.get()).get_or_insert_with(Default::default) }
}

/// Keeps an error for the library, or raises it if it has a class.
fn pattern_error(error: regex::Error, line: i64) -> i64 {
    let has_class = ["ValueError: ", "OverflowError: ", "IndexError: "].iter().any(|class| error.message.starts_with(class));
    if has_class {
        return raise(line, &error.message);
    }
    patterns().error = (error.message, if error.at == usize::MAX { -1 } else { error.at as i64 });
    -1
}

#[no_mangle]
pub unsafe extern "C" fn py_re_compile(pattern: *const PyStr, flags: i64, line: i64) -> i64 {
    let key = (text(pattern).to_string(), flags);
    if let Some(known) = patterns().known.get(&key) {
        return *known as i64;
    }
    match regex::compile(&key.0, flags) {
        Ok(program) => {
            let patterns = patterns();
            patterns.all.push(Box::leak(Box::new(program)));
            patterns.known.insert(key, patterns.all.len() - 1);
            patterns.all.len() as i64 - 1
        }
        Err(error) => pattern_error(error, line),
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_re_template(pattern: i64, template: *const PyStr, line: i64) -> i64 {
    let key = (pattern as usize, text(template).to_string());
    if let Some(known) = patterns().known_templates.get(&key) {
        return *known as i64;
    }
    match regex::template(patterns().all[key.0], &key.1) {
        Ok(parts) => {
            let patterns = patterns();
            patterns.templates.push(Vec::leak(parts));
            patterns.known_templates.insert(key, patterns.templates.len() - 1);
            patterns.templates.len() as i64 - 1
        }
        Err(error) => pattern_error(error, line),
    }
}

#[no_mangle]
pub extern "C" fn py_re_error(_line: i64) -> *const PyStr {
    new_str(&patterns().error.0)
}

#[no_mangle]
pub extern "C" fn py_re_error_place(_line: i64) -> i64 {
    patterns().error.1
}

#[no_mangle]
pub extern "C" fn py_re_flags(pattern: i64, _line: i64) -> i64 {
    patterns().all[pattern as usize].flags
}

#[no_mangle]
pub extern "C" fn py_re_groups(pattern: i64, _line: i64) -> i64 {
    patterns().all[pattern as usize].groups as i64
}

#[no_mangle]
pub unsafe extern "C" fn py_re_group(pattern: i64, name: *const PyStr, _line: i64) -> i64 {
    let name = text(name);
    let names = &patterns().all[pattern as usize].names;
    names.iter().find(|(known, _)| known == name).map_or(-1, |(_, group)| *group as i64)
}

#[no_mangle]
pub extern "C" fn py_re_name(pattern: i64, group: i64, _line: i64) -> *const PyStr {
    let names = &patterns().all[pattern as usize].names;
    new_str(names.iter().find(|(_, known)| *known as i64 == group).map_or("", |(name, _)| name))
}

/// Something to do with a text, whose characters are stored in one of two ways.
trait WithText {
    type Out;
    fn run<T: regex::Text>(self, text: T) -> Self::Out;
}

/// A start behind the end means the end.
unsafe fn start_in(s: *const PyStr, from: i64) -> usize {
    (from.max(0) as usize).min((*s).chars)
}

unsafe fn with_text<W: WithText>(s: *const PyStr, end: i64, work: W) -> W::Out {
    let text = text(s);
    let end = (end.max(0) as usize).min((*s).chars);
    if (*s).chars == text.len() {
        return work.run(&text.as_bytes()[..end]);
    }
    let decoded = &mut patterns().decoded;
    if decoded.0 != text {
        *decoded = (text.to_string(), text.chars().collect());
    }
    work.run(&decoded.1[..end])
}

/// Calls a function for up to `most` matches, or for all if that is 0.
struct EachMatch<F> {
    pattern: i64,
    from: usize,
    most: i64,
    then: F,
}

trait OnMatch {
    fn on<T: regex::Text>(&mut self, matcher: &regex::Matcher<T>, text: T);
}

impl<F: OnMatch> WithText for EachMatch<F> {
    type Out = F;
    fn run<T: regex::Text>(mut self, text: T) -> F {
        let mut matcher = regex::Matcher::new(patterns().all[self.pattern as usize], text);
        let (mut from, mut not_empty_at) = (self.from, usize::MAX);
        let mut count = 0;
        while (self.most == 0 || count < self.most) && matcher.find(from, regex::Goal::Search, not_empty_at) {
            let (start, end) = matcher.span(0).expect("found");
            self.then.on(&matcher, text);
            // After an empty match there cannot be another one at the same place.
            not_empty_at = if start == end { end } else { usize::MAX };
            from = end;
            count += 1;
        }
        self.then
    }
}

fn push_part<T: regex::Text>(text: T, start: usize, end: usize, out: &mut String) {
    out.extend((start..end).map(|at| text.get(at)));
}

struct Spans(Vec<i64>);

impl OnMatch for Spans {
    fn on<T: regex::Text>(&mut self, matcher: &regex::Matcher<T>, _: T) {
        matcher.push_spans(&mut self.0);
    }
}

fn int_list(items: Vec<i64>) -> *mut PyList {
    new_list(KIND_INT, items.into_iter().map(|item| item as u64).collect())
}

struct FindOne {
    pattern: i64,
    from: usize,
    goal: regex::Goal,
}

impl WithText for FindOne {
    type Out = Vec<i64>;
    fn run<T: regex::Text>(self, text: T) -> Vec<i64> {
        let mut matcher = regex::Matcher::new(patterns().all[self.pattern as usize], text);
        let mut out = Vec::new();
        if matcher.find(self.from, self.goal, usize::MAX) {
            out.reserve_exact(2 * matcher.groups() + 3);
            matcher.push_spans(&mut out);
        }
        out
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_re_find(pattern: i64, s: *const PyStr, from: i64, end: i64, goal: i64, _line: i64) -> *mut PyList {
    let goal = match goal {
        1 => regex::Goal::Match,
        2 => regex::Goal::Full,
        _ => regex::Goal::Search,
    };
    int_list(with_text(s, end, FindOne { pattern, from: start_in(s, from), goal }))
}

#[no_mangle]
pub unsafe extern "C" fn py_re_find_all(pattern: i64, s: *const PyStr, from: i64, end: i64, most: i64, _line: i64) -> *mut PyList {
    int_list(with_text(s, end, EachMatch { pattern, from: start_in(s, from), most, then: Spans(Vec::new()) }).0)
}

/// Collects the texts of all groups, or of whole matches if there are none.
struct GroupTexts {
    groups: usize,
    found: Vec<u64>,
    part: String,
}

impl OnMatch for GroupTexts {
    fn on<T: regex::Text>(&mut self, matcher: &regex::Matcher<T>, text: T) {
        for group in self.groups.min(1)..=self.groups {
            self.part.clear();
            if let Some((start, end)) = matcher.span(group) {
                push_part(text, start, end, &mut self.part);
            }
            self.found.push(new_str(&self.part) as u64);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_re_texts(pattern: i64, s: *const PyStr, from: i64, end: i64, _line: i64) -> *mut PyList {
    let groups = patterns().all[pattern as usize].groups;
    let then = GroupTexts { groups, found: Vec::new(), part: String::new() };
    new_list(KIND_STR, with_text(s, end, EachMatch { pattern, from: start_in(s, from), most: 0, then }).found)
}

struct Replace {
    template: &'static [regex::Part],
    out: String,
    /// The end of the last match.
    end: usize,
    count: i64,
}

impl OnMatch for Replace {
    fn on<T: regex::Text>(&mut self, matcher: &regex::Matcher<T>, text: T) {
        let (start, end) = matcher.span(0).expect("found");
        push_part(text, self.end, start, &mut self.out);
        for part in self.template {
            match part {
                regex::Part::Text(part) => self.out.push_str(part),
                regex::Part::Group(group) => {
                    if let Some((start, end)) = matcher.span(*group) {
                        push_part(text, start, end, &mut self.out);
                    }
                }
            }
        }
        self.end = end;
        self.count += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_re_replace(pattern: i64, template: i64, s: *const PyStr, most: i64, _line: i64) -> *const PyStr {
    let template = patterns().templates[template as usize];
    let then = Replace { template, out: String::new(), end: 0, count: 0 };
    let mut done = with_text(s, i64::MAX, EachMatch { pattern, from: 0, most, then });
    patterns().replaced = done.count;
    if done.count == 0 {
        return new_str(text(s));
    }
    done.out.extend(text(s).chars().skip(done.end));
    new_str(&done.out)
}

#[no_mangle]
pub extern "C" fn py_re_replaced(_line: i64) -> i64 {
    patterns().replaced
}

/// Fills in a template with the groups of a match, whose places are `spans`.
#[no_mangle]
pub unsafe extern "C" fn py_re_expand(template: i64, s: *const PyStr, spans: *const PyList, _line: i64) -> *const PyStr {
    let (chars, spans) = (text(s).chars().collect::<Vec<_>>(), items(spans));
    let mut out = String::new();
    for part in patterns().templates[template as usize] {
        match part {
            regex::Part::Text(part) => out.push_str(part),
            regex::Part::Group(group) => {
                let (start, end) = (spans[2 * group] as i64, spans[2 * group + 1] as i64);
                if start >= 0 {
                    out.extend(&chars[start as usize..end as usize]);
                }
            }
        }
    }
    new_str(&out)
}

#[no_mangle]
pub unsafe extern "C" fn py_re_escape(s: *const PyStr, _line: i64) -> *const PyStr {
    let mut out = String::new();
    for c in text(s).chars() {
        if "()[]{}?*+-|^$\\.&~# \t\n\r\x0b\x0c".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    new_str(&out)
}
