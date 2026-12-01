use std::str::Chars;

use syntax::SyntaxKind;

use crate::categories::{LexerCategories, is_ascii_name, is_ascii_operator};
use crate::lexed::{LexedBuilder, SyntaxKindInfo};
use crate::{Lexed, Position};

const EOF_CHAR: char = '\0';

pub(super) fn operator_kind(source: &str) -> SyntaxKind {
    match source {
        "∷" => SyntaxKind::DOUBLE_COLON,
        "←" => SyntaxKind::LEFT_ARROW,
        "→" => SyntaxKind::RIGHT_ARROW,
        "⇐" => SyntaxKind::LEFT_THICK_ARROW,
        "⇒" => SyntaxKind::RIGHT_THICK_ARROW,
        "∀" => SyntaxKind::FORALL,
        "=" => SyntaxKind::EQUAL,
        ":" => SyntaxKind::COLON,
        "::" => SyntaxKind::DOUBLE_COLON,
        "." => SyntaxKind::PERIOD,
        ".." => SyntaxKind::DOUBLE_PERIOD,
        "<-" => SyntaxKind::LEFT_ARROW,
        "->" => SyntaxKind::RIGHT_ARROW,
        "<=" => SyntaxKind::LEFT_THICK_ARROW,
        "=>" => SyntaxKind::RIGHT_THICK_ARROW,
        "|" => SyntaxKind::PIPE,
        "@" => SyntaxKind::AT,
        "-" => SyntaxKind::MINUS,
        "\\" => SyntaxKind::BACKSLASH,
        _ => SyntaxKind::OPERATOR,
    }
}

pub(super) fn lower_kind(source: &str) -> SyntaxKind {
    match source {
        "ado" => SyntaxKind::ADO,
        "as" => SyntaxKind::AS,
        "case" => SyntaxKind::CASE,
        "class" => SyntaxKind::CLASS,
        "data" => SyntaxKind::DATA,
        "derive" => SyntaxKind::DERIVE,
        "do" => SyntaxKind::DO,
        "else" => SyntaxKind::ELSE,
        "false" => SyntaxKind::FALSE,
        "forall" => SyntaxKind::FORALL,
        "foreign" => SyntaxKind::FOREIGN,
        "hiding" => SyntaxKind::HIDING,
        "if" => SyntaxKind::IF,
        "import" => SyntaxKind::IMPORT,
        "in" => SyntaxKind::IN,
        "infix" => SyntaxKind::INFIX,
        "infixl" => SyntaxKind::INFIXL,
        "infixr" => SyntaxKind::INFIXR,
        "instance" => SyntaxKind::INSTANCE,
        "let" => SyntaxKind::LET,
        "module" => SyntaxKind::MODULE,
        "newtype" => SyntaxKind::NEWTYPE,
        "nominal" => SyntaxKind::NOMINAL,
        "of" => SyntaxKind::OF,
        "phantom" => SyntaxKind::PHANTOM,
        "representational" => SyntaxKind::REPRESENTATIONAL,
        "role" => SyntaxKind::ROLE,
        "then" => SyntaxKind::THEN,
        "true" => SyntaxKind::TRUE,
        "type" => SyntaxKind::TYPE,
        "where" => SyntaxKind::WHERE,
        _ => SyntaxKind::LOWER,
    }
}

fn advance_position(position: &mut Position, c: char) {
    if c == '\n' {
        position.line += 1;
        position.column = 1;
    } else {
        position.column += c.len_utf8() as u32;
    }
}

pub(super) struct Lexer<'s> {
    source: &'s str,
    chars: Chars<'s>,
    annotation: u32,
    qualifier: u32,
    qualifier_position: Position,
    current_position: Position,
    lexed: LexedBuilder<'s>,
}

impl<'s> Lexer<'s> {
    pub(super) fn new(source: &'s str) -> Lexer<'s> {
        let chars = source.chars();
        let annotation = 0;
        let qualifier = 0;
        let lexed = LexedBuilder::new(source);
        let qualifier_position = Position { line: 1, column: 1 };
        let current_position = Position { line: 1, column: 1 };

        Lexer { source, chars, annotation, qualifier, lexed, qualifier_position, current_position }
    }

    pub(super) fn finish(mut self) -> Lexed<'s> {
        if self.qualifier > self.annotation {
            self.push(SyntaxKind::END_OF_FILE, Some("Unexpected end of file"));
        } else {
            self.push(SyntaxKind::END_OF_FILE, None);
        }
        self.lexed.build()
    }

    fn is_eof(&self) -> bool {
        self.chars.as_str().is_empty()
    }

    pub(super) fn take_token(&mut self) -> bool {
        self.take_ascii_tokens();
        self.take_annotation();
        self.qualifier = self.annotation;
        loop {
            match self.chars.as_str().as_bytes().first().copied() {
                None => return false,
                Some(b'a'..=b'z') => {
                    self.take_lower();
                    return true;
                }
                Some(b'A'..=b'Z') => {
                    self.take_name();
                }
                Some(byte) if byte.is_ascii() => {
                    self.take_token_impl(char::from(byte));
                    return true;
                }
                Some(_) => {
                    let first = self.first();
                    if !first.is_upper_start() {
                        self.take_token_impl(first);
                        return true;
                    }
                    self.take_within_line(first.len_utf8());
                    self.take_name();
                }
            }
            if !self.chars.as_str().starts_with('.') {
                self.push(SyntaxKind::UPPER, None);
                return true;
            }
            self.take_within_line(1);
            self.qualifier = self.consumed() as u32;
        }
    }

    fn take_ascii_tokens(&mut self) {
        let source = self.source;
        let bytes = source.as_bytes();
        let mut offset = self.consumed();
        let mut line = self.current_position.line;
        let mut origin = (offset as u32).wrapping_sub(self.current_position.column);
        while let Some(&byte) = bytes.get(offset) {
            let start = offset;
            let kind = match byte {
                b' ' | b'\t'..=b'\r' => {
                    offset += 1;
                    if byte == b'\n' {
                        line += 1;
                        origin = start as u32;
                    }
                    continue;
                }
                b'A'..=b'Z' | b'a'..=b'z' => {
                    let mut end = start + 1;
                    while bytes.get(end).is_some_and(|&b| is_ascii_name(b)) {
                        end += 1;
                    }
                    if bytes
                        .get(end)
                        .is_some_and(|b| !b.is_ascii() || (*b == b'.' && byte.is_ascii_uppercase()))
                    {
                        break;
                    }
                    offset = end;
                    if byte.is_ascii_uppercase() {
                        SyntaxKind::UPPER
                    } else {
                        lower_kind(&source[start..end])
                    }
                }
                b'(' if bytes
                    .get(start + 1)
                    .is_none_or(|b| b.is_ascii() && !is_ascii_operator(*b)) =>
                {
                    offset += 1;
                    SyntaxKind::LEFT_PARENTHESIS
                }
                b'{' if bytes.get(start + 1) != Some(&b'-') => {
                    offset += 1;
                    SyntaxKind::LEFT_CURLY
                }
                b if is_ascii_operator(b) && b != b'?' => {
                    if b == b'-' && bytes.get(start + 1) == Some(&b'-') {
                        break;
                    }
                    let mut end = start + 1;
                    while bytes.get(end).is_some_and(|&b| is_ascii_operator(b)) {
                        end += 1;
                    }
                    if bytes.get(end).is_some_and(|b| !b.is_ascii()) {
                        break;
                    }
                    offset = end;
                    operator_kind(&source[start..end])
                }
                b')' | b']' | b'}' | b',' | b'[' | b'`' => {
                    offset += 1;
                    match byte {
                        b')' => SyntaxKind::RIGHT_PARENTHESIS,
                        b']' => SyntaxKind::RIGHT_SQUARE,
                        b'}' => SyntaxKind::RIGHT_CURLY,
                        b',' => SyntaxKind::COMMA,
                        b'[' => SyntaxKind::LEFT_SQUARE,
                        _ => SyntaxKind::TICK,
                    }
                }
                _ => break,
            };
            let annotation = start as u32;
            let position = Position { line, column: annotation.wrapping_sub(origin) };
            let info = SyntaxKindInfo {
                annotation,
                qualifier: annotation,
                token: offset as u32,
                position,
            };
            self.lexed.push(kind, info, None);
        }
        self.chars = source[offset..].chars();
        self.current_position = Position { line, column: (offset as u32).wrapping_sub(origin) };
    }
}

impl<'s> Lexer<'s> {
    fn first(&self) -> char {
        let mut chars = self.chars.clone();
        chars.next().unwrap_or(EOF_CHAR)
    }

    fn second(&self) -> char {
        let mut chars = self.chars.clone();
        chars.next();
        chars.next().unwrap_or(EOF_CHAR)
    }

    fn consumed(&self) -> usize {
        self.source.len() - self.chars.as_str().len()
    }

    fn take(&mut self) -> char {
        let c = self.chars.next().unwrap_or(EOF_CHAR);
        advance_position(&mut self.current_position, c);
        c
    }

    fn take_while(&mut self, predicate: impl Fn(char) -> bool) {
        let mut chars = self.chars.clone();
        while let Some(c) = chars.next()
            && predicate(c)
        {
            self.chars = chars.clone();
            advance_position(&mut self.current_position, c);
        }
    }

    fn take_within_line(&mut self, length: usize) {
        self.chars = self.chars.as_str()[length..].chars();
        self.current_position.column += length as u32;
    }

    #[inline(always)]
    fn take_ascii_run(
        &mut self,
        predicate: impl Fn(u8) -> bool,
        unicode: fn(char) -> bool,
    ) -> &'s str {
        let remaining = self.chars.as_str();
        for (length, byte) in remaining.bytes().enumerate() {
            if !predicate(byte) {
                let (prefix, rest) = remaining.split_at(length);
                self.chars = rest.chars();
                self.current_position.column += length as u32;
                if byte.is_ascii() {
                    return prefix;
                }
                self.take_while(unicode);
                return &remaining[..remaining.len() - self.chars.as_str().len()];
            }
        }
        self.chars = "".chars();
        self.current_position.column += remaining.len() as u32;
        remaining
    }

    #[inline]
    fn take_name(&mut self) -> &'s str {
        self.take_ascii_run(is_ascii_name, char::is_name)
    }

    fn take_while_maximum(&mut self, predicate: impl Fn(char) -> bool, maximum: usize) {
        for _ in 0..maximum {
            if predicate(self.first()) && !self.is_eof() {
                self.take();
            } else {
                break;
            }
        }
    }

    fn take_annotation(&mut self) {
        loop {
            match self.chars.as_str().as_bytes() {
                [b' ' | b'\t'..=b'\r', ..] => self.take_annotation_whitespace(),
                [b'-', b'-', ..] => self.take_annotation_line_comment(),
                [b'{', b'-', ..] => self.take_annotation_block_comment(),
                [byte, ..] if !byte.is_ascii() && self.first().is_whitespace() => {
                    self.take();
                }
                _ => break,
            }
        }
        self.annotation = self.consumed() as u32;
        self.qualifier_position = self.current_position;
    }

    fn take_annotation_whitespace(&mut self) {
        let remaining = self.chars.as_str();
        let mut length = 0;
        for byte in remaining.bytes() {
            match byte {
                b'\n' => {
                    self.current_position.line += 1;
                    self.current_position.column = 1;
                }
                b' ' | b'\t'..=b'\r' => self.current_position.column += 1,
                _ => break,
            }
            length += 1;
        }
        self.chars = remaining[length..].chars();
    }

    fn take_annotation_line_comment(&mut self) {
        let remaining = self.chars.as_str();
        self.take_within_line(
            memchr::memchr(b'\n', remaining.as_bytes()).unwrap_or(remaining.len()),
        );
    }

    fn take_to_delimiter(&mut self, left: u8, right: u8) -> Option<u8> {
        let remaining = self.chars.as_str().as_bytes();
        let end = memchr::memchr3(left, right, b'\n', remaining).unwrap_or(remaining.len());
        self.take_within_line(end);
        remaining.get(end).copied()
    }

    fn take_annotation_block_comment(&mut self) {
        self.take_within_line(2);
        let mut level = 1;
        while level > 0 {
            match self.take_to_delimiter(b'{', b'-') {
                Some(b'{') if self.chars.as_str().starts_with("{-") => {
                    level += 1;
                    self.take_within_line(2);
                }
                Some(b'-') if self.chars.as_str().starts_with("-}") => {
                    level -= 1;
                    self.take_within_line(2);
                }
                Some(_) => {
                    self.take();
                }
                None => break,
            }
        }
    }
}

impl Lexer<'_> {
    fn push(&mut self, kind: SyntaxKind, error: Option<&str>) {
        let info = SyntaxKindInfo {
            annotation: self.annotation,
            qualifier: self.qualifier,
            token: self.consumed() as u32,
            position: self.qualifier_position,
        };
        self.lexed.push(kind, info, error);
    }

    fn take_token_impl(&mut self, first: char) {
        match first {
            '-' if self.chars.as_str().starts_with("--") => {
                self.push(SyntaxKind::ERROR, Some("Expected a token"));
            }
            '{' if self.chars.as_str().starts_with("{-") => {
                self.push(SyntaxKind::ERROR, Some("Expected a token"));
            }

            '(' => self.take_operator_name_or_left_parenthesis(),
            ')' => self.take_kind(SyntaxKind::RIGHT_PARENTHESIS),
            '{' => self.take_kind(SyntaxKind::LEFT_CURLY),
            '}' => self.take_kind(SyntaxKind::RIGHT_CURLY),
            '[' => self.take_kind(SyntaxKind::LEFT_SQUARE),
            ']' => self.take_kind(SyntaxKind::RIGHT_SQUARE),

            '`' => self.take_kind(SyntaxKind::TICK),
            ',' => self.take_kind(SyntaxKind::COMMA),
            '?' if !self.second().is_name() => self.take_operator(),
            '_' if !self.second().is_name() => self.take_kind(SyntaxKind::UNDERSCORE),

            '\'' => self.take_char(),
            '"' => self.take_string(),

            '?' => self.take_hole(),
            '0'..='9' => self.take_integer_or_number(),
            i if i.is_lower_start() => self.take_lower(),
            i if i.is_operator() => self.take_operator(),
            i if i.is_whitespace() => self.push(SyntaxKind::ERROR, Some("Expected a token")),
            _ => {
                self.take();
                self.push(SyntaxKind::ERROR, Some("Invalid token"));
            }
        }
    }

    fn take_kind(&mut self, kind: SyntaxKind) {
        self.take_within_line(1);
        self.push(kind, None);
    }

    fn take_operator_kind(&mut self) -> SyntaxKind {
        operator_kind(self.take_ascii_run(is_ascii_operator, char::is_operator))
    }

    fn take_operator_name_or_left_parenthesis(&mut self) {
        let lp_position = self.qualifier_position;
        self.take();

        let lp_token = self.consumed() as u32;
        let lp_info = SyntaxKindInfo {
            annotation: self.annotation,
            qualifier: self.qualifier,
            token: lp_token,
            position: lp_position,
        };

        let line_comment = self.first() == '-'
            && self.second() == '-'
            && self.chars.clone().find(|character| !character.is_operator()) != Some(')');

        if !self.first().is_operator() || line_comment {
            return self.lexed.push(SyntaxKind::LEFT_PARENTHESIS, lp_info, None);
        }

        let op_position = self.current_position;
        let op_kind = self.take_operator_kind();
        if self.first() != ')' {
            self.lexed.push(SyntaxKind::LEFT_PARENTHESIS, lp_info, None);
            let op_info = SyntaxKindInfo {
                // annotation/qualifier are zero-width
                annotation: lp_info.token,
                qualifier: lp_info.token,
                token: self.consumed() as u32,
                position: op_position,
            };
            return self.lexed.push(op_kind, op_info, None);
        }

        self.take();
        let rp_token = self.consumed() as u32;
        let rp_info = SyntaxKindInfo {
            annotation: lp_info.annotation,
            qualifier: lp_info.qualifier,
            token: rp_token,
            position: lp_position,
        };

        let op_name_kind = match op_kind {
            SyntaxKind::DOUBLE_PERIOD => SyntaxKind::DOUBLE_PERIOD_OPERATOR_NAME,
            _ => SyntaxKind::OPERATOR_NAME,
        };

        self.lexed.push(op_name_kind, rp_info, None);
    }

    fn take_operator(&mut self) {
        let kind = self.take_operator_kind();
        self.push(kind, None);
    }

    fn take_char(&mut self) {
        self.take();
        while !self.is_eof() {
            match self.first() {
                '\'' => {
                    break;
                }
                '\\' if self.second() == '\\' || self.second() == '\'' => {
                    self.take();
                    self.take();
                }
                _ => {
                    self.take();
                }
            }
        }
        if self.first() == '\'' {
            self.take();
            self.push(SyntaxKind::CHAR, None);
        } else {
            self.push(SyntaxKind::CHAR, Some("Unterminated character literal"));
        }
    }

    fn take_string(&mut self) {
        let string = self.consumed();
        self.take_while_maximum(|c| c == '"', 8);
        let quotes = self.consumed() - string;

        match quotes {
            1 => {
                self.take_normal_string();
            }
            2 => {
                self.push(SyntaxKind::STRING, None);
            }
            3..=5 => {
                self.take_raw_string();
            }
            6..=8 => {
                self.push(SyntaxKind::RAW_STRING, None);
            }
            _ => {
                unreachable!()
            }
        }
    }

    fn take_normal_string(&mut self) {
        loop {
            match self.take_to_delimiter(b'"', b'\\') {
                Some(b'"') | None => {
                    break;
                }
                Some(b'\\') if self.second().is_whitespace() => {
                    self.take();
                    self.take_while(char::is_whitespace);
                    if self.first() == '\\' {
                        self.take();
                    }
                }
                Some(b'\\') if self.second() == '\\' || self.second() == '"' => {
                    self.take();
                    self.take();
                }
                _ => {
                    self.take();
                }
            }
        }
        if self.first() == '"' {
            self.take();
            self.push(SyntaxKind::STRING, None);
        } else {
            self.push(SyntaxKind::STRING, Some("Unterminated string literal"));
        };
    }

    fn take_raw_string(&mut self) {
        let kind = loop {
            self.take_while(|c| c != '"');
            let string = self.consumed();
            self.take_while_maximum(|c| c == '"', 5);
            let quotes = self.consumed() - string;
            match quotes {
                0 => {
                    break Some("Unterminated triple-quoted string literal");
                }
                1 | 2 => {
                    continue;
                }
                3..=5 => {
                    break None;
                }
                _ => {
                    unreachable!()
                }
            }
        };
        self.push(SyntaxKind::RAW_STRING, kind);
    }

    fn take_hole(&mut self) {
        assert_eq!(self.take(), '?');
        self.take_name();
        self.push(SyntaxKind::HOLE, None);
    }

    fn take_lower(&mut self) {
        let kind = lower_kind(self.take_name());
        self.push(kind, None);
    }

    fn take_integer_or_number(&mut self) {
        let mut kind = SyntaxKind::INTEGER;

        let error = if self.first() == '0' && self.second() == '0' {
            Some("Too many leading zeros")
        } else {
            None
        };

        self.take_while(|c| c.is_ascii_digit() || c == '_');

        if self.first() == 'x' {
            self.take();
            self.take_while(|c| c.is_ascii_hexdigit());
            return self.push(SyntaxKind::INTEGER, error);
        }

        // lex(1..2) = [INTEGER, DOUBLE_PERIOD, INTEGER]
        if self.first() == '.' && self.second() == '.' {
            return self.push(SyntaxKind::INTEGER, error);
        }

        if self.first() == '.' {
            self.take();
            self.take_while(|c| c.is_ascii_digit() || c == '_');
            kind = SyntaxKind::NUMBER;
        }

        if self.first() == 'e' || self.first() == 'E' {
            self.take();
            if self.first() == '+' || self.first() == '-' {
                self.take();
            }
            self.take_while(|c| c.is_ascii_digit() || c == '_');
            kind = SyntaxKind::NUMBER;
        }

        self.push(kind, error);
    }
}
