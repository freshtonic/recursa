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
//!     #[group(prefix(LPAREN), suffix(RPAREN))]
//!     pub enum Expr {
//!         Integer(Integer),
//!         Name(Name),
//!
//!         #[parse(prec = UMINUS)]
//!         Negate(#[prefix(MINUS)] boxed!(Self)),
//!         Factorial(#[suffix(BANG)] boxed!(Self)),
//!
//!         Power(boxed!(Self), #[prefix(CARET)] boxed!(Self)),
//!         Multiply(boxed!(Self), #[prefix(STAR)] boxed!(Self)),
//!         Add(boxed!(Self), #[prefix(PLUS)] boxed!(Self)),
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
//! result into the tree you want. With Recursa you write the tree, so there is no separate grammar
//! file. The generator always gives you a lexer and a parser. The rest is optional:
//!
//! - Railroad diagrams of the syntax, on the Rustdoc page of every node
//! - A [`Visitor`] or [`VisitorMut`] that finds or changes every node of a type, at any depth
//! - Random trees for fuzz tests and property tests, through `Arbitrary` or `Plausible`
//! - Pretty-printing, for any tree or for existing source with its comments
//! - Arena allocation of the lists and boxes in a tree, from one setting
//! - Keyword classification, to choose which keywords can also be names in each part of the grammar
//!
//! # Getting started
//!
//! Your program uses this crate, and your build script uses `recursa-codegen`:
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
//! No feature is on by default. `spans`, `diagrams` and `explorer` also need the feature of the
//! same name on `recursa-codegen`. `arbitrary` and `plausible` are mutually exclusive: turning on
//! both is a compile error.
//!
//! | Feature | What it adds |
//! |---|---|
//! | `arbitrary` | Generated `Arbitrary` implementations, for sample documents |
//! | `diagrams` | Railroad diagrams, drawn only under `cargo doc` |
//! | `explorer` | The contracts behind the local Explorer, and document framing |
//! | `plausible` | Generated `Plausible` implementations, for samples that make sense in a context |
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
#[cfg(feature = "plausible")]
pub use recursa_core::__private::plausible::{self, Plausible};
#[cfg(feature = "plausible")]
pub use recursa_core::InArena;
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
            45,
        > = super::__private::FACADE_COMPATIBILITY;
    }
}

#[cfg(all(test, feature = "plausible"))]
mod plausible_tests {
    use crate::plausible::{Unstructured, UnstructuredExt};

    #[test]
    fn the_plausible_crate_is_reexported() {
        let value: Result<Vec<u8>, _> = Unstructured::new(&[1, 7]).arbitrary_in(&mut ());
        assert!(value.is_ok());
    }
}
