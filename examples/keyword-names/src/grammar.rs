#![allow(
    dead_code,
    clippy::blocks_in_conditions,
    clippy::collapsible_if,
    clippy::needless_borrow,
    clippy::needless_return,
    clippy::possible_missing_else,
    reason = "the generated grammar is checked before its compact token stream is formatted"
)]

recursa::grammar! {
    module = crate::grammar,
    diagrams,
    derives(Visit),
    keyword_matching = sensitive,
}

// ANCHOR: sets
recursa::tokens! {
    ignore = r"[ \t\r\n]+",
    categories { RESERVED, UNRESERVED }
    keywords {
        LIGHT => "light" in RESERVED,
        AT => "at" in RESERVED,
        TWICE => "twice" in UNRESERVED,
        PLEASE => "please" in UNRESERVED,
    }
    admissions {
        LightName = UNRESERVED,
    }
}
// ANCHOR_END: sets

// ANCHOR: name
recursa::ast_node! {
    pub struct Name {
        #[lex(pattern = r"[A-Za-z_][A-Za-z0-9_]*", admits(LightName))]
        pub text: NameText,
    }
}
// ANCHOR_END: name

recursa::ast_node! {
    #[prefix(LIGHT)]
    pub struct Light {
        pub name: Name,
        #[prefix(AT)]
        #[suffix(optional(PLEASE))]
        pub brightness: Number,
        #[presence(TWICE)]
        pub twice: bool,
    }
}

recursa::ast_node! {
    pub struct Number {
        #[lex(pattern = r"[0-9]+")]
        pub digits: Digits,
    }
}
