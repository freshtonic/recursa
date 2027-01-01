//! The `expressions` grammar: the whole authoring surface of
//! `docs/declared-precedence.md` in one small language, proved through the generated parser.
//!
//! - A prefix override through a precedence-only name: `Negate` is `MINUS Expr`, whose only
//!   terminal is the binary `MINUS`, so `#[parse(prec = UMINUS)]` is what lifts it above the
//!   multiplicative operators, exactly as `a_expr: '-' a_expr %prec UMINUS` does.
//! - Left (`PLUS`, `STAR`), right (`CARET`) and nonassociative (`EQ`) infix levels.
//! - A postfix operator (`BANG`) at the tightest level.
//! - An interior operand through a restricted expression: `BExpr` is `gram.y`'s `b_expr`, so
//!   the `AND` of `a between b and c` closes the clause instead of opening a boolean operand,
//!   while the parenthesized atom keeps the full language.
//! - An `ESCAPE`-style keyword one level above its operator: `ESCAPE` above `LIKE` shifts the
//!   optional clause, while any token below `LIKE` reduces the comparison first.
//! - A rule whose level is not the level of the token after its first operand: `Quant` takes
//!   `PLUS` through `#[parse(prec = PLUS)]`, as `gram.y`'s `a_expr subquery_Op sub_type
//!   select_with_parens %prec Op` does, but the parser compares the level of its operator token,
//!   `*` or `=`, when it decides to reduce the operand before it.
//! - A field of a Node with no level that holds an `Expr` before a token with a level: `Search`
//!   and `Find`. `ESCAPE` can continue an `Expr` (`LikeEscape`), so the parser shifts it into a
//!   source below its level, as `gram.y` shifts `SIMILAR` into the source of `SUBSTRING(a ILIKE b
//!   SIMILAR c ESCAPE d)`. `USING` cannot continue an `Expr`.
//! - A restricted expression with a token of its own, in an optional and in a repeated field:
//!   `Compare` and `CompareAll`. The token belongs to the field, not to the expression.
//! - Prefix operators whose spellings the lexer joins: `@` beside `@` is `@@`, and `-` beside
//!   `-` opens a comment, so `Pretty` writes a space between two of them.

recursa::grammar! {
    module = crate::grammar,
    keyword_matching = sensitive,
    derives(Pretty, Visit, Arbitrary),
}

recursa::tokens! {
    ignore = r"[ \t\n\r]+|--[^\n]*",
    keywords {
        AND => "and",
        BETWEEN => "between",
        LIKE => "like",
        ESCAPE => "escape",
        NULL => "null",
        ANY => "any",
        SEARCH => "search",
        FIND => "find",
        USING => "using",
        COMPARE => "compare",
        TO => "to",
    }
    punctuation {
        EQ => "=",
        PLUS => "+",
        MINUS => "-",
        STAR => "*",
        CARET => "^",
        BANG => "!",
        AT => "@",
        ATAT => "@@",
        LPAREN => "(",
        RPAREN => ")",
    }
    precedence {
        nonassoc(bp = 5) { EQ },
        left(bp = 10) { AND },
        nonassoc(bp = 15) { BETWEEN, LIKE },
        nonassoc(bp = 18) { ESCAPE },
        left(bp = 20) { PLUS, MINUS },
        left(bp = 30) { STAR },
        right(bp = 40) { CARET },
        right(bp = 45) { UMINUS, AT, ATAT },
        left(bp = 50) { BANG },
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    pub struct Integer {
        #[lex(pattern = r"[0-9]+")]
        pub text: IntegerText,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    pub struct Name {
        #[lex(pattern = r"[a-z_][a-z0-9_]*")]
        pub text: NameText,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    pub enum Expr {
        Integer(Integer),
        Name(Name),
        /// `a_expr: NULL_P`: a keyword atom, whose token is an element of the rule rather than
        /// syntax attached to an operand.
        #[token(NULL)]
        Null,
        Parenthesized(#[prefix(LPAREN)] #[suffix(RPAREN)] boxed!(Self)),
        /// `a_expr: '-' a_expr %prec UMINUS`.
        #[parse(prec = UMINUS)]
        Negate(#[prefix(MINUS)] boxed!(Self)),
        Factorial(#[suffix(BANG)] boxed!(Self)),
        /// A prefix `@`, whose spelling joins a second one into `@@`.
        Abs(#[prefix(AT)] boxed!(Self)),
        /// A prefix `@@`.
        Center(#[prefix(ATAT)] boxed!(Self)),
        Power(boxed!(Self), #[prefix(CARET)] boxed!(Self)),
        Multiply(boxed!(Self), #[prefix(STAR)] boxed!(Self)),
        Add(boxed!(Self), #[prefix(PLUS)] boxed!(Self)),
        Subtract(boxed!(Self), #[prefix(MINUS)] boxed!(Self)),
        And(boxed!(Self), #[prefix(AND)] boxed!(Self)),
        Equals(boxed!(Self), #[prefix(EQ)] boxed!(Self)),
        /// `a_expr: a_expr LIKE a_expr`.
        Like(boxed!(Self), #[prefix(LIKE)] boxed!(Self)),
        /// `a_expr: a_expr LIKE a_expr ESCAPE a_expr %prec LIKE`: the escape keyword is one
        /// level above `LIKE`, so it is shifted out of the completed comparison.
        #[parse(prec = LIKE)]
        LikeEscape(
            boxed!(Self),
            #[prefix(LIKE)] boxed!(Self),
            #[prefix(ESCAPE)] Name,
        ),
        /// `a_expr: a_expr BETWEEN b_expr AND a_expr %prec BETWEEN`: the override is what keeps
        /// the rule at `BETWEEN`'s level instead of taking `AND`'s, its last declared terminal.
        #[parse(prec = BETWEEN)]
        Between(
            boxed!(Self),
            #[prefix(BETWEEN)] boxed!(BExpr),
            #[prefix(AND)] boxed!(Self),
        ),
        /// `a_expr: a_expr subquery_Op sub_type select_with_parens %prec Op`: the rule takes
        /// `PLUS`'s level, while the token after its operand is `*` or `=`.
        #[parse(prec = PLUS)]
        Quant(boxed!(Self), QuantSuffix),
    }
}

recursa::ast_node! {
    /// The operator and the operand of a quantified comparison: `* any(name)`.
    #[derive(Debug, Clone)]
    pub struct QuantSuffix {
        pub op: QuantOp,
        #[prefix(ANY LPAREN)]
        #[suffix(RPAREN)]
        pub name: Name,
    }
}

recursa::ast_node! {
    /// The operator of a quantified comparison: a token whose level differs from the rule's.
    #[derive(Debug, Clone)]
    pub enum QuantOp {
        #[token(STAR)]
        Star,
        #[token(EQ)]
        Eq,
    }
}

recursa::ast_node! {
    /// `gram.y` `b_expr`: `a_expr` without the boolean-keyword productions, so that the `AND`
    /// of a `BETWEEN` clause is never the start of a boolean operand.
    #[restricts(Expr)]
    pub enum BExpr {
        Integer,
        Name,
        Null,
        Parenthesized,
        Negate,
        Factorial,
        Power,
        Multiply,
        Add,
        Subtract,
    }
}

recursa::ast_node! {
    /// `search(source escape name)` and `search(source using name)`: the token after the source
    /// is the first token of a child Node.
    #[derive(Debug, Clone)]
    pub struct Search {
        #[prefix(SEARCH LPAREN)]
        pub source: boxed!(Expr),
        #[suffix(RPAREN)]
        pub tail: SearchTail,
    }
}

recursa::ast_node! {
    /// The clause after the source of a `Search`.
    #[derive(Debug, Clone)]
    pub enum SearchTail {
        Escape(#[prefix(ESCAPE)] Name),
        Using(#[prefix(USING)] Name),
    }
}

recursa::ast_node! {
    /// `find(source escape name)`: the token after the source is a fixed token.
    #[derive(Debug, Clone)]
    pub struct Find {
        #[prefix(FIND LPAREN)]
        pub source: boxed!(Expr),
        #[prefix(ESCAPE)]
        #[suffix(RPAREN)]
        pub name: Name,
    }
}

recursa::ast_node! {
    /// `compare a` and `compare a to b`: an optional restricted operand with its own token.
    #[derive(Debug, Clone)]
    pub struct Compare {
        #[prefix(COMPARE)]
        pub value: boxed!(Expr),
        #[prefix(TO)]
        pub to: Option<boxed!(BExpr)>,
    }
}

recursa::ast_node! {
    /// `compare a to b to c`: repeated restricted operands, each with its own token.
    #[derive(Debug, Clone)]
    pub struct CompareAll {
        #[prefix(COMPARE)]
        pub value: boxed!(Expr),
        #[prefix_each(TO)]
        pub to: zero_or_many!(BExpr),
    }
}
