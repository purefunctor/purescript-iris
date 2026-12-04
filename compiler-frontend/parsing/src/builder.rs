use std::sync::Arc;

use lexing::Lexed;
use syntax::{SyntaxKind, TreeBuilder};

use crate::{ParseError, ParsedModule};

pub(crate) struct Output {
    pub(crate) events: Vec<Event>,
    pub(crate) errors: Vec<ParserError>,
    pub(crate) elements: usize,
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Element(SyntaxKind),
    StartError,
    Error,
    ModuleName,
    LowerName,
    UpperName,
    Operator,
    OperatorName,
    MissingModuleName,
    MissingQualifiedName,
    Placeholder,
    Finish,
}

#[derive(Debug, Clone)]
pub(crate) enum ParserError {
    Message(&'static str),
    Expected(SyntaxKind),
}

struct Builder<'l, 's> {
    lexed: &'l Lexed<'s>,
    index: usize,
    prefix_start: u32,
    builder: TreeBuilder,
    errors: Vec<ParseError>,
}

impl<'l, 's> Builder<'l, 's> {
    fn new(lexed: &'l Lexed<'s>, capacity: usize) -> Builder<'l, 's> {
        let index = 0;
        let prefix_start = 0;
        let builder = TreeBuilder::with_capacity(capacity);
        let errors = Vec::new();
        Builder { lexed, index, prefix_start, builder, errors }
    }

    fn build(self) -> (ParsedModule, Vec<ParseError>) {
        (ParsedModule::new(self.builder.build()), self.errors)
    }

    fn start_name(&mut self, kind: SyntaxKind) {
        let info = self.lexed.info(self.index);
        self.prefix(SyntaxKind::Annotation, info.annotation);
        self.builder.open(kind);
        self.prefix(SyntaxKind::Qualifier, info.qualifier);
    }

    fn name(&mut self, node: SyntaxKind, token: SyntaxKind) {
        let info = self.lexed.info(self.index);
        self.prefix(SyntaxKind::Annotation, info.annotation);
        let error = self.lexed.error(self.index);
        let length = info.token - info.qualifier;
        if info.qualifier == info.annotation && error.is_none() {
            self.builder.single_token_node(node, token, length);
        } else {
            self.builder.open(node);
            self.prefix(SyntaxKind::Qualifier, info.qualifier);
            if let Some(message) = error {
                self.error(message);
            }
            self.builder.token(token, length);
            self.builder.close();
        }
        self.prefix_start = info.token;
        self.index += 1;
    }

    #[inline(always)]
    fn prefix(&mut self, kind: SyntaxKind, end: u32) {
        if self.prefix_start < end {
            self.builder.text_node(kind, end - self.prefix_start);
            self.prefix_start = end;
        }
    }

    fn token(&mut self, kind: SyntaxKind) {
        if kind.is_layout_token() {
            self.builder.token(kind, 0);
            return;
        }

        let info = self.lexed.info(self.index);
        self.prefix(SyntaxKind::Annotation, info.annotation);

        if let Some(message) = self.lexed.error(self.index) {
            self.error(message);
        }

        self.prefix(SyntaxKind::Qualifier, info.qualifier);

        if !matches!(kind, SyntaxKind::ERROR) {
            self.builder.token(kind, info.token - info.qualifier);
        }

        self.prefix_start = info.token;
        self.index += 1;
    }

    #[cold]
    fn error(&mut self, message: impl Into<Arc<str>>) {
        let info = self.lexed.info(self.index.min(self.lexed.end_of_file_index()));
        let offset = info.qualifier as usize;
        let position = info.position;
        let message = message.into();
        self.builder.token(SyntaxKind::ERROR, 0);
        self.errors.push(ParseError { offset, position, message });
    }

    fn finish(&mut self) {
        self.builder.close();
    }

    #[cold]
    fn parser_error(&mut self, error: ParserError) {
        match error {
            ParserError::Message(message) => self.error(message),
            ParserError::Expected(kind) => {
                if let Some(description) = expected_syntax_kind(kind) {
                    self.error(format!("Expected {description}"));
                } else {
                    self.error(format!("Expected {kind:?}"));
                }
            }
        }
    }
}

fn expected_syntax_kind(kind: SyntaxKind) -> Option<&'static str> {
    let description = match kind {
        SyntaxKind::HOLE => "a typed hole",
        SyntaxKind::UPPER => "an uppercase identifier",
        SyntaxKind::LOWER => "a lowercase identifier",
        SyntaxKind::OPERATOR => "an operator",
        SyntaxKind::OPERATOR_NAME => "a parenthesised operator",
        SyntaxKind::AT => "'@'",
        SyntaxKind::BACKSLASH => "'\\'",
        SyntaxKind::COLON => "':'",
        SyntaxKind::DOUBLE_COLON => "'::'",
        SyntaxKind::COMMA => "','",
        SyntaxKind::EQUAL => "'='",
        SyntaxKind::MINUS => "'-'",
        SyntaxKind::PERIOD => "'.'",
        SyntaxKind::DOUBLE_PERIOD | SyntaxKind::DOUBLE_PERIOD_OPERATOR_NAME => "'..'",
        SyntaxKind::PIPE => "'|'",
        SyntaxKind::TICK => "'`'",
        SyntaxKind::UNDERSCORE => "'_'",
        SyntaxKind::LEFT_ARROW => "'<-'",
        SyntaxKind::RIGHT_ARROW => "'->'",
        SyntaxKind::LEFT_THICK_ARROW => "'<='",
        SyntaxKind::RIGHT_THICK_ARROW => "'=>'",
        SyntaxKind::LEFT_PARENTHESIS => "'('",
        SyntaxKind::RIGHT_PARENTHESIS => "')'",
        SyntaxKind::LEFT_CURLY => "'{'",
        SyntaxKind::RIGHT_CURLY => "'}'",
        SyntaxKind::LEFT_SQUARE => "'['",
        SyntaxKind::RIGHT_SQUARE => "']'",
        SyntaxKind::ADO => "'ado'",
        SyntaxKind::AS => "'as'",
        SyntaxKind::CASE => "'case'",
        SyntaxKind::CLASS => "'class'",
        SyntaxKind::DATA => "'data'",
        SyntaxKind::DERIVE => "'derive'",
        SyntaxKind::DO => "'do'",
        SyntaxKind::ELSE => "'else'",
        SyntaxKind::FORALL => "'forall'",
        SyntaxKind::FOREIGN => "'foreign'",
        SyntaxKind::HIDING => "'hiding'",
        SyntaxKind::IF => "'if'",
        SyntaxKind::IMPORT => "'import'",
        SyntaxKind::IN => "'in'",
        SyntaxKind::INFIX => "'infix'",
        SyntaxKind::INFIXL => "'infixl'",
        SyntaxKind::INFIXR => "'infixr'",
        SyntaxKind::INSTANCE => "'instance'",
        SyntaxKind::LET => "'let'",
        SyntaxKind::MODULE => "'module'",
        SyntaxKind::NEWTYPE => "'newtype'",
        SyntaxKind::NOMINAL => "'nominal'",
        SyntaxKind::OF => "'of'",
        SyntaxKind::PHANTOM => "'phantom'",
        SyntaxKind::REPRESENTATIONAL => "'representational'",
        SyntaxKind::ROLE => "'role'",
        SyntaxKind::THEN => "'then'",
        SyntaxKind::TYPE => "'type'",
        SyntaxKind::WHERE => "'where'",
        SyntaxKind::CHAR => "a character literal",
        SyntaxKind::INTEGER => "an integer literal",
        SyntaxKind::NUMBER => "a number literal",
        SyntaxKind::RAW_STRING | SyntaxKind::STRING => "a string literal",
        SyntaxKind::TRUE => "'true'",
        SyntaxKind::FALSE => "'false'",
        SyntaxKind::LAYOUT_START => "an indented block",
        SyntaxKind::LAYOUT_SEPARATOR => "a new line or ';' at this indentation",
        SyntaxKind::LAYOUT_END => "the end of this block",
        SyntaxKind::END_OF_FILE => "the end of the file",
        _ => return None,
    };
    Some(description)
}

pub(crate) fn build(lexed: &Lexed<'_>, output: Output) -> (ParsedModule, Vec<ParseError>) {
    let capacity = output.elements + lexed.len();
    let mut builder = Builder::new(lexed, capacity);
    let mut errors = output.errors.into_iter();

    let mut events = output.events;
    for event in events.drain(..) {
        match event {
            Event::Element(kind) if kind < SyntaxKind::Node => builder.token(kind),
            Event::Element(kind) => builder.builder.open(kind),
            Event::StartError => builder.builder.open(SyntaxKind::ERROR),
            Event::Placeholder => (),
            Event::ModuleName => builder.name(SyntaxKind::ModuleName, SyntaxKind::UPPER),
            Event::LowerName => builder.name(SyntaxKind::QualifiedName, SyntaxKind::LOWER),
            Event::UpperName => builder.name(SyntaxKind::QualifiedName, SyntaxKind::UPPER),
            Event::Operator => builder.name(SyntaxKind::QualifiedName, SyntaxKind::OPERATOR),
            Event::OperatorName => {
                builder.name(SyntaxKind::QualifiedName, SyntaxKind::OPERATOR_NAME)
            }
            Event::MissingModuleName | Event::MissingQualifiedName => {
                let kind = if matches!(event, Event::MissingModuleName) {
                    SyntaxKind::ModuleName
                } else {
                    SyntaxKind::QualifiedName
                };
                builder.start_name(kind);
                builder
                    .parser_error(errors.next().expect("invariant violated: missing parser error"));
                builder.finish();
            }
            Event::Error => {
                builder
                    .parser_error(errors.next().expect("invariant violated: missing parser error"));
            }
            Event::Finish => builder.finish(),
        }
    }
    assert!(errors.next().is_none(), "invariant violated: unconsumed parser error");
    crate::EVENTS.set(events);
    builder.build()
}
