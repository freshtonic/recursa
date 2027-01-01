//! Grammar-erased, allocation-bounded explorer contracts.

use crate::input::TokenRecord;
#[cfg(feature = "arbitrary")]
use crate::parsed::ArenaSynthetic;
use crate::parsed::ViewCursor;
use crate::parsed::{ArenaAstFamily, ArenaGeneratedParse, GeneratedParse};
use crate::{
    ArenaParsed, ElementMetadata, ElementRole, GrammarInfo, Input, ParseErrorKind, Parsed,
    PrettyConfig, SourceMap, Span,
};
#[cfg(feature = "arbitrary")]
use bumpalo::Bump;
use std::fmt;

/// Grammar-local lexer producing the runtime records strict parsing consumes.
#[doc(hidden)]
pub type RawLexFn = for<'input> fn(&'input str) -> crate::input::LexResult<'input>;

/// Erased source-borrowing strict parse shared by every root family.
#[doc(hidden)]
pub type RootParseFn =
    for<'input> fn(RawLexFn, &'input str) -> Result<ExplorerDocument<'input>, ParseFailure<'input>>;

/// Erased deterministic sample callback for one root family.
#[doc(hidden)]
pub type SampleFn = fn(&[u8]) -> Result<ExplorerDocument<'static>, SampleError>;

/// Grammar-erased schema, source operations, and optional sampling for one root family.
#[derive(Clone, Copy)]
pub struct Adapter {
    /// Static schema from the same Generation as every callback.
    schema: GrammarSchemaData,
    /// Feature-selected operations available for this root.
    capabilities: Capabilities,
    /// Grammar-erased lexer callback borrowing its input.
    lex: for<'input> fn(&'input str) -> LexResult<'input>,
    /// Grammar-local lexer handed to the shared strict parse.
    raw_lex: RawLexFn,
    /// Shared strict parse instantiated for this root family.
    parse: RootParseFn,
    /// Optional static sample callback when `Arbitrary` is configured.
    sample: Option<SampleFn>,
    /// Encoded railroad-diagram plan, present when this Generation was built with `diagrams`.
    diagram_plan: Option<&'static str>,
}

impl Adapter {
    /// Returns the static schema for this grammar-root application.
    pub const fn schema(self) -> GrammarSchema {
        GrammarSchema { data: self.schema }
    }

    /// Returns the feature-selected operations supported by this adapter.
    pub const fn capabilities(self) -> Capabilities {
        self.capabilities
    }

    /// Runs the generated lexer and retains typed static token descriptors.
    pub fn lex(self, source: &str) -> LexResult<'_> {
        (self.lex)(source)
    }

    /// Parses a complete source into an explorer document with occurrence spans.
    ///
    /// Lexical errors, syntax errors, and trailing input return structured
    /// diagnostics without a partial explorer document.
    pub fn parse(self, source: &str) -> Result<ExplorerDocument<'_>, ParseFailure<'_>> {
        (self.parse)(self.raw_lex, source)
    }

    /// Produces a deterministic synthetic document from caller-supplied bytes.
    /// `None` means this root does not configure `Arbitrary`.
    pub fn sample(self, bytes: &[u8]) -> Option<Result<ExplorerDocument<'static>, SampleError>> {
        self.sample.map(|sample| sample(bytes))
    }

    /// Produces a deterministic synthetic document like [`Adapter::sample`], in one
    /// [`SampleMode`](crate::SampleMode). [`SampleMode::Plausible`](crate::SampleMode::Plausible)
    /// avoids the variants that the grammar marks `#[implausible]`, the forms that the language's
    /// parser accepts but a later step always refuses.
    #[cfg(feature = "arbitrary")]
    pub fn sample_with_mode(
        self,
        bytes: &[u8],
        mode: crate::SampleMode,
    ) -> Option<Result<ExplorerDocument<'static>, SampleError>> {
        mode.scope(|| self.sample(bytes))
    }

    /// Parses a complete source exactly like [`Adapter::parse`], additionally timing the parse
    /// and reporting the resulting explorer document's arena memory usage.
    #[cfg(feature = "statistics")]
    pub fn parse_with_statistics(
        self,
        source: &str,
    ) -> Result<(ExplorerDocument<'_>, ParseStatistics), ParseFailure<'_>> {
        let start = std::time::Instant::now();
        let document = (self.parse)(self.raw_lex, source)?;
        let elapsed = start.elapsed();
        let memory_bytes = document.memory_bytes();
        Ok((
            document,
            ParseStatistics {
                elapsed,
                memory_bytes,
            },
        ))
    }

    /// Renders a railroad (syntax) diagram SVG for the Node named `qualified_name`, with every
    /// Rustdoc link stripped since a consumer of this adapter has no documentation pages to link
    /// into.
    ///
    /// `None` when this Generation was not built with the `diagrams` feature, or when no Node in
    /// this grammar carries that qualified name.
    #[cfg(feature = "diagrams")]
    pub fn railroad_svg(self, qualified_name: &str) -> Option<String> {
        let encoded = self.diagram_plan?;
        let plan = recursa_diagrams::DiagramPlan::decode(encoded).ok()?;
        let node = plan
            .nodes
            .iter()
            .find(|node| node.semantic_key == qualified_name)?;
        let production = strip_diagram_links(node.production.clone());
        Some(recursa_diagrams::render_svg(
            &production,
            qualified_name,
            "",
        ))
    }
}

/// Recursively clears every Rustdoc link carried by a diagram production, since a running
/// Explorer adapter has no documentation pages for those links to resolve against.
#[cfg(feature = "diagrams")]
fn strip_diagram_links(node: recursa_diagrams::DiagramNode) -> recursa_diagrams::DiagramNode {
    use recursa_diagrams::DiagramNode;
    match node {
        DiagramNode::NonTerminal {
            label, reference, ..
        } => DiagramNode::NonTerminal {
            label,
            link: None,
            reference,
        },
        DiagramNode::Inline {
            label,
            reference,
            body,
            ..
        } => DiagramNode::Inline {
            label,
            link: None,
            reference,
            body: Box::new(strip_diagram_links(*body)),
        },
        DiagramNode::LinkedComment { label, .. } => {
            DiagramNode::LinkedComment { label, link: None }
        }
        DiagramNode::Annotated { note, body } => DiagramNode::Annotated {
            note,
            body: Box::new(strip_diagram_links(*body)),
        },
        DiagramNode::Sequence(items) => {
            DiagramNode::Sequence(items.into_iter().map(strip_diagram_links).collect())
        }
        DiagramNode::Choice(items) => {
            DiagramNode::Choice(items.into_iter().map(strip_diagram_links).collect())
        }
        DiagramNode::Optional(inner) => {
            DiagramNode::Optional(Box::new(strip_diagram_links(*inner)))
        }
        DiagramNode::Repeat { item, separator } => DiagramNode::Repeat {
            item: Box::new(strip_diagram_links(*item)),
            separator: Box::new(strip_diagram_links(*separator)),
        },
        other @ (DiagramNode::Empty | DiagramNode::Terminal(_) | DiagramNode::Comment(_)) => other,
    }
}

/// Timing and arena memory usage measured for one Explorer parse.
#[cfg(feature = "statistics")]
#[derive(Clone, Copy, Debug)]
pub struct ParseStatistics {
    /// Wall-clock time spent inside the strict parse.
    elapsed: std::time::Duration,
    /// Concrete AST arena memory usage, or `None` for a Nested-AST construction backend.
    memory_bytes: Option<usize>,
}

#[cfg(feature = "statistics")]
impl ParseStatistics {
    /// Returns the wall-clock time spent inside the strict parse.
    pub const fn elapsed(self) -> std::time::Duration {
        self.elapsed
    }

    /// Returns the concrete AST's arena memory usage in bytes.
    ///
    /// `None` when the root's construction backend does not materialize into an arena.
    pub const fn memory_bytes(self) -> Option<usize> {
        self.memory_bytes
    }
}

/// Stable classification of a failed explorer parse.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseDiagnosticKind {
    /// One source range was rejected by the generated lexer.
    LexicalError,
    /// A concrete token cannot begin any valid continuation.
    UnexpectedToken,
    /// Required syntax remains after the final token.
    UnexpectedEof,
    /// A generated token record contains an invalid source range.
    InvalidTokenSpan,
    /// Parser input belongs to different grammar metadata.
    GrammarMismatch,
    /// A complete root was followed by additional input.
    TrailingInput,
    /// A declared rejection rule refused a set of repetition items.
    DeclaredRejection,
}

/// One structured lexical or syntax diagnostic from [`Adapter::parse`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseDiagnostic<'input> {
    /// Stable failure classification.
    kind: ParseDiagnosticKind,
    /// Concrete or zero-width source location.
    span: Span,
    /// Exact rejected source text, empty at EOF or for an invalid generated span.
    text: &'input str,
    /// Grammar-local display name of the found token.
    found: Option<&'static str>,
    /// Grammar-local expected atoms in analysis order.
    expected: Box<[&'static str]>,
    /// Display explanation safe for an explorer consumer.
    message: Box<str>,
}

impl<'input> ParseDiagnostic<'input> {
    /// Returns the stable failure classification.
    pub const fn kind(&self) -> ParseDiagnosticKind {
        self.kind
    }

    /// Returns the concrete or zero-width source location.
    pub const fn span(&self) -> Span {
        self.span
    }

    /// Returns the exact rejected source text, or an empty string when no valid range exists.
    pub const fn text(&self) -> &'input str {
        self.text
    }

    /// Returns the grammar-local found token name, when one exists.
    pub const fn found(&self) -> Option<&'static str> {
        self.found
    }

    /// Iterates grammar-local expected atoms in deterministic analysis order.
    pub fn expected(&self) -> impl ExactSizeIterator<Item = &'static str> + '_ {
        self.expected.iter().copied()
    }

    /// Returns the display explanation for this diagnostic.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ParseDiagnostic<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

/// Strict explorer parse failure retaining the borrowed source and diagnostics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseFailure<'input> {
    /// Complete input shared by every diagnostic span.
    source: &'input str,
    /// Nonempty diagnostics in deterministic source order.
    diagnostics: Box<[ParseDiagnostic<'input>]>,
}

impl<'input> ParseFailure<'input> {
    /// Returns the complete source that failed to parse.
    pub const fn source(&self) -> &'input str {
        self.source
    }

    /// Returns the nonempty lexical or syntax diagnostics.
    pub fn diagnostics(&self) -> &[ParseDiagnostic<'input>] {
        &self.diagnostics
    }
}

/// Converts one transactional generated parse failure to the erased diagnostic contract.
pub(crate) fn parse_failure_from_error<'input>(
    source: &'input str,
    error: crate::ParseError,
) -> ParseFailure<'input> {
    let span = error.span();
    let kind = match error.kind() {
        ParseErrorKind::UnexpectedToken => ParseDiagnosticKind::UnexpectedToken,
        ParseErrorKind::UnexpectedEof => ParseDiagnosticKind::UnexpectedEof,
        ParseErrorKind::LexicalError => ParseDiagnosticKind::LexicalError,
        ParseErrorKind::InvalidTokenSpan => ParseDiagnosticKind::InvalidTokenSpan,
        ParseErrorKind::GrammarMismatch => ParseDiagnosticKind::GrammarMismatch,
        ParseErrorKind::DeclaredRejection => ParseDiagnosticKind::DeclaredRejection,
    };
    ParseFailure {
        source,
        diagnostics: vec![ParseDiagnostic {
            kind,
            span,
            text: source.get(span.range()).unwrap_or(""),
            found: error.found(),
            expected: error.expected().collect(),
            message: error.to_string().into(),
        }]
        .into_boxed_slice(),
    }
}

impl fmt::Display for ParseFailure<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.diagnostics.as_ref() {
            [diagnostic] => diagnostic.fmt(formatter),
            diagnostics => write!(
                formatter,
                "{} explorer parse diagnostics",
                diagnostics.len()
            ),
        }
    }
}

impl std::error::Error for ParseFailure<'_> {}

/// Optional operations configured for an Explorer root.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capabilities {
    /// Whether the root can render structured Pretty output.
    pretty: bool,
    /// Whether the root can generate deterministic samples.
    arbitrary: bool,
}

impl Capabilities {
    /// Reports whether Pretty rendering is available.
    pub const fn pretty(self) -> bool {
        self.pretty
    }

    /// Reports whether deterministic sample generation is available.
    pub const fn arbitrary(self) -> bool {
        self.arbitrary
    }
}

/// Failure produced while constructing a deterministic Explorer sample.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SampleError {
    /// Generator- or trait-provided explanation safe for display.
    message: Box<str>,
}

impl SampleError {
    /// Returns the display explanation for this sample failure.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for SampleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for SampleError {}

/// One grammar-erased lexical token record.
#[derive(Clone, Copy)]
pub struct Token<'input> {
    /// Complete source from which exact matched text is borrowed.
    source: &'input str,
    /// Static schema and checked matched span.
    data: LexRecordData,
}

impl<'input> Token<'input> {
    /// Returns the static token descriptor for this record.
    pub const fn schema(self) -> TokenSchema {
        TokenSchema {
            data: self.data.schema,
        }
    }

    /// Returns the exact matched source span.
    pub const fn span(self) -> Span {
        self.data.span
    }

    /// Borrows the exact matched input text.
    pub fn text(self) -> &'input str {
        self.source
            .get(self.data.span.range())
            .expect("generated explorer lex spans are UTF-8 ranges")
    }
}

/// One rejected lexical source range.
#[derive(Clone, Copy)]
pub struct LexError<'input> {
    /// Complete source from which rejected text is borrowed.
    source: &'input str,
    /// Exact rejected UTF-8 byte range.
    span: Span,
}

impl<'input> LexError<'input> {
    /// Returns the rejected source span.
    pub const fn span(self) -> Span {
        self.span
    }

    /// Borrows the exact rejected source text.
    pub fn text(self) -> &'input str {
        self.source
            .get(self.span.range())
            .expect("generated explorer lex spans are UTF-8 ranges")
    }
}

/// Grammar-erased lexical output for Explorer consumers.
pub struct LexResult<'input> {
    /// Complete source retained for token and error text.
    source: &'input str,
    /// Successful records in source order.
    tokens: Box<[LexRecordData]>,
    /// Rejected spans in source order.
    errors: Box<[Span]>,
}

impl<'input> LexResult<'input> {
    /// Returns the complete input source.
    pub const fn source(&self) -> &'input str {
        self.source
    }

    /// Iterates over successful lexical records in source order.
    pub fn tokens(&self) -> Tokens<'_, 'input> {
        Tokens {
            source: self.source,
            remaining: &self.tokens,
        }
    }

    /// Iterates over rejected source ranges in source order.
    pub fn errors(&self) -> LexErrors<'_, 'input> {
        LexErrors {
            source: self.source,
            remaining: &self.errors,
        }
    }
}

/// Exact-size iterator over grammar-erased lexical tokens.
pub struct Tokens<'records, 'input> {
    /// Source shared by every yielded token.
    source: &'input str,
    /// Records not yet yielded.
    remaining: &'records [LexRecordData],
}

impl<'input> Iterator for Tokens<'_, 'input> {
    type Item = Token<'input>;

    fn next(&mut self) -> Option<Self::Item> {
        let (data, remaining) = self.remaining.split_first()?;
        self.remaining = remaining;
        Some(Token {
            source: self.source,
            data: *data,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining.len(), Some(self.remaining.len()))
    }
}

impl ExactSizeIterator for Tokens<'_, '_> {}
impl std::iter::FusedIterator for Tokens<'_, '_> {}

/// Exact-size iterator over lexical errors.
pub struct LexErrors<'records, 'input> {
    /// Source shared by every yielded error.
    source: &'input str,
    /// Error spans not yet yielded.
    remaining: &'records [Span],
}

impl<'input> Iterator for LexErrors<'_, 'input> {
    type Item = LexError<'input>;

    fn next(&mut self) -> Option<Self::Item> {
        let (span, remaining) = self.remaining.split_first()?;
        self.remaining = remaining;
        Some(LexError {
            source: self.source,
            span: *span,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining.len(), Some(self.remaining.len()))
    }
}

impl ExactSizeIterator for LexErrors<'_, '_> {}
impl std::iter::FusedIterator for LexErrors<'_, '_> {}

/// Origin of an Explorer document and its span availability.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Provenance {
    /// Produced by parsing borrowed source with occurrence spans.
    Parsed,
    /// Constructed without source by a configured generator.
    Synthetic,
}

/// One owned Pretty result and its token-level source provenance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrettyOutput {
    /// Fully rendered source text.
    pub rendered: String,
    /// Token-level correlations from rendered ranges to parsed source.
    pub source_map: SourceMap,
}

/// Read-only, grammar-erased ownership of a parsed or synthetic root.
///
/// Construction performs one erased storage allocation. All occurrence
/// handles and iterators are lazy and allocation-free.
pub struct ExplorerDocument<'input> {
    /// One allocation owning the typed parsed root behind an erased protocol.
    storage: Box<dyn ErasedDocument + 'input>,
}

impl<'input> ExplorerDocument<'input> {
    /// Erases a complete parsed or synthetic root while retaining ownership.
    pub fn from_parsed<T>(parsed: Parsed<'input, T>) -> Self
    where
        T: ExplorerRoot + 'input,
    {
        Self {
            storage: Box::new(TypedDocument { parsed }),
        }
    }

    /// Erases a complete arena-backed parsed root while retaining its allocator.
    pub fn from_arena<F>(parsed: ArenaParsed<'input, F>) -> Self
    where
        F: ArenaAstFamily + 'input,
        for<'arena> F::Ast<'arena>: ExplorerRoot,
    {
        Self {
            storage: Box::new(ArenaTypedDocument { parsed }),
        }
    }

    /// Erases a complete arena-backed, sample-generated root while retaining its allocator.
    #[cfg(feature = "arbitrary")]
    pub fn from_arena_synthetic<F>(synthetic: ArenaSynthetic<F>) -> Self
    where
        F: ArenaAstFamily + 'input,
        for<'arena> F::Ast<'arena>: ExplorerRoot,
    {
        Self {
            storage: Box::new(ArenaSyntheticDocument { synthetic }),
        }
    }

    /// Returns whether this document was parsed or synthesized.
    pub fn provenance(&self) -> Provenance {
        self.storage.provenance()
    }

    /// Returns the complete borrowed source when this document was parsed.
    pub fn source(&self) -> Option<&str> {
        self.storage.source()
    }

    /// Returns a lazy handle to the root occurrence.
    pub fn root(&self) -> Node<'_> {
        Node {
            data: self.storage.root(),
        }
    }

    /// Returns `None` when this root does not configure `Pretty`.
    pub fn pretty(&self, config: &PrettyConfig) -> Option<PrettyOutput> {
        self.storage.pretty(config)
    }

    /// Returns the concrete AST's arena memory usage in bytes.
    ///
    /// `None` when the root's construction backend does not materialize into an arena (a Nested
    /// AST), which has no generic way to report its owned-heap footprint.
    #[cfg(feature = "statistics")]
    pub fn memory_bytes(&self) -> Option<usize> {
        self.storage.memory_bytes()
    }
}

/// Object-safe operations needed to inspect one owned typed document.
trait ErasedDocument {
    /// Reports whether the erased root was parsed or synthesized.
    fn provenance(&self) -> Provenance;
    /// Returns parsed source when available.
    fn source(&self) -> Option<&str>;
    /// Constructs a lazy erased root occurrence.
    fn root(&self) -> NodeData<'_>;
    /// Renders Pretty output when the root configured that capability.
    fn pretty(&self, config: &PrettyConfig) -> Option<PrettyOutput>;
    /// Reports arena memory usage in bytes, or `None` for a Nested-AST backend.
    #[cfg(feature = "statistics")]
    fn memory_bytes(&self) -> Option<usize>;
}

/// Typed backing allocation retained behind [`ExplorerDocument`].
struct TypedDocument<'input, T> {
    /// Complete parsed root and its occurrence provenance.
    parsed: Parsed<'input, T>,
}

impl<T: ExplorerRoot> ErasedDocument for TypedDocument<'_, T> {
    fn provenance(&self) -> Provenance {
        if self.parsed.explorer_is_synthetic() {
            Provenance::Synthetic
        } else {
            Provenance::Parsed
        }
    }

    fn source(&self) -> Option<&str> {
        self.parsed.source()
    }

    fn root(&self) -> NodeData<'_> {
        let (value, cursor) = self.parsed.explorer_parts();
        value.__recursa_explorer_node(cursor)
    }

    fn pretty(&self, config: &PrettyConfig) -> Option<PrettyOutput> {
        let (value, cursor) = self.parsed.explorer_parts();
        T::__recursa_explorer_pretty(value, cursor, config)
    }

    #[cfg(feature = "statistics")]
    fn memory_bytes(&self) -> Option<usize> {
        None
    }
}

/// Typed backing allocation for one self-contained arena parse.
struct ArenaTypedDocument<'input, F: ArenaAstFamily> {
    /// Arena owner, parsed root, source, and provenance retained as one self-referential value.
    parsed: ArenaParsed<'input, F>,
}

impl<F> ErasedDocument for ArenaTypedDocument<'_, F>
where
    F: ArenaAstFamily,
    for<'arena> F::Ast<'arena>: ExplorerRoot,
{
    fn provenance(&self) -> Provenance {
        Provenance::Parsed
    }

    fn source(&self) -> Option<&str> {
        self.parsed.source()
    }

    fn root(&self) -> NodeData<'_> {
        let (value, cursor) = self.parsed.explorer_parts();
        value.__recursa_explorer_node(cursor)
    }

    fn pretty(&self, config: &PrettyConfig) -> Option<PrettyOutput> {
        let (value, cursor) = self.parsed.explorer_parts();
        <F::Ast<'_> as ExplorerRoot>::__recursa_explorer_pretty(value, cursor, config)
    }

    #[cfg(feature = "statistics")]
    fn memory_bytes(&self) -> Option<usize> {
        Some(self.parsed.allocated_bytes())
    }
}

/// Typed backing allocation for one self-contained, sample-generated arena root.
#[cfg(feature = "arbitrary")]
struct ArenaSyntheticDocument<F: ArenaAstFamily> {
    /// Arena owner and materialized root retained as one self-referential value.
    synthetic: ArenaSynthetic<F>,
}

#[cfg(feature = "arbitrary")]
impl<F> ErasedDocument for ArenaSyntheticDocument<F>
where
    F: ArenaAstFamily,
    for<'arena> F::Ast<'arena>: ExplorerRoot,
{
    fn provenance(&self) -> Provenance {
        Provenance::Synthetic
    }

    fn source(&self) -> Option<&str> {
        None
    }

    fn root(&self) -> NodeData<'_> {
        let (value, cursor) = self.synthetic.explorer_parts();
        value.__recursa_explorer_node(cursor)
    }

    fn pretty(&self, config: &PrettyConfig) -> Option<PrettyOutput> {
        let (value, cursor) = self.synthetic.explorer_parts();
        <F::Ast<'_> as ExplorerRoot>::__recursa_explorer_pretty(value, cursor, config)
    }

    #[cfg(feature = "statistics")]
    fn memory_bytes(&self) -> Option<usize> {
        None
    }
}

/// Static schema for one generated grammar-root application.
#[derive(Clone, Copy)]
pub struct GrammarSchema {
    /// Matching generated static descriptor.
    data: GrammarSchemaData,
}

impl GrammarSchema {
    /// Returns the configured grammar name.
    pub const fn name(self) -> &'static str {
        self.data.tables.name
    }

    /// Returns the schema of this adapter's root application.
    pub const fn root(self) -> NodeSchema {
        NodeSchema {
            data: self.data.root,
        }
    }

    /// Iterates over every materialized Node schema deterministically.
    pub fn nodes(self) -> NodeSchemas {
        NodeSchemas {
            remaining: self.data.tables.nodes,
        }
    }

    /// Iterates over every content and fixed token descriptor.
    pub fn tokens(self) -> TokenSchemas {
        TokenSchemas {
            remaining: self.data.tables.tokens,
        }
    }
}

/// Static descriptor for one materialized Node application.
#[derive(Clone, Copy)]
pub struct NodeSchema {
    /// Matching generated static descriptor.
    data: &'static NodeSchemaData,
}

impl NodeSchema {
    /// Returns the declaration's short Rust name.
    pub const fn name(self) -> &'static str {
        self.data.name
    }

    /// Returns the grammar-qualified materialized application name.
    pub const fn qualified_name(self) -> &'static str {
        self.data.qualified_name
    }

    /// Iterates the elements of a struct-shaped Node.
    pub fn elements(self) -> ElementSchemas {
        ElementSchemas {
            remaining: self.data.elements,
        }
    }

    /// Iterates the variants of an enum-shaped Node.
    pub fn variants(self) -> VariantSchemas {
        VariantSchemas {
            remaining: self.data.variants,
        }
    }
}

/// Static descriptor for one enum variant.
#[derive(Clone, Copy)]
pub struct VariantSchema {
    /// Matching generated static descriptor.
    data: &'static VariantSchemaData,
}

impl VariantSchema {
    /// Returns the authored variant name.
    pub const fn name(self) -> &'static str {
        self.data.name
    }

    /// Returns the grammar-qualified variant name.
    pub const fn qualified_name(self) -> &'static str {
        self.data.qualified_name
    }

    /// Iterates this variant's source-order grammar elements.
    pub fn elements(self) -> ElementSchemas {
        ElementSchemas {
            remaining: self.data.elements,
        }
    }
}

/// Static descriptor for one source-order grammar element.
#[derive(Clone, Copy)]
pub struct ElementSchema {
    /// Matching generated static descriptor.
    data: &'static ElementSchemaData,
}

impl ElementSchema {
    /// Returns the authored field name or generated fixed-token label.
    pub const fn name(self) -> &'static str {
        self.data.name()
    }

    /// Returns whether this element is semantic or fixed syntax.
    pub const fn role(self) -> ElementRole {
        self.data.metadata.role()
    }

    /// Returns the semantic occurrence cardinality.
    pub const fn cardinality(self) -> Cardinality {
        self.data.cardinality
    }

    /// Returns the semantic Node or content-token target, when present.
    pub const fn target(self) -> Option<ElementTarget> {
        match self.data.target {
            Some(ElementTargetData::Node(data)) => Some(ElementTarget::Node(NodeSchema { data })),
            Some(ElementTargetData::ContentToken(data)) => {
                Some(ElementTarget::ContentToken(TokenSchema { data }))
            }
            None => None,
        }
    }

    /// Token descriptor for fixed syntax and content-token fields.
    pub const fn token(self) -> Option<TokenSchema> {
        match self.data.token {
            Some(data) => Some(TokenSchema { data }),
            None => None,
        }
    }
}

/// Static semantic target of an Explorer element.
#[derive(Clone, Copy)]
pub enum ElementTarget {
    /// A materialized grammar Node application.
    Node(NodeSchema),
    /// A generated content-bearing token type.
    ContentToken(TokenSchema),
}

/// Static descriptor for one grammar-local token kind.
#[derive(Clone, Copy)]
pub struct TokenSchema {
    /// Matching generated static descriptor.
    data: &'static TokenSchemaData,
}

impl TokenSchema {
    /// Returns the short token descriptor name.
    pub const fn name(self) -> &'static str {
        self.data.name
    }

    /// Returns the grammar-qualified token name.
    pub const fn qualified_name(self) -> &'static str {
        self.data.qualified_name
    }

    /// Returns the grammar-local kind display name.
    pub const fn kind(self) -> &'static str {
        self.data.kind
    }

    /// Canonical fixed spelling; content token kinds return `None`.
    pub const fn canonical_text(self) -> Option<&'static str> {
        self.data.canonical_text
    }

    /// Returns the stable CSS-neutral highlighting category.
    pub const fn highlight_class(self) -> HighlightClass {
        self.data.highlight_class
    }
}

/// Presentation-neutral lexical highlighting category.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HighlightClass {
    /// Word-shaped fixed syntax.
    Keyword,
    /// Non-word fixed syntax.
    Punctuation,
    /// Identifier-like content.
    Identifier,
    /// Literal content such as strings or numbers.
    Literal,
    /// Other content-bearing tokens.
    Content,
    /// Ignored or non-semantic lexical trivia.
    Trivia,
}

/// Type-level semantic cardinality of one grammar element.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cardinality {
    /// Exactly one occurrence.
    One,
    /// Zero or one occurrence.
    Optional,
    /// Zero or more occurrences.
    ZeroOrMore,
    /// One or more occurrences.
    OneOrMore,
    /// An optional non-empty sequence.
    OptionalOneOrMore,
}

/// Lazy grammar-erased handle to one Node or content-token occurrence.
#[derive(Clone, Copy)]
pub struct Node<'document> {
    /// Erased value, schema, active shape, and occurrence cursor.
    data: NodeData<'document>,
}

impl<'document> Node<'document> {
    /// Returns the static schema for this Node or content-token occurrence.
    pub const fn schema(self) -> OccurrenceSchema {
        match self.data.schema {
            SchemaData::Node(data) => OccurrenceSchema::Node(NodeSchema { data }),
            SchemaData::ContentToken(data) => OccurrenceSchema::ContentToken(TokenSchema { data }),
        }
    }

    /// Returns the selected enum variant, if this is an enum Node.
    pub const fn active_variant(self) -> Option<VariantSchema> {
        match self.data.active_variant {
            Some(data) => Some(VariantSchema { data }),
            None => None,
        }
    }

    /// Returns this occurrence's parsed source span when available.
    pub fn span(self) -> Option<Span> {
        self.data.cursor.span()
    }

    /// Exact matched input for a content-token leaf, or its stored text when
    /// no input span is available. Grammar Node occurrences return `None`.
    pub fn token_text(self) -> Option<&'document str> {
        match self.data.schema {
            SchemaData::Node(_) => None,
            SchemaData::ContentToken(_) => Some(
                self.data
                    .cursor
                    .text()
                    .unwrap_or(self.data.stored_text.unwrap_or("")),
            ),
        }
    }

    /// Iterates the active shape's elements in source order.
    pub fn elements(self) -> Elements<'document> {
        let schemas = match (self.data.schema, self.data.active_variant) {
            (SchemaData::Node(_), Some(variant)) => variant.elements,
            (SchemaData::Node(schema), None) => schema.elements,
            (SchemaData::ContentToken(_), _) => &[],
        };
        Elements {
            node: self,
            schemas,
            index: 0,
        }
    }
}

/// Lazy handle to one element occurrence within a Node shape.
#[derive(Clone, Copy)]
pub struct Element<'document> {
    /// Parent Node occurrence owning this element.
    node: Node<'document>,
    /// Static element descriptor from the active shape.
    schema: &'static ElementSchemaData,
    /// Source-order element ordinal used by generated child access.
    index: usize,
    /// Provenance cursor for this element occurrence.
    cursor: ViewCursor<'document>,
}

impl<'document> Element<'document> {
    /// Returns this occurrence's static element descriptor.
    pub const fn schema(self) -> ElementSchema {
        ElementSchema { data: self.schema }
    }

    /// Returns the combined span of this element occurrence when parsed.
    pub fn span(self) -> Option<Span> {
        self.cursor.span()
    }

    /// Exact matched fixed-token text, or its canonical spelling if synthetic.
    pub fn text(self) -> Option<&'document str> {
        if self.schema.metadata.role() != ElementRole::FixedToken {
            return None;
        }
        self.cursor
            .text()
            .or_else(|| self.schema.token.and_then(|token| token.canonical_text))
    }

    /// Lazily iterates semantic child occurrences in repetition order.
    pub fn children(self) -> Children<'document> {
        Children {
            element: self,
            index: 0,
            len: self.field().len(),
        }
    }

    /// Returns the erased semantic field for this element in the active shape.
    fn field(self) -> ExplorerField<'document> {
        self.node.data.value.__recursa_explorer_field(self.index)
    }
}

/// The occurrence of every value of a parsed document, by the value's address and type.
///
/// Analyses that walk the semantic AST by plain references use it to find any value's span or
/// view without carrying the parent's view: build it once from a parsed root, then ask it about
/// any node or content token reached from that root. Zero-sized values all share one address,
/// so they are not indexed and are never found.
pub struct NodeIndex<'document> {
    /// The occurrence cursor of each indexed value, by address and type name.
    cursors: std::collections::HashMap<(usize, &'static str), ViewCursor<'document>>,
}

impl<'document> NodeIndex<'document> {
    /// Indexes every value reachable from `root` at `cursor`.
    pub(crate) fn new(root: &'document dyn ExplorerNode, cursor: ViewCursor<'document>) -> Self {
        let mut index = Self {
            cursors: std::collections::HashMap::new(),
        };
        let mut pending = vec![Node {
            data: root.__recursa_explorer_node(cursor),
        }];
        while let Some(node) = pending.pop() {
            let value = node.data.value;
            if std::mem::size_of_val(value) != 0 {
                let address = (value as *const dyn ExplorerNode).cast::<()>() as usize;
                index
                    .cursors
                    .insert((address, value.__recursa_type_name()), node.data.cursor);
            }
            for element in node.elements() {
                pending.extend(element.children());
            }
        }
        index
    }

    /// Returns the occurrence cursor of `value`, when the index holds it. A boxed value is
    /// found by the value it holds.
    #[doc(hidden)]
    pub fn cursor<T: ExplorerNode + ?Sized>(&self, value: &T) -> Option<ViewCursor<'document>> {
        self.cursors
            .get(&(value.__recursa_address(), value.__recursa_type_name()))
            .copied()
    }

    /// Returns the source span of the value at `address` with type `type_name`, as
    /// `ExplorerNode::__recursa_address` and `__recursa_type_name` report them. Lets a caller
    /// that keyed a table by those two find a span again without the value.
    #[doc(hidden)]
    pub fn span_at(&self, address: usize, type_name: &'static str) -> Option<Span> {
        self.cursors.get(&(address, type_name))?.span()
    }

    /// Returns the source span of `value`, when the index holds it and the parse kept spans.
    pub fn span<T: ExplorerNode + ?Sized>(&self, value: &T) -> Option<Span> {
        self.cursor(value)?.span()
    }

    /// Returns the provenance-bearing view of `value`, when the index holds it.
    pub fn view<T: crate::Node + ExplorerNode>(
        &self,
        value: &'document T,
    ) -> Option<T::View<'document>> {
        Some(value.__view(self.cursor(value)?))
    }

    /// The number of indexed values.
    pub fn len(&self) -> usize {
        self.cursors.len()
    }

    /// Whether the index holds no value.
    pub fn is_empty(&self) -> bool {
        self.cursors.is_empty()
    }
}

/// Finds the occurrence cursor of `child`, a value stored directly in `parent`.
///
/// Generated `View::child_view` calls this: it walks the parent's active elements through the
/// generated Explorer field protocol and matches the child by address, so a view reaches any
/// child's span without a generated accessor per field. A child behind a `Box` matches by the
/// address of the boxed value. Returns `None` when `child` is not one of `parent`'s children.
#[doc(hidden)]
pub fn child_cursor<'document>(
    parent: &'document dyn ExplorerNode,
    cursor: ViewCursor<'document>,
    child: *const (),
) -> Option<ViewCursor<'document>> {
    let node = Node {
        data: parent.__recursa_explorer_node(cursor),
    };
    for element in node.elements() {
        let field = element.field();
        for index in 0..field.len() {
            let Some(value) = field.get(index) else {
                continue;
            };
            let found = std::ptr::addr_eq(value as *const dyn ExplorerNode, child) || {
                let inner = value.__recursa_explorer_node(ViewCursor::detached()).value;
                std::ptr::addr_eq(inner as *const dyn ExplorerNode, child)
            };
            if found {
                let mut cursor = cursor.child(element.index).child(index);
                if let Some(attachment_child) = element.schema.attachment_child {
                    cursor = cursor.child(attachment_child);
                }
                return Some(cursor);
            }
        }
    }
    None
}

/// Typed static descriptor for a Node occurrence.
#[derive(Clone, Copy)]
pub enum OccurrenceSchema {
    /// A materialized grammar Node application.
    Node(NodeSchema),
    /// A generated content-bearing token type.
    ContentToken(TokenSchema),
}

/// Exact-size iterator over one active Node shape's elements.
pub struct Elements<'document> {
    /// Node occurrence whose generated body supplies children.
    node: Node<'document>,
    /// Active shape's static element descriptors.
    schemas: &'static [ElementSchemaData],
    /// Next source-order element ordinal.
    index: usize,
}

impl<'document> Iterator for Elements<'document> {
    type Item = Element<'document>;

    fn next(&mut self) -> Option<Self::Item> {
        let schema = self.schemas.get(self.index)?;
        let index = self.index;
        self.index += 1;
        Some(Element {
            node: self.node,
            schema,
            index,
            cursor: self.node.data.cursor.child(index),
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.schemas.len().saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for Elements<'_> {}
impl std::iter::FusedIterator for Elements<'_> {}

/// Exact-size iterator over one semantic element's child occurrences.
pub struct Children<'document> {
    /// Element occurrence whose generated body supplies children.
    element: Element<'document>,
    /// Next repeated child ordinal.
    index: usize,
    /// Total child occurrences fixed when the iterator is constructed.
    len: usize,
}

impl<'document> Iterator for Children<'document> {
    type Item = Node<'document>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.len {
            return None;
        }
        let index = self.index;
        self.index += 1;
        let element = self.element;
        let child = element.field().get(index)?;
        let mut cursor = element.node.data.cursor.child(element.index).child(index);
        if let Some(attachment_child) = element.schema.attachment_child {
            cursor = cursor.child(attachment_child);
        }
        Some(Node {
            data: child.__recursa_explorer_node(cursor),
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.len.saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for Children<'_> {}
impl std::iter::FusedIterator for Children<'_> {}

/// Defines an exact-size iterator over generated static schema descriptors.
macro_rules! static_iterator {
    ($name:ident, $data:ty, $item:ty, $map:expr) => {
        #[doc = concat!("Iterator over generated `", stringify!($data), "` descriptors.")]
        pub struct $name {
            /// Static descriptors not yet yielded.
            remaining: &'static [&'static $data],
        }

        impl Iterator for $name {
            type Item = $item;

            fn next(&mut self) -> Option<Self::Item> {
                let (data, remaining) = self.remaining.split_first()?;
                self.remaining = remaining;
                Some(($map)(*data))
            }

            fn size_hint(&self) -> (usize, Option<usize>) {
                (self.remaining.len(), Some(self.remaining.len()))
            }
        }

        impl ExactSizeIterator for $name {}
        impl std::iter::FusedIterator for $name {}
    };
}

static_iterator!(NodeSchemas, NodeSchemaData, NodeSchema, |data| NodeSchema {
    data
});
static_iterator!(VariantSchemas, VariantSchemaData, VariantSchema, |data| {
    VariantSchema { data }
});
static_iterator!(TokenSchemas, TokenSchemaData, TokenSchema, |data| {
    TokenSchema { data }
});

/// Exact-size iterator over source-order element schemas.
pub struct ElementSchemas {
    /// Static descriptors not yet yielded.
    remaining: &'static [ElementSchemaData],
}

impl Iterator for ElementSchemas {
    type Item = ElementSchema;

    fn next(&mut self) -> Option<Self::Item> {
        let (data, remaining) = self.remaining.split_first()?;
        self.remaining = remaining;
        Some(ElementSchema { data })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining.len(), Some(self.remaining.len()))
    }
}

impl ExactSizeIterator for ElementSchemas {}
impl std::iter::FusedIterator for ElementSchemas {}

#[doc(hidden)]
/// Generated grammar-wide schema tables shared by every root adapter.
pub struct GrammarTablesData {
    /// Configured grammar name.
    name: &'static str,
    /// Deterministically ordered Node applications.
    nodes: &'static [&'static NodeSchemaData],
    /// Deterministically ordered token descriptors.
    tokens: &'static [&'static TokenSchemaData],
}

#[doc(hidden)]
#[derive(Clone, Copy)]
/// Schema backing one [`GrammarSchema`] handle: the shared tables plus one root.
pub struct GrammarSchemaData {
    /// Grammar-wide tables emitted once per Generation.
    tables: &'static GrammarTablesData,
    /// Root materialized application.
    root: &'static NodeSchemaData,
}

#[doc(hidden)]
/// Generated static schema backing one [`NodeSchema`] handle.
pub struct NodeSchemaData {
    /// Short declaration name.
    name: &'static str,
    /// Grammar-qualified materialized application name.
    qualified_name: &'static str,
    /// Struct-shaped elements, empty for enum Nodes.
    elements: &'static [ElementSchemaData],
    /// Enum variants, empty for struct Nodes.
    variants: &'static [&'static VariantSchemaData],
}

#[doc(hidden)]
/// Generated static schema backing one [`VariantSchema`] handle.
pub struct VariantSchemaData {
    /// Authored variant name.
    name: &'static str,
    /// Grammar-qualified variant name.
    qualified_name: &'static str,
    /// Source-order elements for this variant.
    elements: &'static [ElementSchemaData],
}

#[doc(hidden)]
#[derive(Clone, Copy)]
/// Generated static schema backing one [`ElementSchema`] handle.
pub struct ElementSchemaData {
    /// The element's name and role, shared with the parser's provenance element table.
    metadata: &'static ElementMetadata,
    /// Type-level semantic cardinality.
    cardinality: Cardinality,
    /// Semantic target, absent for fixed syntax.
    target: Option<ElementTargetData>,
    /// Token descriptor for fixed syntax and content-token fields.
    token: Option<&'static TokenSchemaData>,
    /// Attachment child ordinal that owns each semantic child occurrence.
    attachment_child: Option<usize>,
}

impl ElementSchemaData {
    /// The element's name; generated element metadata always names its element.
    const fn name(&self) -> &'static str {
        match self.metadata.name() {
            Some(name) => name,
            None => "",
        }
    }
}

#[doc(hidden)]
#[derive(Clone, Copy)]
/// Generated representation of an element's semantic target.
pub enum ElementTargetData {
    /// Target is another materialized Node application.
    Node(
        /// Static schema for the materialized Node application.
        &'static NodeSchemaData,
    ),
    /// Target is a content-bearing token type.
    ContentToken(
        /// Static schema for the content-bearing token type.
        &'static TokenSchemaData,
    ),
}

#[doc(hidden)]
/// Generated static schema backing one [`TokenSchema`] handle.
pub struct TokenSchemaData {
    /// Short token name.
    name: &'static str,
    /// Grammar-qualified token name.
    qualified_name: &'static str,
    /// Grammar-local token-kind display name.
    kind: &'static str,
    /// Canonical fixed spelling, absent for content tokens.
    canonical_text: Option<&'static str>,
    /// Presentation-neutral highlighting category.
    highlight_class: HighlightClass,
}

#[doc(hidden)]
#[derive(Clone, Copy)]
/// Generated erased lexical record validated against source.
pub struct LexRecordData {
    /// Static token descriptor for the matched kind.
    schema: &'static TokenSchemaData,
    /// Exact matched source range.
    span: Span,
}

#[doc(hidden)]
#[derive(Clone, Copy)]
/// Generated erased Node occurrence returned through the lazy protocol.
pub struct NodeData<'document> {
    /// Semantic value implementing the matching generated child protocol.
    value: &'document dyn ExplorerNode,
    /// Static Node or content-token schema.
    schema: SchemaData,
    /// Selected enum variant for Node occurrences.
    active_variant: Option<&'static VariantSchemaData>,
    /// Parsed-provenance cursor for this occurrence.
    cursor: ViewCursor<'document>,
    /// Content-token storage used when no parsed span exists.
    stored_text: Option<&'document str>,
}

/// Internal discriminant between Node and content-token occurrence schemas.
#[derive(Clone, Copy)]
enum SchemaData {
    /// Grammar Node schema.
    Node(&'static NodeSchemaData),
    /// Content-bearing token schema.
    ContentToken(&'static TokenSchemaData),
}

/// Private lazy protocol implemented by matching generated Node bodies.
///
/// # Safety
/// Implementations must return schema entries and semantic field references
/// from the same Generation and active Node shape.
#[doc(hidden)]
pub unsafe trait ExplorerNode {
    /// Returns this value's active schema, occurrence cursor, and erased value.
    fn __recursa_explorer_node<'document>(
        &'document self,
        cursor: ViewCursor<'document>,
    ) -> NodeData<'document>;

    /// Returns the erased semantic field behind one active element ordinal.
    ///
    /// Child counting and child cursors derive from this field and the static
    /// element schema, so generated bodies carry no per-element traversal code.
    fn __recursa_explorer_field(&self, element: usize) -> ExplorerField<'_>;

    /// Names the concrete type of this value, so a [`NodeIndex`] tells apart a struct and its
    /// first field, which share an address. Wrappers forward to the value they hold.
    fn __recursa_type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }

    /// The address of this value, by which a [`NodeIndex`] finds it. Wrappers forward to the
    /// value they hold.
    fn __recursa_address(&self) -> usize {
        (self as *const Self).cast::<()>() as usize
    }
}

unsafe impl<T: ExplorerNode + ?Sized> ExplorerNode for Box<T> {
    fn __recursa_explorer_node<'document>(
        &'document self,
        cursor: ViewCursor<'document>,
    ) -> NodeData<'document> {
        (**self).__recursa_explorer_node(cursor)
    }

    fn __recursa_explorer_field(&self, element: usize) -> ExplorerField<'_> {
        (**self).__recursa_explorer_field(element)
    }

    fn __recursa_type_name(&self) -> &'static str {
        (**self).__recursa_type_name()
    }

    fn __recursa_address(&self) -> usize {
        (**self).__recursa_address()
    }
}

unsafe impl<T: ExplorerNode + ?Sized> ExplorerNode for &T {
    fn __recursa_explorer_node<'document>(
        &'document self,
        cursor: ViewCursor<'document>,
    ) -> NodeData<'document> {
        (**self).__recursa_explorer_node(cursor)
    }

    fn __recursa_explorer_field(&self, element: usize) -> ExplorerField<'_> {
        (**self).__recursa_explorer_field(element)
    }

    fn __recursa_type_name(&self) -> &'static str {
        (**self).__recursa_type_name()
    }

    fn __recursa_address(&self) -> usize {
        (**self).__recursa_address()
    }
}

unsafe impl<T: ExplorerNode + ?Sized> ExplorerNode for bumpalo::boxed::Box<'_, T> {
    fn __recursa_explorer_node<'document>(
        &'document self,
        cursor: ViewCursor<'document>,
    ) -> NodeData<'document> {
        (**self).__recursa_explorer_node(cursor)
    }

    fn __recursa_explorer_field(&self, element: usize) -> ExplorerField<'_> {
        (**self).__recursa_explorer_field(element)
    }

    fn __recursa_type_name(&self) -> &'static str {
        (**self).__recursa_type_name()
    }

    fn __recursa_address(&self) -> usize {
        (**self).__recursa_address()
    }
}

#[doc(hidden)]
#[derive(Clone, Copy)]
/// Erased semantic content of one grammar element in an active Node shape.
pub enum ExplorerField<'document> {
    /// Fixed syntax, or an absent optional child.
    None,
    /// Exactly one present child value.
    One(
        /// Erased child value implementing the generated Node protocol.
        &'document dyn ExplorerNode,
    ),
    /// A repeated child sequence in source order.
    Many(
        /// Erased indexed access to the repeated child values.
        &'document dyn ExplorerSeq,
    ),
}

impl<'document> ExplorerField<'document> {
    /// Number of child occurrences behind this field.
    fn len(self) -> usize {
        match self {
            Self::None => 0,
            Self::One(_) => 1,
            Self::Many(values) => values.len(),
        }
    }

    /// One child value by repetition ordinal.
    fn get(self, index: usize) -> Option<&'document dyn ExplorerNode> {
        match self {
            Self::None => None,
            Self::One(value) => (index == 0).then_some(value),
            Self::Many(values) => values.get(index),
        }
    }
}

/// Erased indexed access to a repeated semantic field.
#[doc(hidden)]
pub trait ExplorerSeq {
    /// Number of child values.
    fn len(&self) -> usize;
    /// Whether there are no child values.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// One child value by repetition ordinal.
    fn get(&self, index: usize) -> Option<&dyn ExplorerNode>;
}

impl<T: ExplorerNode> ExplorerSeq for Vec<T> {
    fn len(&self) -> usize {
        Vec::len(self)
    }

    fn get(&self, index: usize) -> Option<&dyn ExplorerNode> {
        // `self.get(index)` would call this method again.
        <[T]>::get(self, index).map(|value| value as &dyn ExplorerNode)
    }
}

impl<T: ExplorerNode> ExplorerSeq for bumpalo::collections::Vec<'_, T> {
    fn len(&self) -> usize {
        bumpalo::collections::Vec::len(self)
    }

    fn get(&self, index: usize) -> Option<&dyn ExplorerNode> {
        self.as_slice()
            .get(index)
            .map(|value| value as &dyn ExplorerNode)
    }
}

impl<T: ExplorerNode> ExplorerSeq for crate::Vec1<T> {
    fn len(&self) -> usize {
        crate::Vec1::len(self)
    }

    fn get(&self, index: usize) -> Option<&dyn ExplorerNode> {
        self.as_slice()
            .get(index)
            .map(|value| value as &dyn ExplorerNode)
    }
}

impl<T: ExplorerNode> ExplorerSeq for crate::ArenaVec1<'_, T> {
    fn len(&self) -> usize {
        crate::ArenaVec1::len(self)
    }

    fn get(&self, index: usize) -> Option<&dyn ExplorerNode> {
        self.as_slice()
            .get(index)
            .map(|value| value as &dyn ExplorerNode)
    }
}

#[doc(hidden)]
/// Erases one required child value.
pub fn field_one<T: ExplorerNode>(value: &T) -> ExplorerField<'_> {
    ExplorerField::One(value)
}

#[doc(hidden)]
/// Erases one optional child value.
pub fn field_optional<T: ExplorerNode>(value: Option<&T>) -> ExplorerField<'_> {
    value.map_or(ExplorerField::None, |value| ExplorerField::One(value))
}

#[doc(hidden)]
/// Erases one repeated child sequence.
pub fn field_many<S: ExplorerSeq>(values: &S) -> ExplorerField<'_> {
    ExplorerField::Many(values)
}

#[doc(hidden)]
/// Erases one optional repeated child sequence.
pub fn field_optional_many<S: ExplorerSeq>(values: Option<&S>) -> ExplorerField<'_> {
    values.map_or(ExplorerField::None, |values| ExplorerField::Many(values))
}

/// Private root protocol implemented only for generated source-visible roots.
///
/// # Safety
/// The Pretty rendering must belong to the same Generation as the Node.
#[doc(hidden)]
pub unsafe trait ExplorerRoot: ExplorerNode + Sized {
    /// Renders parsed or synthetic Pretty output; roots without `Pretty` report none.
    fn __recursa_explorer_pretty(
        value: &Self,
        cursor: ViewCursor<'_>,
        config: &PrettyConfig,
    ) -> Option<PrettyOutput> {
        let _ = (value, cursor, config);
        None
    }
}

/// Private root family naming one materialized root application for every input lifetime.
///
/// Generated code implements this for the `'static` spelling of a root type so the
/// shared generic root operations can be instantiated once per family instead of
/// being emitted once per Node.
///
/// # Safety
/// `Root` must be the same generated Node type for every lifetime.
#[doc(hidden)]
pub unsafe trait ExplorerRootFamily: 'static {
    /// The root Node type for one input lifetime.
    type Root<'input>: GeneratedParse<'input> + ExplorerRoot + 'input;
}

/// Private root family for one arena-backed materialized root application.
///
/// # Safety
/// `Root` must select one generated arena family whose AST is the same Explorer Node for every
/// allocator lifetime.
#[doc(hidden)]
pub unsafe trait ArenaExplorerRootFamily: 'static {
    /// Input-lifetime spelling carrying the generated arena parsing implementation.
    type Root<'input>: ArenaGeneratedParse<'input> + 'input;

    /// Parses one source through this family's concrete lifetime-parametric root.
    fn parse<'input>(
        lex: RawLexFn,
        source: &'input str,
    ) -> Result<ExplorerDocument<'input>, ParseFailure<'input>>;
}

/// Private root family for one arena-backed, Arbitrary-sample-generated root application.
///
/// `arbitrary::Arbitrary::arbitrary(u)` has no channel for an allocator handle, so an arena
/// AST's own field types (`ArenaBox`/`ArenaVec`/`ArenaVec1`) cannot implement it directly.
/// Generated code instead binds [`Seed`](Self::Seed) to an always-heap mirror type it emits
/// alongside the primary AST (`Box`/`Vec`/`Vec1` standing in for the arena containers), reusing
/// ordinary Nested-AST `Arbitrary` codegen unmodified, and implements
/// [`materialize`](Self::materialize) as a purely mechanical, recursive copy from a sampled seed
/// value into a freshly arena-allocated root — no interaction with `Unstructured` at all, since
/// every random choice was already made while sampling the seed.
///
/// # Safety
/// `Ast` must be the same generated arena family [`ArenaAstFamily::Ast`] names for every allocator
/// lifetime, and `materialize` must allocate its result entirely within the arena it is given.
#[cfg(feature = "arbitrary")]
#[doc(hidden)]
pub unsafe trait ArenaArbitraryRootFamily: ArenaAstFamily {
    /// The family's own always-heap mirror of its root type, sampled directly via `Arbitrary`.
    type Seed: for<'seed> arbitrary::Arbitrary<'seed>;

    /// Copies one sampled seed value into a freshly arena-allocated root, field by field.
    fn materialize<'arena>(seed: Self::Seed, bump: &'arena Bump) -> Self::Ast<'arena>;
}

/// Samples one root through its family's Arbitrary-configured seed type, then mechanically
/// materializes it into a freshly arena-allocated document.
#[cfg(feature = "arbitrary")]
#[doc(hidden)]
pub fn sample_arena_root<F: ArenaArbitraryRootFamily + 'static>(
    bytes: &[u8],
) -> Result<ExplorerDocument<'static>, SampleError>
where
    for<'arena> F::Ast<'arena>: ExplorerRoot,
{
    let mut input = arbitrary::Unstructured::new(bytes);
    let seed = <F::Seed as arbitrary::Arbitrary<'_>>::arbitrary(&mut input)
        .map_err(|error| sample_error(error.to_string()))?;
    let synthetic = crate::parsed::ArenaSynthetic::<F>::new(|bump| F::materialize(seed, bump));
    Ok(ExplorerDocument::from_arena_synthetic(synthetic))
}

/// Tests one complete strict root against a generated static variant identity.
#[cfg(feature = "spans")]
pub(crate) fn parsed_active_variant_is<T: ExplorerRoot>(
    parsed: &Parsed<'_, T>,
    expected: &'static VariantSchemaData,
) -> bool {
    let (value, cursor) = parsed.explorer_parts();
    value
        .__recursa_explorer_node(cursor)
        .active_variant
        .is_some_and(|active| std::ptr::eq(active, expected))
}

/// Tests one arena-backed strict root against a generated static variant identity.
#[cfg(feature = "spans")]
pub(crate) fn arena_parsed_active_variant_is<F>(
    parsed: &ArenaParsed<'_, F>,
    expected: &'static VariantSchemaData,
) -> bool
where
    F: ArenaAstFamily,
    for<'arena> F::Ast<'arena>: ExplorerRoot,
{
    let (value, cursor) = parsed.explorer_parts();
    value
        .__recursa_explorer_node(cursor)
        .active_variant
        .is_some_and(|active| std::ptr::eq(active, expected))
}

/// Reports whether one static variant belongs directly to the selected root.
#[cfg(feature = "spans")]
pub(crate) fn root_contains_variant(
    root: &'static NodeSchemaData,
    variant: &'static VariantSchemaData,
) -> bool {
    root.variants
        .iter()
        .any(|candidate| std::ptr::eq(*candidate, variant))
}

#[doc(hidden)]
/// Constructs the generated grammar-wide schema tables under the matching protocol.
pub const fn grammar_tables(
    name: &'static str,
    nodes: &'static [&'static NodeSchemaData],
    tokens: &'static [&'static TokenSchemaData],
) -> GrammarTablesData {
    GrammarTablesData {
        name,
        nodes,
        tokens,
    }
}

#[doc(hidden)]
/// Constructs generated static Node schema under the matching protocol.
pub const fn node_schema(
    name: &'static str,
    qualified_name: &'static str,
    elements: &'static [ElementSchemaData],
    variants: &'static [&'static VariantSchemaData],
) -> NodeSchemaData {
    NodeSchemaData {
        name,
        qualified_name,
        elements,
        variants,
    }
}

#[doc(hidden)]
/// Constructs generated static variant schema under the matching protocol.
pub const fn variant_schema(
    name: &'static str,
    qualified_name: &'static str,
    elements: &'static [ElementSchemaData],
) -> VariantSchemaData {
    VariantSchemaData {
        name,
        qualified_name,
        elements,
    }
}

#[doc(hidden)]
/// Constructs generated static element schema under the matching protocol.
pub const fn element_schema(
    metadata: &'static ElementMetadata,
    cardinality: Cardinality,
    target: Option<ElementTargetData>,
    token: Option<&'static TokenSchemaData>,
    attachment_child: Option<usize>,
) -> ElementSchemaData {
    ElementSchemaData {
        metadata,
        cardinality,
        target,
        token,
        attachment_child,
    }
}

#[doc(hidden)]
/// Wraps a Node schema as a generated element target.
pub const fn node_target(schema: &'static NodeSchemaData) -> ElementTargetData {
    ElementTargetData::Node(schema)
}

#[doc(hidden)]
/// Wraps a content-token schema as a generated element target.
pub const fn content_token_target(schema: &'static TokenSchemaData) -> ElementTargetData {
    ElementTargetData::ContentToken(schema)
}

#[doc(hidden)]
/// Constructs generated static token schema under the matching protocol.
pub const fn token_schema(
    name: &'static str,
    qualified_name: &'static str,
    kind: &'static str,
    canonical_text: Option<&'static str>,
    highlight_class: HighlightClass,
) -> TokenSchemaData {
    TokenSchemaData {
        name,
        qualified_name,
        kind,
        canonical_text,
        highlight_class,
    }
}

#[doc(hidden)]
/// Constructs a lazy grammar Node occurrence from matching generated parts.
pub fn node<'document>(
    value: &'document dyn ExplorerNode,
    schema: &'static NodeSchemaData,
    active_variant: Option<&'static VariantSchemaData>,
    cursor: ViewCursor<'document>,
) -> NodeData<'document> {
    NodeData {
        value,
        schema: SchemaData::Node(schema),
        active_variant,
        cursor,
        stored_text: None,
    }
}

#[doc(hidden)]
/// Preserves a child occurrence's inferred document lifetime across emission.
pub fn node_child(data: NodeData<'_>) -> NodeData<'_> {
    data
}

#[doc(hidden)]
/// Constructs a content-token leaf from matching generated parts.
pub fn token_node<'document>(
    value: &'document dyn ExplorerNode,
    schema: &'static TokenSchemaData,
    cursor: ViewCursor<'document>,
    stored_text: &'document str,
) -> NodeData<'document> {
    NodeData {
        value,
        schema: SchemaData::ContentToken(schema),
        active_variant: None,
        cursor,
        stored_text: Some(stored_text),
    }
}

#[doc(hidden)]
/// Converts the runtime Pretty tuple into Explorer-owned output.
pub fn pretty_output((rendered, source_map): (String, SourceMap)) -> PrettyOutput {
    PrettyOutput {
        rendered,
        source_map,
    }
}

#[doc(hidden)]
/// Constructs an erased deterministic sample failure.
pub fn sample_error(message: impl Into<Box<str>>) -> SampleError {
    SampleError {
        message: message.into(),
    }
}

#[doc(hidden)]
/// Constructs one generated erased lexical record.
pub const fn lex_record(schema: &'static TokenSchemaData, span: Span) -> LexRecordData {
    LexRecordData { schema, span }
}

#[doc(hidden)]
/// Collects generated lexical records and errors into Explorer output.
pub fn lex_result<'input>(
    source: &'input str,
    tokens: impl IntoIterator<Item = LexRecordData>,
    errors: impl IntoIterator<Item = Span>,
) -> LexResult<'input> {
    LexResult {
        source,
        tokens: tokens.into_iter().collect(),
        errors: errors.into_iter().collect(),
    }
}

/// Lexes and strictly parses one root family's document.
///
/// One instantiation per family replaces one generated parse callback per Node.
/// The input lifetime stays late-bound, so the instantiated item coerces to
/// [`RootParseFn`].
#[doc(hidden)]
pub fn parse_root<'input, F: ExplorerRootFamily>(
    lex: RawLexFn,
    source: &'input str,
) -> Result<ExplorerDocument<'input>, ParseFailure<'input>> {
    let lexed = lex(source);
    let grammar = <F::Root<'input> as GeneratedParse<'input>>::grammar();
    let lexical_errors = lexed
        .records()
        .iter()
        .filter(|record| record.kind == grammar.lexical_error_kind)
        .map(|record| record.span)
        .collect::<Vec<_>>();
    let mut input = lexed.input(grammar);
    parse_document::<F::Root<'input>, ()>(&mut input, lexical_errors)
}

/// Lexes and strictly parses one arena-backed root family's document.
#[doc(hidden)]
pub fn parse_arena_root<'input, F: ArenaExplorerRootFamily>(
    lex: RawLexFn,
    source: &'input str,
) -> Result<ExplorerDocument<'input>, ParseFailure<'input>> {
    F::parse(lex, source)
}

/// Concrete arena root implementation named from one generated family method.
#[doc(hidden)]
pub fn parse_arena_typed_root<'input, T>(
    lex: RawLexFn,
    source: &'input str,
) -> Result<ExplorerDocument<'input>, ParseFailure<'input>>
where
    T: ArenaGeneratedParse<'input>,
    T::Family: 'input,
    for<'arena> <T::Family as ArenaAstFamily>::Ast<'arena>: ExplorerRoot,
{
    let lexed = lex(source);
    let grammar = T::grammar();
    let lexical_errors = lexed
        .records()
        .iter()
        .filter(|record| record.kind == grammar.lexical_error_kind)
        .map(|record| record.span)
        .collect::<Vec<_>>();
    if !lexical_errors.is_empty() {
        return Err(ParseFailure {
            source,
            diagnostics: lexical_errors
                .into_iter()
                .map(|span| ParseDiagnostic {
                    kind: ParseDiagnosticKind::LexicalError,
                    span,
                    text: source.get(span.range()).unwrap_or(""),
                    found: None,
                    expected: Box::new([]),
                    message: "unrecognized input".into(),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        });
    }
    let mut input = lexed.input(grammar);
    let parsed = crate::parsed::parse_arena_spanned::<T, ()>(&mut input)
        .map_err(|error| parse_failure_from_error(source, error))?;
    if let Some(record) = input.peek(0) {
        return Err(ParseFailure {
            source,
            diagnostics: vec![trailing_input_diagnostic(source, grammar, record)]
                .into_boxed_slice(),
        });
    }
    Ok(ExplorerDocument::from_arena(parsed))
}

/// Produces one root family's deterministic synthetic document.
///
/// One instantiation per family replaces one generated sample callback per Node.
#[cfg(feature = "arbitrary")]
#[doc(hidden)]
pub fn sample_root<F: ExplorerRootFamily>(
    bytes: &[u8],
) -> Result<ExplorerDocument<'static>, SampleError>
where
    for<'bytes> F::Root<'static>: arbitrary::Arbitrary<'bytes>,
{
    let mut input = arbitrary::Unstructured::new(bytes);
    let value = <F::Root<'static> as arbitrary::Arbitrary<'_>>::arbitrary(&mut input)
        .map_err(|error| sample_error(error.to_string()))?;
    Ok(ExplorerDocument::from_parsed(Parsed::synthetic(value)))
}

/// Renders structured Pretty output for a root that configures `Pretty`.
#[doc(hidden)]
pub fn pretty_root<T: crate::Pretty>(
    value: &T,
    cursor: ViewCursor<'_>,
    config: &PrettyConfig,
) -> Option<PrettyOutput> {
    let mut context = crate::PrettyContext::with_config(*config);
    context
        .with_cursor(cursor, |context| value.pretty(context))
        .expect("rendering into a structured sink cannot fail");
    let (rendered, source_map) = context.finish_mapped();
    Some(pretty_output((rendered, source_map)))
}

/// Runs one generated root parser as a strict grammar-erased transaction.
///
/// Lexical errors take precedence and are all retained. A successful root
/// parse must also consume every token before its typed value is erased.
///
fn parse_document<'input, T, A>(
    input: &mut Input<'input, A>,
    lexical_errors: impl IntoIterator<Item = Span>,
) -> Result<ExplorerDocument<'input>, ParseFailure<'input>>
where
    T: GeneratedParse<'input, A> + ExplorerRoot + 'input,
{
    let source = input.source();
    let lexical_diagnostics = lexical_errors
        .into_iter()
        .map(|span| ParseDiagnostic {
            kind: ParseDiagnosticKind::LexicalError,
            span,
            text: source.get(span.range()).unwrap_or(""),
            found: None,
            expected: Box::new([]),
            message: "unrecognized input".into(),
        })
        .collect::<Vec<_>>();
    if !lexical_diagnostics.is_empty() {
        return Err(ParseFailure {
            source,
            diagnostics: lexical_diagnostics.into_boxed_slice(),
        });
    }

    let parsed = crate::parsed::parse_spanned::<T, A>(input)
        .map_err(|error| parse_failure_from_error(source, error))?;

    if let Some(record) = input.peek(0) {
        return Err(ParseFailure {
            source,
            diagnostics: vec![trailing_input_diagnostic(source, input.grammar(), record)]
                .into_boxed_slice(),
        });
    }

    Ok(ExplorerDocument::from_parsed(parsed))
}

/// Describes one significant token left after a complete strict root.
///
/// Explorer parsing and document framing share this conversion so a leftover
/// token reports the same classification, expectation, and message everywhere.
pub(crate) fn trailing_input_diagnostic<'input>(
    source: &'input str,
    grammar: &'static GrammarInfo,
    record: TokenRecord,
) -> ParseDiagnostic<'input> {
    let found = grammar.kind_name(record.kind);
    let message = found.map_or_else(
        || "unexpected trailing input".to_owned(),
        |name| format!("unexpected trailing {name}"),
    );
    ParseDiagnostic {
        kind: ParseDiagnosticKind::TrailingInput,
        span: record.span,
        text: source.get(record.span.range()).unwrap_or(""),
        found,
        expected: vec!["end of input"].into_boxed_slice(),
        message: message.into(),
    }
}

/// Constructs one generated grammar-erased root adapter.
///
/// # Safety
/// The tables, root schema, lexers, capability flags, parse, and sample function
/// must belong to the same Generation and materialized root application.
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub const unsafe fn construct_adapter(
    tables: &'static GrammarTablesData,
    root: &'static NodeSchemaData,
    pretty: bool,
    arbitrary: bool,
    lex: for<'input> fn(&'input str) -> LexResult<'input>,
    raw_lex: RawLexFn,
    parse: RootParseFn,
    sample: Option<SampleFn>,
    diagram_plan: Option<&'static str>,
) -> Adapter {
    Adapter {
        schema: GrammarSchemaData { tables, root },
        capabilities: Capabilities { pretty, arbitrary },
        lex,
        raw_lex,
        parse,
        sample,
        diagram_plan,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    struct CountingAllocator;

    std::thread_local! {
        static COUNTING: Cell<bool> = const { Cell::new(false) };
        static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    }

    unsafe impl GlobalAlloc for CountingAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            COUNTING.with(|counting| {
                if counting.get() {
                    ALLOCATIONS.with(|allocations| allocations.set(allocations.get() + 1));
                }
            });
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            unsafe { System.dealloc(pointer, layout) }
        }
    }

    #[global_allocator]
    static TEST_ALLOCATOR: CountingAllocator = CountingAllocator;

    fn count_allocations<T>(operation: impl FnOnce() -> T) -> (T, usize) {
        COUNTING.with(|counting| counting.set(false));
        ALLOCATIONS.with(|allocations| allocations.set(0));
        COUNTING.with(|counting| counting.set(true));
        let result = operation();
        COUNTING.with(|counting| counting.set(false));
        let allocations = ALLOCATIONS.with(Cell::get);
        (result, allocations)
    }

    static WORD: TokenSchemaData = token_schema(
        "Word",
        "grammar::Word",
        "WORD",
        None,
        HighlightClass::Identifier,
    );
    static CHILD_ELEMENTS: [ElementSchemaData; 0] = [];
    static CHILD: NodeSchemaData = node_schema("Child", "grammar::Child", &CHILD_ELEMENTS, &[]);
    static ROOT_METADATA: [ElementMetadata; 1] = [crate::__private::element_metadata(
        Some("child"),
        ElementRole::SemanticField,
    )];
    static ROOT_ELEMENTS: [ElementSchemaData; 1] = [element_schema(
        &ROOT_METADATA[0],
        Cardinality::One,
        Some(node_target(&CHILD)),
        None,
        None,
    )];
    static ROOT: NodeSchemaData = node_schema("Root", "grammar::Root", &ROOT_ELEMENTS, &[]);
    static NODES: [&NodeSchemaData; 2] = [&ROOT, &CHILD];
    static TOKENS: [&TokenSchemaData; 1] = [&WORD];
    static TABLES: GrammarTablesData = grammar_tables("grammar", &NODES, &TOKENS);
    static GRAMMAR: GrammarSchemaData = GrammarSchemaData {
        tables: &TABLES,
        root: &ROOT,
    };

    struct Child;

    unsafe impl ExplorerNode for Child {
        fn __recursa_explorer_node<'document>(
            &'document self,
            cursor: ViewCursor<'document>,
        ) -> NodeData<'document> {
            node(self, &CHILD, None, cursor)
        }

        fn __recursa_explorer_field(&self, _: usize) -> ExplorerField<'_> {
            ExplorerField::None
        }
    }

    struct Root {
        child: Child,
    }

    unsafe impl ExplorerNode for Root {
        fn __recursa_explorer_node<'document>(
            &'document self,
            cursor: ViewCursor<'document>,
        ) -> NodeData<'document> {
            node(self, &ROOT, None, cursor)
        }

        fn __recursa_explorer_field(&self, element: usize) -> ExplorerField<'_> {
            match element {
                0 => field_one(&self.child),
                _ => ExplorerField::None,
            }
        }
    }

    unsafe impl ExplorerRoot for Root {}

    #[test]
    fn synthetic_documents_walk_lazily_through_copy_handles() {
        fn copy<T: Copy>(value: T) -> T {
            value
        }
        fn exact_fused<I: ExactSizeIterator + std::iter::FusedIterator>(_: &I) {}

        let document = ExplorerDocument::from_parsed(Parsed::synthetic(Root { child: Child }));
        assert_eq!(document.provenance(), Provenance::Synthetic);
        assert!(document.source().is_none());
        assert!(document.pretty(&PrettyConfig::default()).is_none());

        let root = copy(document.root());
        let OccurrenceSchema::Node(schema) = root.schema() else {
            panic!("root is a Node schema")
        };
        assert_eq!(schema.qualified_name(), "grammar::Root");
        let elements = root.elements();
        exact_fused(&elements);
        let element = copy(elements.into_iter().next().expect("root child element"));
        assert_eq!(element.schema().name(), "child");
        assert_eq!(element.text(), None);
        let children = element.children();
        exact_fused(&children);
        assert_eq!(children.len(), 1);
        let child = children.into_iter().next().expect("child Node");
        let OccurrenceSchema::Node(schema) = child.schema() else {
            panic!("child is a Node schema")
        };
        assert_eq!(schema.name(), "Child");
        assert_eq!(child.elements().len(), 0);
    }

    #[test]
    fn static_schema_iterators_are_exact_size_and_fused() {
        fn exact_fused<I: ExactSizeIterator + std::iter::FusedIterator>(_: &I) {}

        let grammar = GrammarSchema { data: GRAMMAR };
        let nodes = grammar.nodes();
        let tokens = grammar.tokens();
        exact_fused(&nodes);
        exact_fused(&tokens);
        assert_eq!(nodes.len(), 2);
        assert_eq!(tokens.len(), 1);
        assert_eq!(grammar.root().qualified_name(), "grammar::Root");
        assert_eq!(tokens.into_iter().next().unwrap().kind(), "WORD");
    }

    #[test]
    fn adapters_report_unsupported_sampling_as_none() {
        fn lex(source: &str) -> LexResult<'_> {
            lex_result(source, [], [])
        }
        fn raw_lex(source: &str) -> crate::input::LexResult<'_> {
            crate::input::LexResult::new(source, Vec::new(), None)
        }
        fn parse(_: RawLexFn, source: &str) -> Result<ExplorerDocument<'_>, ParseFailure<'_>> {
            Err(ParseFailure {
                source,
                diagnostics: vec![ParseDiagnostic {
                    kind: ParseDiagnosticKind::UnexpectedEof,
                    span: Span::new(0, 0).unwrap(),
                    text: "",
                    found: None,
                    expected: Box::new([]),
                    message: "unexpected end of input".into(),
                }]
                .into_boxed_slice(),
            })
        }

        let adapter = unsafe {
            construct_adapter(
                &TABLES, &ROOT, false, false, lex, raw_lex, parse, None, None,
            )
        };
        assert!(!adapter.capabilities().arbitrary());
        assert!(adapter.sample(&[]).is_none());
    }

    #[test]
    fn document_erasure_allocates_once_and_navigation_allocates_nothing() {
        // Warm the thread-local counters before measuring the erased Box.
        let _ = count_allocations(|| ());
        let (document, erasure_allocations) = count_allocations(|| {
            ExplorerDocument::from_parsed(Parsed::synthetic(Root { child: Child }))
        });
        assert_eq!(erasure_allocations, 1);

        let ((), navigation_allocations) = count_allocations(|| {
            for _ in 0..128 {
                let root = document.root();
                let mut elements = root.elements();
                let element = elements.next().expect("root element");
                assert!(elements.next().is_none());
                let mut children = element.children();
                let child = children.next().expect("child occurrence");
                assert_eq!(child.elements().len(), 0);
                assert!(children.next().is_none());
            }
        });
        assert_eq!(navigation_allocations, 0);
    }
}
