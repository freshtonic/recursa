#![allow(
    dead_code,
    clippy::blocks_in_conditions,
    clippy::collapsible_if,
    clippy::needless_borrow,
    clippy::needless_return,
    clippy::possible_missing_else,
    reason = "the generated grammar is checked before its compact token stream is formatted"
)]

// ANCHOR: grammar
recursa::grammar! {
    module = crate::grammar,
    diagrams,
    derives(Visit),
    arena_ast,
}
// ANCHOR_END: grammar

recursa::tokens! {
    ignore = r"[ \t\r\n]+",
    punctuation {
        COMMA => ",",
    }
}

// ANCHOR: node
recursa::ast_node! {
    pub struct Levels {
        #[sep(COMMA)]
        pub items: one_or_many!(Level),
    }
}
// ANCHOR_END: node

recursa::ast_node! {
    pub struct Level {
        #[lex(pattern = r"[0-9]+")]
        pub digits: Digits,
    }
}
