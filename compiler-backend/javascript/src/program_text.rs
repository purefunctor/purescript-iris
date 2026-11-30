use std::cell::{Cell, RefCell};
use std::fmt::Write;
use std::num::NonZeroU32;

use functional::tree::Origin;
use smallvec::SmallVec;
use smol_str::SmolStr;

use crate::source_map::{OriginMapping, OriginMappings, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NameIndex(NonZeroU32);

impl NameIndex {
    pub(crate) fn resolve(self, names: &[SmolStr]) -> &SmolStr {
        &names[self.0.get() as usize - 1]
    }

    pub(crate) fn equal(
        left: Option<NameIndex>,
        right: Option<NameIndex>,
        names: &[SmolStr],
    ) -> bool {
        left == right
            || matches!((left, right), (Some(a), Some(b)) if a.resolve(names) == b.resolve(names))
    }
}

#[derive(Default)]
pub(crate) struct ProgramText {
    origin: Cell<Option<Origin>>,
    function_name: Cell<Option<NameIndex>>,
    tape: RefCell<Tape>,
}

pub(crate) struct Scope<'a, T: Copy>(&'a Cell<T>, T);

impl<T: Copy> Drop for Scope<'_, T> {
    fn drop(&mut self) {
        self.0.set(self.1);
    }
}

impl ProgramText {
    pub(crate) fn enter_origin(&self, origin: Option<Origin>) -> Scope<'_, Option<Origin>> {
        Scope(&self.origin, self.origin.replace(origin.or(self.origin.get())))
    }

    pub(crate) fn enter_function_name(
        &self,
        name: Option<NameIndex>,
    ) -> Scope<'_, Option<NameIndex>> {
        Scope(&self.function_name, self.function_name.replace(name))
    }

    pub(crate) fn register_name(&self, name: &SmolStr) -> NameIndex {
        let mut tape = self.tape.borrow_mut();
        tape.names.push(name.clone());
        NameIndex(NonZeroU32::new(tape.names.len() as u32).unwrap())
    }

    pub(crate) fn function_name(&self) -> Option<NameIndex> {
        self.function_name.get()
    }

    pub(crate) fn record<R>(&self, write: impl FnOnce(&mut Tape) -> R) -> R {
        let mut tape = self.tape.borrow_mut();
        tape.origin = self.origin.get();
        write(&mut tape)
    }

    pub(crate) fn finish(&self, body: &[Fragment], mapped: bool) -> (String, OriginMappings) {
        self.tape.borrow_mut().finish(body, mapped)
    }

    pub(crate) fn reset(&mut self) {
        let tape = self.tape.get_mut();
        if tape.ops.capacity() * size_of::<Op>()
            + tape.text.capacity()
            + tape.marks.capacity() * size_of::<(Option<Origin>, Option<NameIndex>)>()
            + tape.mappings.capacity() * size_of::<OriginMapping>()
            > 4 * 1024 * 1024
        {
            *tape = Tape::default();
        } else {
            tape.ops.clear();
            tape.marks.clear();
            tape.names.clear();
            tape.text.clear();
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fragment {
    pub(crate) start: u32,
    pub(crate) end: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mark(u32);

#[derive(Clone, Copy)]
pub(crate) enum Op {
    Literal(&'static str),
    Byte(u8),
    Pair([u8; 2]),
    Text(Fragment),
    MarkedText(Mark, Fragment),
    Include(Fragment),
    Map(Mark),
    Postfix(Mark),
    Line,
    LineIndent,
    Indent,
    Deeper,
    Shallower,
    StatementStart(Mark),
    ArrowStart,
    ObjectStart,
    ObjectEnd,
    Pure { mark: Mark, parenthesized: bool },
    MinusSpace,
}

#[derive(Default)]
pub(crate) struct Tape {
    ops: Vec<Op>,
    mappings: Vec<OriginMapping>,
    text: String,
    origin: Option<Origin>,
    marks: Vec<(Option<Origin>, Option<NameIndex>)>,
    names: Vec<SmolStr>,
}

impl Tape {
    pub(crate) fn here(&self) -> u32 {
        self.ops.len() as u32
    }
    pub(crate) fn since(&self, start: u32) -> Fragment {
        Fragment { start, end: self.here() }
    }
    pub(crate) fn op(&mut self, op: Op) {
        self.ops.push(op);
    }
    pub(crate) fn literal(&mut self, value: &'static str) {
        self.op(match value.as_bytes() {
            [byte] => Op::Byte(*byte),
            [a, b] => Op::Pair([*a, *b]),
            _ => Op::Literal(value),
        });
    }
    pub(crate) fn store_text(&mut self, value: &str) -> Fragment {
        self.write_text(|out| out.push_str(value))
    }
    pub(crate) fn write_text(&mut self, emit: impl FnOnce(&mut String)) -> Fragment {
        let start = self.text.len() as u32;
        emit(&mut self.text);
        Fragment { start, end: self.text.len() as u32 }
    }
    pub(crate) fn dynamic(&mut self, value: &str) {
        let range = self.store_text(value);
        self.op(Op::Text(range));
    }
    pub(crate) fn marked_text(&mut self, name: Option<NameIndex>, emit: impl FnOnce(&mut String)) {
        let mark = self.mark(name);
        let range = self.write_text(emit);
        self.op(Op::MarkedText(mark, range));
    }
    pub(crate) fn get_text(&self, range: Fragment) -> &str {
        &self.text[range.start as usize..range.end as usize]
    }
    pub(crate) fn mark(&mut self, name: Option<NameIndex>) -> Mark {
        let mark = Mark(self.marks.len() as u32 * 2);
        self.marks.push((self.origin, name));
        mark
    }
    pub(crate) fn map(&mut self, name: Option<NameIndex>) -> Mark {
        let mark = self.mark(name);
        self.op(Op::Map(mark));
        mark
    }
    pub(crate) fn quoted(&mut self, value: &str) {
        let range = self.write_text(|out| write_quoted(value, out));
        self.op(Op::Text(range));
    }
    fn finish(&mut self, body: &[Fragment], mapped: bool) -> (String, OriginMappings) {
        let plain = self.text.is_ascii() && !self.text.as_bytes().contains(&b'\r');
        let mut output = Output {
            code: Vec::with_capacity(self.text.len() + self.ops.len()),
            mappings: std::mem::take(&mut self.mappings),
            ..Output::default()
        };
        output.mappings.clear();
        if mapped {
            output.mappings.reserve(self.marks.len() / 2);
        }
        let ops = |range: Fragment| &self.ops[range.start as usize..range.end as usize];
        let mut stack = SmallVec::<[&[Op]; 32]>::new();
        for &fragment in body {
            let mut run = ops(fragment);
            loop {
                let Some((&op, remaining)) = run.split_first() else {
                    let Some(next) = stack.pop() else { break };
                    run = next;
                    continue;
                };
                run = remaining;
                match op {
                    Op::Literal(text) => output.code.extend_from_slice(text.as_bytes()),
                    Op::Byte(byte) => output.code.push(byte),
                    Op::Pair(pair) => output.code.extend_from_slice(&pair),
                    Op::Text(range) | Op::MarkedText(_, range) => {
                        if mapped && let Op::MarkedText(mark, _) = op {
                            output.map(self, mark);
                        }
                        if !plain {
                            output.advance(self.get_text(range));
                        }
                        let bytes = &self.text.as_bytes()[range.start as usize..range.end as usize];
                        output.code.extend_from_slice(bytes);
                    }
                    Op::Include(fragment) => {
                        if !run.is_empty() {
                            stack.push(run);
                        }
                        run = ops(fragment);
                    }
                    Op::Map(mark) if mapped => output.map(self, mark),
                    Op::Postfix(mark)
                        if mapped && matches!(output.code.last(), Some(b')' | b']')) =>
                    {
                        output.map(self, Mark(mark.0 + 1))
                    }
                    Op::Line | Op::LineIndent => {
                        output.code.push(b'\n');
                        output.line += 1;
                        output.column_base = output.code.len() as u32;
                        if matches!(op, Op::LineIndent) {
                            output.code.resize(output.code.len() + output.indent, b' ');
                        }
                    }
                    Op::Indent => {
                        output.code.resize(output.code.len() + output.indent, b' ');
                    }
                    Op::Deeper => output.indent += 2,
                    Op::Shallower => output.indent -= 2,
                    Op::StatementStart(mark) => {
                        if mapped && output.indent != 0 {
                            output.map(self, mark);
                        }
                        output.statement_start = Some(output.code.len());
                    }
                    Op::ArrowStart => output.arrow_start = Some(output.code.len()),
                    Op::ObjectStart => {
                        let wrap = output.statement_start == Some(output.code.len())
                            || output.arrow_start == Some(output.code.len());
                        output.objects.push(wrap);
                        if wrap {
                            output.code.push(b'(');
                        }
                    }
                    Op::ObjectEnd => {
                        if output.objects.pop().unwrap() {
                            output.code.push(b')');
                        }
                    }
                    Op::Pure { mark, parenthesized } => {
                        let statement = !output.code.is_empty()
                            && output.statement_start == Some(output.code.len());
                        if parenthesized {
                            output.code.push(b'(');
                        }
                        if mapped {
                            output.map(self, mark);
                        }
                        output.code.extend_from_slice(b"/* @__PURE__ */ ");
                        if statement {
                            output.statement_start = Some(output.code.len());
                        }
                    }
                    Op::MinusSpace if output.code.last() == Some(&b'-') => output.code.push(b' '),
                    Op::Map(_) | Op::Postfix(_) | Op::MinusSpace => {}
                }
            }
        }
        self.mappings = output.mappings;
        let names = std::mem::take(&mut self.names).into_boxed_slice();
        let mappings = Box::from(self.mappings.as_slice());
        let code = String::from_utf8(output.code).expect("invalid JavaScript UTF-8");
        (code, OriginMappings { mappings, names })
    }
}

#[derive(Default)]
struct Output {
    code: Vec<u8>,
    mappings: Vec<OriginMapping>,
    last: Option<Mark>,
    line: u32,
    column_base: u32,
    indent: usize,
    objects: SmallVec<[bool; 8]>,
    statement_start: Option<usize>,
    arrow_start: Option<usize>,
}

impl Output {
    fn advance(&mut self, text: &str) {
        if !text.is_ascii() || text.as_bytes().contains(&b'\r') {
            for (i, c) in text.char_indices() {
                if matches!(c, '\r' | '\u{2028}' | '\u{2029}') {
                    self.line += 1;
                    self.column_base = (self.code.len() + i + c.len_utf8()) as u32;
                } else {
                    self.column_base += (c.len_utf8() - c.len_utf16()) as u32;
                }
            }
        }
    }
    fn map(&mut self, tape: &Tape, mark: Mark) {
        if self.last.replace(mark) == Some(mark) {
            return;
        }
        let column = self.code.len() as u32 - self.column_base;
        let generated = Position { line: self.line, column };
        let (origin, mut name) = tape.marks[(mark.0 / 2) as usize];
        if let Some(previous) = self.mappings.pop_if(|previous| previous.generated == generated) {
            name = name.or(previous.name);
        }
        if let Some(previous) = self.mappings.last()
            && previous.generated.line == generated.line
            && previous.origin == origin
            && NameIndex::equal(previous.name, name, &tape.names)
        {
            return;
        }
        self.mappings.push(OriginMapping { generated, origin, name });
    }
}

pub(crate) fn write_quoted_utf16(value: &[u16], out: &mut String) {
    out.push('"');
    write_escaped(char::decode_utf16(value.iter().copied()), out);
    out.push('"');
}

pub(crate) fn write_quoted(value: &str, out: &mut String) {
    out.push('"');
    if needs_escape(value) {
        write_escaped(value.chars().map(Ok), out);
    } else {
        out.push_str(value);
    }
    out.push('"');
}

fn needs_escape(value: &str) -> bool {
    value.bytes().any(|b| matches!(b, 0 | 7 | 8 | 10..=13 | 27 | b'"' | b'\\' | b'<' | 0xc2 | 0xe2))
}

fn write_escaped(
    mut characters: impl Iterator<Item = Result<char, std::char::DecodeUtf16Error>> + Clone,
    out: &mut String,
) {
    while let Some(character) = characters.next() {
        let character = match character {
            Ok(character) => character,
            Err(error) => {
                write!(out, "\\u{:04x}", error.unpaired_surrogate()).unwrap();
                continue;
            }
        };
        let escaped = match character {
            '\0' if matches!(characters.clone().next(), Some(Ok('0'..='9'))) => "\\x00",
            '\0' => "\\0",
            '\x07' => "\\x07",
            '\x08' => "\\b",
            '\n' => "\\n",
            '\x0b' => "\\v",
            '\x0c' => "\\f",
            '\r' => "\\r",
            '\x1b' => "\\x1B",
            '"' => "\\\"",
            '\\' => "\\\\",
            '\u{a0}' => "\\xA0",
            '\u{2028}' => "\\u2028",
            '\u{2029}' => "\\u2029",
            '<' if characters
                .clone()
                .take(7)
                .map(|c| c.ok().map(|c| c.to_ascii_lowercase()))
                .eq("/script".chars().map(Some)) =>
            {
                characters.next();
                "<\\/"
            }
            _ => {
                out.push(character);
                continue;
            }
        };
        out.push_str(escaped);
    }
}
