use std::fmt;

use std::sync::Arc;

use crate::lex::LexDiagnosticCode;
use crate::lr::lac::DeferredExpected;
use crate::rejection::RejectionNote;
use crate::{ExpectedAtomId, GrammarInfo, Input, Span, TokenKind};

/// A low-level parse failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseError {
    /// Stable failure classification.
    kind: ParseErrorKind,
    /// Lexical mechanism code retained only for a classified lexical failure.
    lexical_code: Option<LexDiagnosticCode>,
    /// Concrete or zero-width source location.
    span: Span,
    /// Primary source location for the construct that caused the failure.
    anchor: Span,
    /// Grammar-local found kind, absent at EOF.
    found: Option<TokenKind>,
    /// Symbolic expectations retained in analysis order.
    expected: Expected,
    /// Message data of the rejection rule that refused the parse, for that kind alone.
    rejection: Option<&'static RejectionNote>,
    /// Static metadata used to render kind and expectation names.
    grammar: &'static GrammarInfo,
}

/// The symbolic expectations of a parse error.
///
/// The table-driven parser's lookahead correction is costly and most rejections are never
/// rendered, so its set is [`Expected::Deferred`] until [`ParseError::expected`] first reads it.
/// Equality and `Debug` see the computed atoms either way.
#[derive(Clone)]
enum Expected {
    /// Atoms known when the error was built.
    Ready(Vec<ExpectedAtomId>),
    /// Atoms the lookahead correction computes on first read.
    Deferred(Arc<DeferredExpected>),
}

impl Expected {
    /// Returns the atoms, computing a deferred set on first use.
    fn atoms(&self) -> &[ExpectedAtomId] {
        match self {
            Self::Ready(atoms) => atoms,
            Self::Deferred(deferred) => deferred.atoms(),
        }
    }
}

impl PartialEq for Expected {
    fn eq(&self, other: &Self) -> bool {
        self.atoms() == other.atoms()
    }
}

impl Eq for Expected {}

impl fmt::Debug for Expected {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.atoms().fmt(formatter)
    }
}

/// Classification of a low-level parse failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseErrorKind {
    /// A concrete token cannot begin any valid continuation.
    UnexpectedToken,
    /// Required syntax remains after the final token.
    UnexpectedEof,
    /// The generated lexer emitted its distinguished error kind.
    LexicalError,
    /// A token record refers to an invalid source range.
    InvalidTokenSpan,
    /// Parser input was produced by different grammar metadata.
    GrammarMismatch,
    /// A declared rejection rule refused a set of repetition items.
    ///
    /// The grammar named this pair of variants as forbidden, with the message data of the source
    /// that rejects it (`docs/declared-rejections.md`). The failure is a property of the items a
    /// list holds, not of the next token, so the error names no expectation.
    DeclaredRejection,
}

impl ParseErrorKind {
    /// Returns the stable runtime code for a non-lexical failure or the lexical fallback code.
    const fn default_code(self) -> &'static str {
        match self {
            Self::UnexpectedToken => "RCA4100",
            Self::UnexpectedEof => "RCA4101",
            Self::LexicalError => "RCA4000",
            Self::InvalidTokenSpan => "RCA4103",
            Self::GrammarMismatch => "RCA4104",
            Self::DeclaredRejection => "RCA4105",
        }
    }
}

impl ParseError {
    /// Builds an unexpected-input error at the cursor with a known expected set.
    #[cfg(all(test, feature = "explorer", feature = "spans"))]
    pub(crate) fn unexpected<A>(input: &Input<'_, A>, expected: &crate::FollowSet) -> Self {
        Self::unexpected_with(input, Expected::Ready(expected.expected().to_vec()), 0)
    }

    /// Builds an unexpected-input error whose expected set is computed on first read.
    pub(crate) fn unexpected_deferred<A>(input: &Input<'_, A>, expected: DeferredExpected) -> Self {
        Self::unexpected_with(input, Expected::Deferred(Arc::new(expected)), 0)
    }

    /// Builds an unexpected-input error for the record `distance` ahead of the cursor.
    fn unexpected_with<A>(input: &Input<'_, A>, expected: Expected, distance: usize) -> Self {
        let (kind, lexical_code, span, anchor, found) = match input.peek(distance) {
            Some(record) if record.kind == input.grammar().lexical_error_kind => {
                let diagnostic = record.diagnostic;
                let kind = ParseErrorKind::LexicalError;
                (
                    kind,
                    diagnostic.map(|diagnostic| diagnostic.code),
                    record.span,
                    diagnostic.map_or(record.span, |diagnostic| diagnostic.anchor),
                    Some(record.kind),
                )
            }
            Some(record) => {
                let kind = ParseErrorKind::UnexpectedToken;
                (kind, None, record.span, record.span, Some(record.kind))
            }
            None => {
                let position = input.byte_position_at(distance);
                let span = Span::new(position, position)
                    .expect("lexing input must fit Recursa's checked span range");
                let kind = ParseErrorKind::UnexpectedEof;
                (kind, None, span, span, None)
            }
        };

        Self {
            kind,
            lexical_code,
            span,
            anchor,
            found,
            expected,
            rejection: None,
            grammar: input.grammar(),
        }
    }

    /// Reports a token record whose span cannot safely address the source.
    pub(crate) fn invalid_token_span<A>(
        input: &Input<'_, A>,
        span: Span,
        found: Option<TokenKind>,
    ) -> Self {
        let kind = ParseErrorKind::InvalidTokenSpan;
        Self {
            kind,
            lexical_code: None,
            span,
            anchor: span,
            found,
            expected: Expected::Ready(Vec::new()),
            rejection: None,
            grammar: input.grammar(),
        }
    }

    /// Reports parser input bound to different static grammar metadata.
    pub(crate) fn grammar_mismatch<A>(input: &Input<'_, A>) -> Self {
        let (span, found) = input.peek(0).map_or_else(
            || {
                let position = input.byte_position();
                (
                    Span::new(position, position)
                        .expect("lexing input must fit Recursa's checked span range"),
                    None,
                )
            },
            |record| (record.span, Some(record.kind)),
        );
        let kind = ParseErrorKind::GrammarMismatch;
        Self {
            kind,
            lexical_code: None,
            span,
            anchor: span,
            found,
            expected: Expected::Ready(Vec::new()),
            rejection: None,
            grammar: input.grammar(),
        }
    }

    /// Reports a set of repetition items that a declared rejection rule refuses.
    ///
    /// The span is the extent of the item that completed the forbidden pair, which reproduces
    /// the position a `gram.y` action reports through `parser_errposition`. A parse that retains
    /// no span reports [`Span::SYNTHETIC`] instead, and the message data is the same.
    pub(crate) fn declared_rejection<A>(
        input: &Input<'_, A>,
        note: &'static RejectionNote,
        span: Option<Span>,
    ) -> Self {
        let span = span.unwrap_or(Span::SYNTHETIC);
        Self {
            kind: ParseErrorKind::DeclaredRejection,
            lexical_code: None,
            span,
            anchor: span,
            found: None,
            expected: Expected::Ready(Vec::new()),
            rejection: Some(note),
            grammar: input.grammar(),
        }
    }

    /// Returns the stable classification of this parse failure.
    pub fn kind(&self) -> ParseErrorKind {
        self.kind
    }

    /// Returns the append-only machine-readable code for this runtime parse failure.
    ///
    /// The code is Recursa's own. A declared rejection also carries the grammar's opaque code
    /// through [`ParseError::rejection`], which is the code a consumer reports.
    pub const fn code(&self) -> &'static str {
        match self.lexical_code {
            Some(code) => code.as_str(),
            None => self.kind.default_code(),
        }
    }

    /// Returns the message data of the rejection rule that refused this parse.
    ///
    /// Only a [`ParseErrorKind::DeclaredRejection`] carries one.
    pub const fn rejection(&self) -> Option<&'static RejectionNote> {
        self.rejection
    }

    /// Returns the concrete or zero-width failure location.
    pub fn span(&self) -> Span {
        self.span
    }

    /// Returns the primary source location for the construct that caused this failure.
    pub const fn anchor(&self) -> Span {
        self.anchor
    }

    /// The grammar-local display name of the found token, when present.
    pub fn found(&self) -> Option<&'static str> {
        self.found.and_then(|kind| self.grammar.kind_name(kind))
    }

    /// Grammar-local display names for the symbolic expectations.
    pub fn expected(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.expected
            .atoms()
            .iter()
            .filter_map(|atom| self.grammar.atom_name(*atom))
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ParseErrorKind::UnexpectedEof => formatter.write_str("unexpected end of input"),
            ParseErrorKind::LexicalError => formatter.write_str("lexical error"),
            ParseErrorKind::InvalidTokenSpan => formatter.write_str("invalid token span"),
            ParseErrorKind::GrammarMismatch => {
                formatter.write_str("input belongs to a different grammar")
            }
            ParseErrorKind::DeclaredRejection => match self.rejection {
                Some(note) => formatter.write_str(note.message()),
                None => formatter.write_str("declared rejection"),
            },
            ParseErrorKind::UnexpectedToken => {
                let found = self
                    .found
                    .and_then(|kind| self.grammar.kind_name(kind))
                    .unwrap_or("unknown token");
                write!(formatter, "unexpected {found}")
            }
        }
    }
}

impl std::error::Error for ParseError {}
