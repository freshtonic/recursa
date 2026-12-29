recursa::grammar! {
    module = crate::grammar,
    diagrams,
    derives(Debug, Clone, PartialEq, Pretty, serde::Serialize, serde::Deserialize),
    spans = optional,
    keyword_matching = ascii_insensitive,
}

recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    keywords {
        IS => "is",
        NOT => "not",
        EXISTS => "exists",
        AND => "and",
    }
    punctuation {
        MINUS => "-",
        COMMA => ",",
        LPAREN => "(",
        RPAREN => ")",
        LBRACKET => "[",
        RBRACKET => "]",
        LBRACE => "{",
        RBRACE => "}",
    }
    precedence {
        left(bp = 10) { IS },
        left(bp = 20) { MINUS },
        right(bp = 30) { UMINUS },
        right(bp = 40) { NOTEXISTS },
    }
}

recursa::ast_node! {

    pub struct Integer {
        #[lex(pattern = r"[0-9]+")]
        pub value: IntegerText,
    }
}

recursa::ast_node! {

    pub struct Name {
        #[lex(pattern = r"[A-Za-z_][A-Za-z0-9_]*")]
        pub value: NameText,
    }
}

recursa::ast_node! {

    pub struct Atom<T> {
        pub value: T,
    }
}

recursa::ast_node! {

    pub struct Wrap<T> {
        pub value: T,
    }
}

recursa::ast_node! {

    #[prefix(IS)]
    pub struct KeywordName {
        pub value: Name,
    }
}

recursa::ast_node! {

    pub struct GenericKeywordRoot {
        pub value: Wrap<KeywordName>,
    }
}

recursa::ast_node! {

    pub struct AttachedWrap<T> {
        #[prefix(LBRACE)]
        #[suffix(RBRACE)]
        pub value: T,
    }
}

recursa::ast_node! {

    pub struct GenericAttachedRoot {
        pub value: AttachedWrap<KeywordName>,
    }
}

recursa::ast_node! {

    pub struct Separated<T> {
        #[prefix_each(LBRACKET)]
        #[suffix_each(RBRACKET)]
        #[sep(AND)]
        pub values: zero_or_many!(T),
    }
}

recursa::ast_node! {

    pub enum Mixed {
        Direct(#[prefix(LPAREN)] #[suffix(RPAREN)] Wrap<Name>),
        Repeated(#[prefix(LBRACKET)] #[suffix(RBRACKET)] Wrap<zero_or_many!(Name)>),
    }
}

pub type Maybe<T> = Option<T>;

recursa::ast_node! {

    pub struct OptionalOnly<T> {
        #[prefix(LPAREN)]
        #[suffix(RPAREN)]
        pub value: Option<boxed!(T)>,
    }
}

recursa::ast_node! {

    pub struct Aliased<T> {
        #[prefix(LBRACKET)]
        #[suffix(RBRACKET)]
        pub value: Maybe<boxed!(T)>,
    }
}

recursa::ast_node! {

    #[prefix(LBRACE)]
    #[suffix(RBRACE)]
    pub struct Chain<T> {
        pub value: T,
        pub tail: Option<boxed!(Self)>,
    }
}

recursa::ast_node! {

    #[prefix(LPAREN)]
    #[suffix(RPAREN)]
    pub struct Pair {
        pub left: Integer,
        #[prefix(COMMA)]
        pub right: Name,
    }
}

recursa::ast_node! {

    #[prefix(LBRACE)]
    #[suffix(RBRACE)]
    pub struct LifetimeNode<T> {
        pub value: T,
        #[prefix(COMMA)]
        pub marker: Name,
    }
}

mod aliases {
    use super::LifetimeNode as DefinitionLocalNode;

    pub type Marked<'alias, T> = DefinitionLocalNode<'alias, T>;
}

recursa::ast_node! {

    pub struct AliasLifetimeRoot<T> {
        #[prefix(LPAREN)]
        #[suffix(RPAREN)]
        pub value: Option<boxed!(aliases::Marked<T>)>,
    }
}

recursa::ast_node! {

    pub struct AliasLifetimeConcrete {
        pub value: AliasLifetimeRoot<Integer>,
    }
}

recursa::ast_node! {

    pub struct AuditRoot {
        pub optional: OptionalOnly<Name>,
        pub aliased: Aliased<Integer>,
        pub integer_chain: Chain<Integer>,
        pub name_chain: Chain<Name>,
        pub pair: Pair,
    }
}

recursa::ast_node! {

    pub struct SeparatorAudit {
        pub separated: Separated<Name>,
    }
}

recursa::ast_node! {

    pub enum Expr {
        Integer(Atom<Integer>),
        Name(Atom<Name>),
        Paren(#[prefix(LPAREN)] #[suffix(RPAREN)] boxed!(Self)),

        #[parse(prec = UMINUS)]
        Neg(#[prefix(MINUS)] boxed!(Self)),

        Sub(boxed!(Self), #[prefix(MINUS)] boxed!(Self)),

        #[parse(prec = NOTEXISTS)]
        NotExists(#[prefix(NOT EXISTS)] boxed!(Self)),

        #[parse(prec = IS)]
        IsNot(boxed!(Self), #[prefix(IS NOT)] boxed!(Self)),
    }
}
