use std::ops::Range;
use std::sync::Arc;

use syntax::SyntaxKind;

use crate::Position;

/// Information attached to a [`SyntaxKind`].
///
/// [`SyntaxKind`] by itself does not store metadata, as it's represented by
/// a [`u16`]. In particular, this data type encapsulates offset information
/// used in post-lexing and parsing.
///
/// ## Invariants
///
/// The following invariants must hold for a [`SyntaxKindInfo`]:
///
/// * [`annotation`] is less than or equal to [`qualifier`].
/// * [`qualifier`] is less than or equal to [`token`].
/// * [`annotation`] is less than or equal to [`token`].
///
/// Refer to the documentation of each field for more invariants.
///
/// [`annotation`]: SyntaxKindInfo::annotation
/// [`qualifier`]: SyntaxKindInfo::qualifier
/// [`token`]: SyntaxKindInfo::token
#[derive(Debug, Clone, Copy)]
pub struct SyntaxKindInfo {
    /// The ending offset of a token's annotation.
    ///
    /// Annotations are either whitespace or comments attached as a prefix to a
    /// specific token. Rather than storing them as separate tokens, we simply
    /// attach them as metadata to a token to greatly simplify parsing.
    ///
    /// To obtain the textual content of an annotation, we use the [`token`]
    /// field of the previous token as the start offset and this field as the
    /// end offset.
    ///
    /// [`token`]: SyntaxKindInfo::token
    pub annotation: u32,
    /// The ending offset of a token's qualifier.
    ///
    /// Qualifiers are module names that identify the namespace of a token.
    /// They are usually present for name tokens such as [`SyntaxKind::LOWER`],
    /// and in special features such as qualified [`SyntaxKind::DO`].
    ///
    /// To obtain the textual content of a qualifier, we use the [`annotation`]
    /// as the start offset and this field as the end offset. Consequently, if
    /// the [`annotation`] is equal to this field, then there is no qualifier.
    ///
    /// [`annotation`]: SyntaxKindInfo::annotation
    pub qualifier: u32,
    /// The ending offset of a token's annotation.
    ///
    /// To obtain the textual content of a token, we use the [`qualifier`]
    /// as the start offset and this field as the end offset. Consequently, if
    /// the [`qualifier`] is equal to this field, then the token is zero-width.
    ///
    /// [`qualifier`]: SyntaxKindInfo::qualifier
    pub token: u32,
    /// The token's position starting from the qualifier.
    pub position: Position,
}

#[derive(Debug)]
struct LexerError {
    message: Arc<str>,
    index: u32,
}

pub(super) struct LexedBuilder<'s> {
    source: &'s str,
    tokens: Vec<Token>,
    errors: Vec<LexerError>,
}

struct Token {
    kind: SyntaxKind,
    info: SyntaxKindInfo,
}

impl<'s> LexedBuilder<'s> {
    pub(super) fn new(source: &'s str) -> LexedBuilder<'s> {
        let tokens = Vec::with_capacity(source.len() / 5 + 1);
        let errors = Vec::new();
        LexedBuilder { source, tokens, errors }
    }

    pub(super) fn push(&mut self, kind: SyntaxKind, info: SyntaxKindInfo, error: Option<&str>) {
        self.tokens.push(Token { kind, info });

        if let Some(error) = error {
            let message = error.into();
            let index = self.tokens.len() as u32 - 1;
            self.errors.push(LexerError { message, index });
        }
    }

    pub(super) fn build(self) -> Lexed<'s> {
        Lexed { source: self.source, tokens: self.tokens, errors: self.errors }
    }
}

pub struct Lexed<'s> {
    pub source: &'s str,
    tokens: Vec<Token>,
    errors: Vec<LexerError>,
}

impl Lexed<'_> {
    pub(super) fn layout_tokens(
        &self,
    ) -> impl Iterator<Item = (SyntaxKind, SyntaxKindInfo, Position)> {
        self.tokens
            .array_windows()
            .map(|[token, next]| (token.kind, token.info, next.info.position))
    }

    pub fn kind(&self, index: usize) -> SyntaxKind {
        self.tokens[index].kind
    }

    #[inline]
    pub fn info(&self, index: usize) -> SyntaxKindInfo {
        self.tokens[index].info
    }

    pub fn position(&self, index: usize) -> Position {
        self.tokens[index].info.position
    }

    /// Finds a token by the exact byte offset of its text, after any qualifier.
    pub fn find_text_start(&self, offset: u32) -> Option<usize> {
        self.tokens.binary_search_by_key(&offset, |token| token.info.qualifier).ok()
    }

    /// Finds the first token whose text starts at or after the byte offset,
    /// falling back to the end-of-file token for offsets beyond the source.
    pub fn first_text_start_from(&self, offset: u32) -> usize {
        self.tokens
            .partition_point(|token| token.info.qualifier < offset)
            .min(self.end_of_file_index())
    }

    pub fn annotation(&self, index: usize) -> Option<&str> {
        let low = if index > 0 { self.info(index - 1).token as usize } else { 0 };
        let high = self.info(index).annotation as usize;

        if low < high { Some(&self.source[low..high]) } else { None }
    }

    /// Iterates annotations in token order, including trailing end-of-file trivia.
    pub fn annotations(&self) -> impl Iterator<Item = Option<&str>> {
        (0..self.len()).map(|index| self.annotation(index))
    }

    pub fn prefix_count(&self) -> usize {
        let mut previous_end = 0;
        let prefixes = self.tokens.iter().map(|token| {
            let info = token.info;
            let annotation = previous_end < info.annotation;
            let qualifier = info.annotation < info.qualifier;
            previous_end = info.token;
            usize::from(annotation) + usize::from(qualifier)
        });
        prefixes.sum()
    }

    pub fn qualifier(&self, index: usize) -> Option<&str> {
        let info = self.info(index);
        let low = info.annotation as usize;
        let high = info.qualifier as usize;

        if low < high { Some(&self.source[low..high]) } else { None }
    }

    #[inline]
    pub fn error(&self, index: usize) -> Option<Arc<str>> {
        assert!(index < self.tokens.len());
        let token_index = index as u32;
        let error_index = self.errors.binary_search_by_key(&token_index, |v| v.index).ok()?;
        Some(Arc::clone(&self.errors[error_index].message))
    }

    pub fn text(&self, index: usize) -> &str {
        let info = self.info(index);
        let low = info.qualifier as usize;
        let high = info.token as usize;

        &self.source[low..high]
    }

    pub fn text_in_range(&self, range: Range<usize>) -> &str {
        assert!(range.start < range.end && range.end < self.len());

        let low = if range.start > 0 { self.info(range.start).token as usize } else { 0 };
        let high = self.info(range.end).token as usize;

        &self.source[low..high]
    }

    /// Every lexer output contains a trailing end-of-file token, even for empty input.
    pub fn end_of_file_index(&self) -> usize {
        debug_assert_eq!(self.tokens.last().map(|token| token.kind), Some(SyntaxKind::END_OF_FILE));
        self.len() - 1
    }

    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }
}
