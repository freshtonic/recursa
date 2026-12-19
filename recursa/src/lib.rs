//! Recursa — an AST-first parser generator. The AST is the grammar.
//!
//! This facade exports the common runtime contracts and authoring macros.
//! Grammar-bound lexical and input types are generated in each grammar module.
//!
//! The `flat` grammar flag and the Flat AST (`FlatAst`, `FlatPool`, `FlatStorage`, `FlatPretty`
//! and the `Flat*` traversal types) are experimental and unstable. The Flat AST is not currently
//! faster than the arena AST, its API may change, and it may be removed.

#[cfg(feature = "arbitrary")]
pub use recursa_core::__private::arbitrary::Arbitrary;
#[cfg(feature = "arbitrary")]
pub use recursa_core::SampleMode;
#[cfg(feature = "explorer")]
pub use recursa_core::explorer;
pub use recursa_core::flat_owner::{FlatPool, FlatStorage};
pub use recursa_core::flat_pretty::FlatPretty;
pub use recursa_core::flat_visit::{
    FlatChildren, FlatVisitor, OpaqueRef, OpaqueTable, PostOrderViolation, check_post_order_pair,
    walk,
};
#[cfg(all(feature = "explorer", feature = "spans"))]
pub use recursa_core::framing;
pub use recursa_core::{
    ArenaAstFamily, ArenaBox, ArenaParse, ArenaParsed, ArenaVec, ArenaVec1, AsNode, CommentStyle,
    Configuration, DebugProvenance, ElementMetadata, ElementRole, ElementView, Elements, FlatNode,
    Handle, HasSpan, List, List1, ListItem, Node, NodeId, NodeView, OffsetOverflow, Parse,
    ParseError, ParseErrorKind, Parsed, Pretty, PrettyConfig, PrettyConflict, PrettyConflictKind,
    PrettyContext, PrettySink, Refusal, Rejection, RejectionKey, RejectionNote, RejectionPair,
    RejectionRule, Repeated, RepeatedIter, Requirement, RequirementNote, RequirementScan, Requires,
    SideTable, SourceMap, SourceMapEntry, Span, Text, TokenText, TotalVisitor, TotalVisitorMut,
    Vec1, Visit, VisitBreak, VisitMut, Visitor, VisitorMut,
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
