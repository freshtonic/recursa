//! Pretty-golden fixture proving declared-precedence parenthesization for a plain
//! expression enum, per `docs/declared-precedence.md`'s "Consumers -> Pretty" paragraph.
//!
//! Every operator variant of `Expr` takes its level from the
//! `precedence { ... }` declaration below, either from its last declared terminal (`Add`,
//! `Subtract`, `Multiply`, `Power`, `Factorial`, `Equals`) or from a `#[parse(prec = UMINUS)]`
//! override (`Negate`). Pretty must derive parenthesization from each variant's level and
//! associativity, exactly as `lr::declared_precedence` derives LR rule precedence from the same
//! declaration.

recursa::grammar! {
    module = crate::declared_precedence,
    keyword_matching = sensitive,
}

recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    punctuation {
        PLUS => "+",
        MINUS => "-",
        STAR => "*",
        CARET => "^",
        BANG => "!",
        EQ => "==",
        LPAREN => "(",
        RPAREN => ")",
    }
    precedence {
        nonassoc(bp = 5) { EQ },
        left(bp = 10) { PLUS, MINUS },
        left(bp = 20) { STAR },
        right(bp = 30) { CARET },
        right(bp = 35) { UMINUS },
        left(bp = 40) { BANG },
    }
}

recursa::ast_node! {

    pub struct Integer {
        #[lex(pattern = r"[0-9]+")]
        pub text: IntegerText,
    }
}

recursa::ast_node! {

    pub struct Name {
        #[lex(pattern = r"[A-Za-z_][A-Za-z0-9_]*")]
        pub text: NameText,
    }
}

recursa::ast_node! {

    /// An ordinary enum. Every
    /// operator token attaches to the operand field it precedes or follows, per the "Attachment
    /// units inline" authoring surface.
    pub enum Expr {
        Integer(Integer),
        Name(Name),
        Parenthesized(#[prefix(LPAREN)] #[suffix(RPAREN)] boxed!(Self)),

        #[parse(prec = UMINUS)]
        Negate(#[prefix(MINUS)] boxed!(Self)),

        Factorial(#[suffix(BANG)] boxed!(Self)),

        Power(boxed!(Self), #[prefix(CARET)] boxed!(Self)),

        Multiply(boxed!(Self), #[prefix(STAR)] boxed!(Self)),

        Add(boxed!(Self), #[prefix(PLUS)] boxed!(Self)),

        Subtract(boxed!(Self), #[prefix(MINUS)] boxed!(Self)),

        Equals(boxed!(Self), #[prefix(EQ)] boxed!(Self)),
    }
}
