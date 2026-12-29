use recursa_ast_node_converter::convert_affixes;

#[test]
fn rewrites_tok_by_what_it_is_written_on() {
    let source = r#"recursa::ast_node! {
    #[tok(LET, this, SEMICOLON)]
    pub struct Let {
        // A comment, then another attribute.
        #[tok(COLON)]
        #[pretty(break_before = space)]
        pub ty: Option<Type>,
        #[tok(EQUALS, this, optional(PLEASE, NOW))]
        pub value: Value,
        #[tok(WITH)]
        pub modes: one_or_many!(Mode),
        #[tok("[", this_each, "]")]
        pub marks: Option<one_or_many!(Mark)>,
    }
    #[tok(ORDER, BY)]
    pub(crate) struct OrderBy;
    #[tok(SELECT)]
    struct Select { item: Item }
    enum Expr {
        #[tok(NULL)]
        Null,
        #[tok(ROW, this)]
        Row(Items),
        Neg(#[tok(MINUS, this)] boxed!(Self)),
        Index(boxed!(Self), #[tok(LBRACKET, this, RBRACKET)] boxed!(Self)),
    }
}
"#;
    let expected = r#"recursa::ast_node! {
    #[prefix(LET)]
    #[suffix(SEMICOLON)]
    pub struct Let {
        // A comment, then another attribute.
        #[prefix(always(COLON))]
        #[pretty(break_before = space)]
        pub ty: Option<Type>,
        #[prefix(EQUALS)]
        #[suffix(optional(PLEASE NOW))]
        pub value: Value,
        #[prefix(WITH)]
        pub modes: one_or_many!(Mode),
        #[prefix_each("[")]
        #[suffix_each("]")]
        pub marks: Option<one_or_many!(Mark)>,
    }
    #[token(ORDER BY)]
    pub(crate) struct OrderBy;
    #[prefix(SELECT)]
    struct Select { item: Item }
    enum Expr {
        #[token(NULL)]
        Null,
        #[prefix(ROW)]
        Row(Items),
        Neg(#[prefix(MINUS)] boxed!(Self)),
        Index(boxed!(Self), #[prefix(LBRACKET)] #[suffix(RBRACKET)] boxed!(Self)),
    }
}
"#;
    let (actual, report) = convert_affixes(source);
    assert_eq!(actual, expected);
    assert_eq!(report.converted, 11);
    assert!(report.unsupported.is_empty(), "{:?}", report.unsupported);
    assert_eq!(convert_affixes(&actual).0, actual);
}

#[test]
fn rewrites_tok_inside_conditional_attributes() {
    let source = "#[config_attr(since = v2, tok(OPEN, this, CLOSE))]\nstruct Root { value: Leaf }";
    assert_eq!(
        convert_affixes(source).0,
        "#[config_attr(since = v2, prefix(OPEN), suffix(CLOSE))]\nstruct Root { value: Leaf }",
    );
}

#[test]
fn reports_a_tok_that_never_had_a_meaning() {
    let source = "#[tok(OPEN, this, this)]\nstruct Root { value: Leaf }";
    let (actual, report) = convert_affixes(source);
    assert_eq!(actual, source);
    assert_eq!(report.unsupported, ["line 1: it has more than one `this`"]);
}

#[test]
fn rewrites_tok_inside_an_escaped_rust_string() {
    let source =
        r#"["\n    #[tok(\"a\", this, \",\")]\n    pub struct Root { value: Leaf }", "[[("]"#;
    assert_eq!(
        convert_affixes(source).0,
        r#"["\n    #[prefix(\"a\")] #[suffix(\",\")]\n    pub struct Root { value: Leaf }", "[[("]"#,
    );
}

#[test]
fn rewrites_the_two_sides_of_a_group() {
    let source = "#[group(LPAREN, this, RPAREN)] enum A {} #[pretty(group = none)] \
                  #[config_attr(since = v2, group(LPAREN, this, RPAREN, redundant = keep))] enum B {}";
    let expected = "#[group(prefix(LPAREN), suffix(RPAREN))] enum A {} #[pretty(group = none)] \
                    #[config_attr(since = v2, group(prefix(LPAREN), suffix(RPAREN), \
                    redundant = keep))] enum B {}";
    let (actual, report) = convert_affixes(source);
    assert_eq!(actual, expected);
    assert_eq!(report.converted, 2);
    assert_eq!(convert_affixes(&actual).0, expected);
}

#[test]
fn separates_the_tokens_of_a_presence_with_spaces() {
    let source = "#[presence(OR, REPLACE)] a: bool, #[presence(ALL)] b: bool, \
                  #[config_attr(since = v2, presence(\"or\", \"else\"))] c: bool,";
    let expected = "#[presence(OR REPLACE)] a: bool, #[presence(ALL)] b: bool, \
                    #[config_attr(since = v2, presence(\"or\" \"else\"))] c: bool,";
    let (actual, report) = convert_affixes(source);
    assert_eq!(actual, expected);
    assert_eq!(report.converted, 2);
    assert_eq!(convert_affixes(&actual).0, expected);
}
