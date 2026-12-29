//! The container grammar of the table-driven parser (#114): every container shape the grammar
//! model accepts, each in the form that lowers to inlined alternatives and in the form that
//! lowers to a shared helper nonterminal, plus admission sets and fixed-token attachments.
//!
//! The keywords `AS`, `ONLY` and `TEMP` are admitted as names and `IN` and `OUT` as callees. An
//! optional whose first token can be one of them (`Option<Alias>`, `Option<Mode>`, lists of
//! `Value`) is inlined into its parent's alternatives; an optional that starts elsewhere
//! (`Option<Guard>`, `Vec<Bang>`) lowers to a nullable helper. `Modifiers`, `Erased`, `Options` and `Trail` carry
//! more optional choices than the inlining budget admits, so their rightmost choices fall back
//! to helpers: two presences, one erased group, one valued optional and one trailing separator.

recursa::grammar! {
    module = crate::grammar,
    keyword_matching = sensitive,
    derives(Pretty),
}

recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    keywords {
        LET => "let",
        PRINT => "print",
        FN => "fn",
        WITH => "with",
        RECURSIVE => "recursive",
        IF => "if",
        NOT => "not",
        EXISTS => "exists",
        RETURNS => "returns",
        AS => "as",
        IN => "in",
        OUT => "out",
        ONLY => "only",
        TEMP => "temp",
        ONE => "one",
        TWO => "two",
        THREE => "three",
        FOUR => "four",
        FIVE => "five",
        SIX => "six",
        MODS => "mods",
        ERASED => "erased",
        OPTIONS => "options",
        TRAIL => "trail",
        BOXES => "boxes",
        MARKS => "marks",
        FILTER => "filter",
        VTAIL => "vtail",
        VARIADIC => "variadic",
    }
    punctuation {
        EQ => "=",
        SEMI => ";",
        COMMA => ",",
        LPAREN => "(",
        RPAREN => ")",
        LBRACKET => "[",
        RBRACKET => "]",
        LBRACE => "{",
        RBRACE => "}",
        BANG => "!",
        COLON => ":",
        PIPE => "|",
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    pub enum Statement {
        Let(Let),
        Print(Print),
        Call(Call),
        Define(Define),
        With(With),
        Block(Block),
        Modifiers(Modifiers),
        Erased(Erased),
        Options(Options),
        Trail(Trail),
        Boxes(Boxes),
        Marks(Marks),
        Filter(Filter),
        FunctionTail(FunctionTail),
    }
}

recursa::ast_node! {
    /// An erased optional group, a presence with an envelope, `Box<T>` and an inlined
    /// `Option<Box<T>>`.
    #[derive(Debug, Clone)]
    #[prefix(LET optional(ONE))]
    #[suffix(SEMI)]
    pub struct Let {
        #[prefix(IF)]
        #[suffix(EXISTS)]
        #[presence(NOT)]
        pub unless: bool,
        pub name: Name,
        #[prefix(always(EQ))]
        pub value: boxed!(Value),
        pub alias: Option<boxed!(Alias)>,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[prefix(AS)]
    pub struct Alias {
        pub name: Name,
    }
}

recursa::ast_node! {
    /// A bare presence and an `Option<T>` that lowers to a helper.
    #[derive(Debug, Clone)]
    #[prefix(PRINT)]
    #[suffix(SEMI)]
    pub struct Print {
        #[presence(NOT)]
        pub negated: bool,
        pub value: Value,
        pub guard: Option<Guard>,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[prefix(IF)]
    pub struct Guard {
        pub condition: Value,
    }
}

recursa::ast_node! {
    /// An admitted keyword as content and an inlined `Vec<T>` with a trailing separator.
    #[derive(Debug, Clone)]
    #[suffix(SEMI)]
    pub struct Call {
        pub callee: Callee,
        pub args: Args,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[prefix(LPAREN)]
    #[suffix(RPAREN)]
    pub struct Args {
        #[sep(COMMA, trailing)]
        pub values: zero_or_many!(Value),
    }
}

recursa::ast_node! {
    /// A list whose following optional tail owns the same comma. `VARIADIC` cannot begin `Value`,
    /// so the LR parser can leave that comma for the tail without backtracking.
    #[derive(Debug, Clone)]
    #[prefix(VTAIL)]
    #[suffix(SEMI)]
    pub struct FunctionTail {
        #[sep(COMMA)]
        pub values: one_or_many!(Value),
        pub trailing_variadic: Option<TrailingVariadic>,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[prefix(COMMA VARIADIC)]
    pub struct TrailingVariadic {
        pub value: Value,
    }
}

recursa::ast_node! {
    /// A `Vec1<T>` with a separator, the gram.y `arg_class` shape and an `Option<Box<T>>` behind
    /// an attachment that lowers to a helper.
    #[derive(Debug, Clone)]
    #[prefix(FN)]
    #[suffix(SEMI)]
    pub struct Define {
        pub name: Name,
        pub params: Params,
        #[prefix(RETURNS)]
        pub returns: Option<boxed!(Value)>,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[prefix(LPAREN)]
    #[suffix(RPAREN)]
    pub struct Params {
        #[sep(COMMA)]
        pub params: one_or_many!(Param),
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    pub struct Param {
        pub mode: Option<Mode>,
        pub name: Name,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    pub enum Mode {
        #[token(IN)]
        In,
        #[token(OUT)]
        Out,
    }
}

recursa::ast_node! {
    /// An inlined presence and an inlined `Vec1<T>` with a trailing separator.
    #[derive(Debug, Clone)]
    #[prefix(WITH)]
    #[suffix(SEMI)]
    pub struct With {
        #[presence(RECURSIVE)]
        pub recursive: bool,
        #[sep(PIPE, trailing)]
        pub names: one_or_many!(Name),
    }
}

recursa::ast_node! {
    /// An inlined `Vec<T>` without a separator, recursive through `Statement`.
    #[derive(Debug, Clone)]
    #[prefix(LBRACE)]
    #[suffix(RBRACE)]
    pub struct Block {
        pub statements: zero_or_many!(Statement),
    }
}

recursa::ast_node! {
    /// Six fixed-only choices: the two rightmost presences fall back to helpers.
    #[derive(Debug, Clone)]
    #[prefix(MODS optional(ONE) optional(TWO) optional(THREE))]
    #[suffix(SEMI)]
    pub struct Modifiers {
        #[presence(FOUR)]
        pub four: bool,
        #[presence(FIVE)]
        pub five: bool,
        #[presence(SIX)]
        pub six: bool,
        pub name: Name,
    }
}

recursa::ast_node! {
    /// Five erased groups: the rightmost falls back to a helper.
    #[derive(Debug, Clone)]
    #[prefix(ERASED optional(ONE) optional(TWO) optional(THREE) optional(FOUR) optional(FIVE))]
    #[suffix(SEMI)]
    pub struct Erased {
        pub name: Name,
    }
}

recursa::ast_node! {
    /// Five valued optionals of unit fixed-token nodes: the rightmost falls back to a helper.
    #[derive(Debug, Clone)]
    #[prefix(OPTIONS)]
    #[suffix(SEMI)]
    pub struct Options {
        pub a: Option<KwAs>,
        pub b: Option<KwIn>,
        pub c: Option<KwOut>,
        pub d: Option<KwOnly>,
        pub e: Option<KwTemp>,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[token(AS)]
    pub struct KwAs;
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[token(IN)]
    pub struct KwIn;
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[token(OUT)]
    pub struct KwOut;
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[token(ONLY)]
    pub struct KwOnly;
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[token(TEMP)]
    pub struct KwTemp;
}

recursa::ast_node! {
    /// Four erased groups and a trailing separator: the trailing choice falls back to a helper.
    #[derive(Debug, Clone)]
    #[prefix(TRAIL optional(ONE) optional(TWO) optional(THREE) optional(FOUR))]
    #[suffix(SEMI)]
    pub struct Trail {
        #[sep(COMMA, trailing)]
        pub names: one_or_many!(Name),
    }
}

recursa::ast_node! {
    /// An inlined `Vec<Box<T>>` with a separator.
    #[derive(Debug, Clone)]
    #[prefix(BOXES)]
    #[suffix(SEMI)]
    pub struct Boxes {
        #[sep(COMMA)]
        pub values: zero_or_many!(boxed!(Value)),
    }
}

recursa::ast_node! {
    /// A `Vec<T>` and an `Option<Vec1<T>>` of unit fixed-token nodes, both helpers.
    #[derive(Debug, Clone)]
    #[prefix(MARKS)]
    #[suffix(SEMI)]
    pub struct Marks {
        pub marks: zero_or_many!(Bang),
        #[prefix(always(COLON))]
        pub tail: Option<one_or_many!(Bang)>,
    }
}

recursa::ast_node! {
    /// A `Vec1<T>` without a separator and a repeated attachment with an erased group inside.
    #[derive(Debug, Clone)]
    #[prefix(FILTER)]
    #[suffix(SEMI)]
    pub struct Filter {
        pub bangs: one_or_many!(Bang),
        #[prefix_each(COLON optional(NOT))]
        pub filters: zero_or_many!(Value),
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    pub enum Value {
        Name { name: Name },
        Number(Number),
        Negated { mark: Bang, inner: boxed!(Value) },
        List(List),
        Tuple(Tuple),
    }
}

recursa::ast_node! {
    /// An inlined `Option<Vec1<T>>` with a separator.
    #[derive(Debug, Clone)]
    #[prefix(LBRACKET)]
    #[suffix(RBRACKET)]
    pub struct List {
        #[sep(COMMA)]
        pub items: Option<one_or_many!(Value)>,
    }
}

recursa::ast_node! {
    /// A repeated attachment around every element of a `Vec1<T>`.
    #[derive(Debug, Clone)]
    pub struct Tuple {
        #[prefix_each(LPAREN)]
        #[suffix_each(RPAREN)]
        #[sep(PIPE)]
        pub cells: one_or_many!(Value),
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    #[token(BANG)]
    pub struct Bang;
}

recursa::ast_node! {
    /// A content token whose admission set reclaims three keywords as names.
    #[derive(Debug, Clone)]
    pub struct Name {
        #[lex(pattern = r"[A-Za-z_][A-Za-z0-9_]*", admits(AS, ONLY, TEMP))]
        pub text: NameText,
    }
}

recursa::ast_node! {
    /// A content token whose admission set reclaims the two parameter modes as callees.
    #[derive(Debug, Clone)]
    pub struct Callee {
        #[lex(pattern = r"[A-Za-z_][A-Za-z0-9_]*", admits(IN, OUT))]
        pub text: CalleeText,
    }
}

recursa::ast_node! {
    #[derive(Debug, Clone)]
    pub struct Number {
        #[lex(pattern = r"[0-9]+")]
        pub text: NumberText,
    }
}
