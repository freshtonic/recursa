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
        TRAIN => "train",
        TO => "to",
        VIA => "via",
    }
    punctuation {
        COMMA => ",",
        SEMICOLON => ";",
    }
}
// ANCHOR_END: tokens

// ANCHOR: nodes
recursa::ast_node! {
    pub struct Timetable {
        pub trains: one_or_many!(Train),
    }
}

recursa::ast_node! {
    #[tok(TRAIN, this, SEMICOLON)]
    pub struct Train {
        #[lex(pattern = r"[0-2][0-9]:[0-5][0-9]")]
        pub departs: Time,
        #[tok(TO, this)]
        pub destination: Station,
        pub via: Option<Via>,
    }
}

recursa::ast_node! {
    #[tok(VIA, this)]
    pub struct Via {
        #[sep(COMMA)]
        pub stops: one_or_many!(Station),
    }
}

recursa::ast_node! {
    pub struct Station {
        #[lex(pattern = r"[A-Z][A-Za-z]*")]
        pub name: StationName,
    }
}
// ANCHOR_END: nodes
