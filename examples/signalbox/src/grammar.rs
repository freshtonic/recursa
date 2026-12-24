#![allow(
    dead_code,
    clippy::blocks_in_conditions,
    clippy::clone_on_copy,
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
    derives(Debug, Clone, Pretty, Visit, VisitMut, Arbitrary),
    pretty(max_width = 60, indent = 2, breaks = hinted),
    keyword_matching = ascii_insensitive,
}
// ANCHOR_END: grammar

recursa::tokens! {
    // ANCHOR: trivia
    trivia {
        Whitespace => r"[ \t\r\n]+",
        #[comment(line)]
        LineComment => r"--[^\n]*",
        #[comment(block)]
        BlockComment => nested(opener = "/*", closer = "*/"),
    }
    // ANCHOR_END: trivia
    keywords {
        LET => "let",
        SIGNAL => "signal",
        AT => "at",
        SHOW => "show",
        ANNOUNCE => "announce",
        PLEASE => "please",
        TWICE => "twice",
        STEADY => "steady",
        FLASHING => "flashing",
        BELL => "bell",
    }
    punctuation {
        EQUALS => "=", spacing = around,
        PLUS => "+",
        MINUS => "-",
        STAR => "*",
        LPAREN => "(",
        RPAREN => ")",
        COMMA => ",",
        SEMICOLON => ";",
    }
    // ANCHOR: precedence
    precedence {
        left(bp = 10) { PLUS, MINUS },
        left(bp = 20) { STAR },
        right(bp = 30) { NEGATIVE },
    }
    // ANCHOR_END: precedence
}

recursa::ast_node! {
    pub struct Script {
        pub statements: zero_or_many!(Statement),
    }
}

recursa::ast_node! {
    pub enum Statement {
        Let(Let),
        Signal(Signal),
        Announce(Announce),
    }
}

recursa::ast_node! {
    #[tok(LET, this, SEMICOLON)]
    pub struct Let {
        pub name: Name,
        #[tok(EQUALS, this)]
        pub value: Expr,
    }
}

// ANCHOR: signal
recursa::ast_node! {
    #[tok(SIGNAL, this, SEMICOLON)]
    pub struct Signal {
        pub name: Name,
        #[tok(AT, this)]
        pub speed: Expr,
        pub show: Option<Show>,
    }
}

recursa::ast_node! {
    #[tok(SHOW, this)]
    pub struct Show {
        #[sep(COMMA)]
        #[pretty(group = consistent, indent, break_before = soft)]
        pub lamps: one_or_many!(Lamp),
    }
}
// ANCHOR_END: signal

// ANCHOR: reject
recursa::ast_node! {
    #[reject(
        pair(Steady, Flashing),
        message = "a signal can't be steady and flashing at once",
        cite = "Signalling rule book, section 3",
    )]
    pub enum Lamp {
        #[tok(STEADY)]
        Steady,
        #[tok(FLASHING)]
        Flashing,
        #[tok(BELL)]
        Bell,
    }
}
// ANCHOR_END: reject

// ANCHOR: optional
recursa::ast_node! {
    #[tok(ANNOUNCE, this, SEMICOLON)]
    pub struct Announce {
        #[tok(this, optional(PLEASE))]
        pub message: Message,
        #[presence(TWICE)]
        pub twice: bool,
    }
}
// ANCHOR_END: optional

// ANCHOR: expr
recursa::ast_node! {
    pub enum Expr {
        Number(Number),
        Name(Name),
        Group(#[tok(LPAREN, this, RPAREN)] boxed!(Self)),
        #[parse(prec = NEGATIVE)]
        Negative(#[tok(MINUS, this)] boxed!(Self)),
        Multiply(boxed!(Self), #[tok(STAR, this)] boxed!(Self)),
        Add(boxed!(Self), #[tok(PLUS, this)] boxed!(Self)),
        Subtract(boxed!(Self), #[tok(MINUS, this)] boxed!(Self)),
    }
}
// ANCHOR_END: expr

recursa::ast_node! {
    pub struct Message {
        #[lex(pattern = r#""[^"\n]*""#)]
        pub text: MessageText,
    }
}

// ANCHOR: content
recursa::ast_node! {
    pub struct Number {
        #[lex(pattern = r"[0-9]+")]
        pub digits: Digits,
    }
}

recursa::ast_node! {
    pub struct Name {
        #[lex(pattern = r"[A-Za-z_][A-Za-z0-9_]*")]
        pub text: NameText,
    }
}
// ANCHOR_END: content
