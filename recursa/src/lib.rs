//! The AST is the grammar.
//!
//! Recursa is a parser generator for Rust. You write the types of your syntax tree and annotate them
//! with the tokens around each value. Recursa generates the lexer and the parser.
//!
//! This type is the grammar of an arithmetic expression. It comes from the
//! [expressions example](https://github.com/freshtonic/recursa/tree/main/examples/expressions):
//!
//! ```rust,ignore
//! recursa::ast_node! {
//!     #[group(LPAREN, this, RPAREN)]
//!     pub enum Expr {
//!         Integer(Integer),
//!         Name(Name),
//!
//!         #[parse(prec = UMINUS)]
//!         Negate(#[tok(MINUS, this)] boxed!(Self)),
//!         Factorial(#[tok(this, BANG)] boxed!(Self)),
//!
//!         Power(boxed!(Self), #[tok(CARET, this)] boxed!(Self)),
//!         Multiply(boxed!(Self), #[tok(STAR, this)] boxed!(Self)),
//!         Add(boxed!(Self), #[tok(PLUS, this)] boxed!(Self)),
//!     }
//! }
//! ```
//!
//! Recursa generated this railroad diagram from it. There is one path for each variant, and
//! one for the parentheses.
//!
#![doc = include_str!("../assets/railroad-expr.svg")]
//!
//! # Key features
//!
//! With most parser generators, you write a grammar first and then write code that turns the parse
//! result into the tree you want. With Recursa, you write the tree first, and its types are the
//! grammar.
//!
//! - **AST-first.** You start with the syntax tree that you want, and its types are the grammar.
//! - **Optional railroad diagrams in Rustdoc.** With the `diagrams` feature, `cargo doc` adds a
//!   diagram of the syntax to the page of every node.
//! - **Optional [`Visitor`] and [`VisitorMut`].** Find or change every node of a type, at any
//!   depth, without writing the code that walks the tree.
//! - **Optional `Arbitrary`.** Generate random trees to use in fuzz tests and property tests.
//! - **Optional pretty-printing.** Print any tree as source text, or format existing source and
//!   keep its comments.
//! - **Opt-in arena allocation.** One grammar setting stores the lists and boxes of a tree together
//!   in an arena, and your declarations stay the same.
//! - **Sophisticated keyword classification.** Group keywords into categories and named sets, then
//!   choose which sets can also be used as names in each part of the grammar.
//!
//! # Getting started
//!
//! Recursa has two crates. Your program uses this one. Your build script uses `recursa-codegen`:
//!
//! ```console
//! cargo add recursa
//! cargo add --build recursa-codegen
//! ```
//!
//! Point `build.rs` at the module that holds your grammar:
//!
//! ```rust,ignore
//! fn main() -> Result<(), recursa_codegen::GenerateError> {
//!     recursa_codegen::generate("src/grammar.rs")?;
//!     Ok(())
//! }
//! ```
//!
//! In that module, write one [`grammar!`], one [`tokens!`] and as many [`ast_node!`] declarations as
//! you need. Generation adds the lexer and the parse methods beside your types:
//!
//! ```rust,ignore
//! let lexed = grammar::lex(source);
//! let mut input = lexed.input();
//! let parsed = grammar::Value::parse_spanned(&mut input)?;
//! let tree = parsed.into_ast();
//! ```
//!
//! The [JSON example](https://github.com/freshtonic/recursa/tree/main/examples/json) is a
//! complete program with error handling.
//!
//! # Features
//!
//! No feature is on by default. Each one except `serde` and `arbitrary` also needs the feature of
//! the same name on `recursa-codegen`.
//!
//! | Feature | What it adds |
//! |---|---|
//! | `arbitrary` | Generated `Arbitrary` implementations, for sample documents |
//! | `diagrams` | Railroad diagrams, drawn only under `cargo doc` |
//! | `explorer` | The contracts behind the local Explorer, and document framing |
//! | `serde` | Generated Serde implementations |
//! | `spans` | Source positions kept by ordinary parses |
//!
//! # Where to go next
//!
//! - The [website](https://freshtonic.github.io/recursa/) has a
//!   [step-by-step introduction](https://freshtonic.github.io/recursa/docs/getting-started.html), a guide
//!   and a [grammar reference](https://freshtonic.github.io/recursa/docs/reference/).
//! - [`Parse`], [`Parsed`] and [`ParseError`] are what a parse gives you.
//! - [`NodeView`] and [`Span`] tie each node back to its source text.
//!
//! This facade exports the common runtime contracts and authoring macros. Grammar-bound lexical and
//! input types are generated in each grammar module.
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/freshtonic/recursa/main/recursa/assets/logo.svg",
    html_favicon_url = "https://raw.githubusercontent.com/freshtonic/recursa/main/recursa/assets/logo.svg"
)]

#[cfg(feature = "arbitrary")]
pub use recursa_core::__private::arbitrary::Arbitrary;
#[cfg(feature = "arbitrary")]
pub use recursa_core::SampleMode;
#[cfg(feature = "explorer")]
pub use recursa_core::explorer;
#[cfg(all(feature = "explorer", feature = "spans"))]
pub use recursa_core::framing;
pub use recursa_core::{
    ArenaAstFamily, ArenaBox, ArenaParse, ArenaParsed, ArenaVec, ArenaVec1, AsNode, CommentStyle,
    Configuration, DebugProvenance, ElementMetadata, ElementRole, ElementView, Elements, HasSpan,
    Node, NodeId, NodeView, OffsetOverflow, Parse, ParseError, ParseErrorKind, Parsed, Pretty,
    PrettyConfig, PrettyConflict, PrettyConflictKind, PrettyContext, PrettySink, Refusal,
    Rejection, RejectionKey, RejectionNote, RejectionPair, RejectionRule, Repeated, RepeatedIter,
    Requirement, RequirementNote, RequirementScan, Requires, SourceMap, SourceMapEntry, Span,
    TokenText, TotalVisitor, TotalVisitorMut, Vec1, Visit, VisitBreak, VisitMut, Visitor,
    VisitorMut,
};
pub use recursa_macros::{Node, TotalVisitor, TotalVisitorMut, ast_node, grammar, tokens};

/// Doc-time railroad diagram attachment reserved for Recursa-generated code.
///
/// Generated items carry this attribute under `cfg(doc)`; it is a matching-version
/// ABI, not a public documentation API.
#[cfg(feature = "diagrams")]
#[doc(hidden)]
pub use recursa_macros::__recursa_diagram_doc;

/// Runtime operations reserved for Recursa-generated code.
///
/// This is a matching-version ABI and is not a general-purpose parsing API.
#[doc(hidden)]
pub mod __private {
    pub use recursa_core::__private::*;
}

#[cfg(test)]
mod compatibility_tests {
    #[test]
    fn facade_reexports_the_exact_release_and_private_protocol_capability() {
        let _: super::__private::FacadeCompatibility<
            { super::__private::release_stamp(env!("CARGO_PKG_VERSION")) },
            44,
        > = super::__private::FACADE_COMPATIBILITY;
    }
}
