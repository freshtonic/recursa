//! The AST is the grammar.
//!
//! Recursa is a parser generator for Rust. Describe the tree you wish somebody would hand you, and
//! note where the punctuation goes. Recursa builds the lexer, the parser and the railway.
//!
//! Here is a type, from the
//! [expressions example](https://github.com/freshtonic/recursa/tree/main/examples/expressions):
//!
//! ```rust,ignore
//! recursa::ast_node! {
//!     pub enum Expr {
//!         Integer(Integer),
//!         Name(Name),
//!         Parenthesized(#[tok(LPAREN, this, RPAREN)] boxed!(Self)),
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
//! And here is the diagram Recursa drew from it. Eight variants went in and eight tracks came out.
//!
#![doc = include_str!("../assets/railroad-expr.svg")]
//!
//! # What makes Recursa unique
//!
//! Most parser generators ask for a grammar, then make you build a tree out of whatever falls out of
//! it. Recursa starts at the other end: you declare the types you want to hold, and the syntax goes
//! around them.
//!
//! - **Commas do their job and leave.** Delimiters, separators and keywords are attributes around
//!   your data. They never turn into fields you have to ignore.
//! - **The types are honest.** `Option<one_or_many!(Value)>` says a list is empty or has at least one
//!   value, which [`Vec1`] then guarantees.
//! - **Your docs come with a map.** With the `diagrams` feature, `cargo doc` draws a railroad diagram
//!   for each node.
//! - **It argues at build time.** The parser is LALR(1), and a conflict in the grammar is a
//!   generation error.
//! - **One declaration, several free gifts.** The same types can grow a [`Visitor`], a [`Pretty`]
//!   printer that keeps comments, Serde support, random sample documents and a local Explorer.
//!
//! # Getting started
//!
//! Recursa has two halves. This crate runs in your program. `recursa-codegen` runs while it builds:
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
//! The [JSON example](https://github.com/freshtonic/recursa/tree/main/examples/json) is the whole
//! thing, with its errors handled.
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
//! - The [grammar guide](https://github.com/freshtonic/recursa/blob/main/recursa/README.md) covers
//!   each declaration form.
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
