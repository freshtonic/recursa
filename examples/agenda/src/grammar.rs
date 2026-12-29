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
    keyword_matching = sensitive,
}
// ANCHOR_END: grammar

// ANCHOR: tokens
recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    keywords {
        MEETING => "meeting",
        WITH => "with",
        ABOUT => "about",
    }
    punctuation {
        COMMA => ",",
        SEMICOLON => ";",
    }
}
// ANCHOR_END: tokens

// ANCHOR: nodes
recursa::ast_node! {
    pub struct Agenda {
        pub meetings: one_or_many!(Meeting),
    }
}

recursa::ast_node! {
    #[prefix(MEETING)]
    #[suffix(SEMICOLON)]
    pub struct Meeting {
        #[lex(pattern = r"[0-2][0-9]:[0-5][0-9]")]
        pub starts: Time,
        #[prefix(WITH)]
        pub person: Word,
        pub topics: Option<Topics>,
    }
}

recursa::ast_node! {
    #[prefix(ABOUT)]
    pub struct Topics {
        #[sep(COMMA)]
        pub items: one_or_many!(Word),
    }
}

recursa::ast_node! {
    pub struct Word {
        #[lex(pattern = r"[A-Z][A-Za-z]*")]
        pub text: WordText,
    }
}
// ANCHOR_END: nodes
