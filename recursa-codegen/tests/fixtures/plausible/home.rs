//! A grammar that samples in a context: the lights of one home.
//!
//! The test compiles this file twice, for the value form and for the arena form.

recursa::grammar! {
    module = crate::home,
    derives(Debug, PartialEq, Pretty, Plausible),
    plausible(context = Home<'_>),
    keyword_matching = sensitive,
}

recursa::tokens! {
    ignore = r"[ \t\r\n]+",
    keywords {
        LET => "let",
        LIGHT => "light",
        AT => "at",
        WITH => "with",
        ANNOUNCE => "announce",
        TWICE => "twice",
        QUIETLY => "quietly",
        STEADY => "steady",
        FLASHING => "flashing",
        DIMMED => "dimmed",
        BROKEN => "broken",
    }
    punctuation {
        EQUALS => "=",
        PLUS => "+",
        MINUS => "-",
        STAR => "*",
        LPAREN => "(",
        RPAREN => ")",
        COMMA => ",",
        SEMICOLON => ";",
    }
    precedence {
        left(bp = 10) { PLUS, MINUS },
        left(bp = 20) { STAR },
        right(bp = 30) { NEGATIVE },
    }
}

/// What exists in one run. The grammar names it without a path, so it resolves here.
pub struct Home<'home> {
    pub lights: &'home [&'home str],
    pub variables: Vec<String>,
}

recursa::ast_node! {
    pub struct Script {
        pub statements: zero_or_many!(Statement),
    }
}

recursa::ast_node! {
    pub enum Statement {
        Announce(Announce),
        Let(Let),
        #[plausible(when = |home| !home.lights.is_empty())]
        Light(Light),
        #[plausible(when = has_lights)]
        Quietly(#[prefix(QUIETLY)] Later<Light>),
    }
}

recursa::ast_node! {
    /// A generic Node: its sampler needs a bound on `T`.
    pub struct Later<T> {
        pub value: T,
    }
}

recursa::ast_node! {
    #[prefix(LET)]
    #[suffix(SEMICOLON)]
    pub struct Let {
        // The value comes first in the grammar, so it can't use the variable.
        pub value: Expr,
        #[prefix(EQUALS)]
        #[plausible(with = crate::declare)]
        pub name: Name,
    }
}

recursa::ast_node! {
    #[prefix(LIGHT)]
    #[suffix(SEMICOLON)]
    pub struct Light {
        #[plausible(with = crate::light)]
        pub name: Name,
        #[prefix(AT)]
        pub brightness: Option<boxed!(Expr)>,
        pub modes: Option<Modes>,
    }
}

recursa::ast_node! {
    #[prefix(WITH)]
    #[validate(crate::home::few_modes)]
    pub struct Modes {
        #[sep(COMMA)]
        pub modes: one_or_many!(Mode),
    }
}

recursa::ast_node! {
    #[reject(pair(Steady, Flashing), message = "a light can't be steady and flashing", cite = "manual")]
    pub enum Mode {
        #[token(STEADY)]
        Steady,
        #[token(FLASHING)]
        Flashing,
        #[token(DIMMED)]
        Dimmed,
        #[implausible]
        #[token(BROKEN)]
        Broken,
    }
}

recursa::ast_node! {
    #[prefix(ANNOUNCE)]
    #[suffix(SEMICOLON)]
    pub struct Announce {
        #[lex(pattern = r#""[^"\n]*""#)]
        #[node(omit(Plausible))]
        pub text: MessageText,
        #[presence(TWICE)]
        pub twice: bool,
        #[prefix(AT)]
        pub volume: Option<Volume>,
    }
}

recursa::ast_node! {
    #[group(prefix(LPAREN), suffix(RPAREN))]
    pub enum Expr {
        Number(Number),
        #[plausible(when = |home| !home.variables.is_empty())]
        Name(Name),
        #[parse(prec = NEGATIVE)]
        Negative(#[prefix(MINUS)] boxed!(Self)),
        Multiply(boxed!(Self), #[prefix(STAR)] boxed!(Self)),
        #[validate(crate::home::adds_no_negative)]
        Add(boxed!(Self), #[prefix(PLUS)] boxed!(Self)),
        #[omit(Plausible)]
        Subtract(boxed!(Self), #[prefix(MINUS)] boxed!(Self)),
    }
}

recursa::ast_node! {
    /// An expression with a sampler of its own, which runs the hook of `Expr::Add` too.
    #[restricts(Expr)]
    pub enum Volume {
        Number,
        Negative,
        Add,
    }
}

recursa::ast_node! {
    pub struct Number {
        #[lex(pattern = r"[0-9]+")]
        pub digits: Digits,
    }
}

recursa::ast_node! {
    #[omit(Plausible)]
    pub struct Name {
        #[lex(pattern = r"[a-z_][a-z0-9_]*")]
        pub text: NameText,
    }
}

fn has_lights(home: &crate::Context<'_, '_>) -> bool {
    !home.lights.is_empty()
}

static MANY_MODES: recursa::RejectionNote =
    recursa::RejectionNote::new("Modes", None, "a light has at most two modes", None, "manual");

/// A hook of a struct.
pub fn few_modes(modes: &Modes) -> Result<(), recursa::Refusal> {
    if modes.modes.len() > 2 {
        return Err(recursa::Refusal::new(&MANY_MODES));
    }
    Ok(())
}

static ADDS_NEGATIVE: recursa::RejectionNote =
    recursa::RejectionNote::new("Expr", None, "subtract the value instead", None, "manual");

/// A hook of one variant.
pub fn adds_no_negative(expr: &Expr<'_>) -> Result<(), recursa::Refusal> {
    match expr {
        Expr::Add(_, right) if matches!(**right, Expr::Negative(_)) => {
            Err(recursa::Refusal::new(&ADDS_NEGATIVE))
        }
        _ => Ok(()),
    }
}
