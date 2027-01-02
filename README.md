<p align="center">
  <img src="recursa/assets/logo.svg" width="112" height="112" alt="Recursa logo: a circle under a straight line, with a red square where they meet">
</p>

# Recursa

**The AST is the grammar.** Recursa is a parser generator for Rust. You write the
types of your syntax tree and annotate them with the tokens around each value.
Recursa generates the lexer and the parser.

Read the [documentation](https://recursa-rs.dev/docs/), or go straight to
[Getting started](https://recursa-rs.dev/docs/getting-started.html).

This type is the grammar of an arithmetic expression:

```rust,ignore
recursa::ast_node! {
    #[group(prefix(LPAREN), suffix(RPAREN))]
    pub enum Expr {
        Integer(Integer),
        Name(Name),

        #[parse(prec = UMINUS)]
        Negate(#[prefix(MINUS)] boxed!(Self)),
        Factorial(#[suffix(BANG)] boxed!(Self)),

        Power(boxed!(Self), #[prefix(CARET)] boxed!(Self)),
        Multiply(boxed!(Self), #[prefix(STAR)] boxed!(Self)),
        Add(boxed!(Self), #[prefix(PLUS)] boxed!(Self)),
    }
}
```

Recursa generated this railroad diagram from it. There is one path for each
variant, and one for the parentheses:

<p align="center">
  <img src="recursa/assets/railroad-expr.svg" alt="Railroad diagram of Expr, with one path for each of its seven variants and one for parentheses">
</p>

## Key features

With most parser generators, you write a grammar first and then write code that
turns the parse result into the tree you want. With Recursa you write the tree,
so there is no separate grammar file. The generator always gives you a lexer and
a parser. The rest is optional:

- Railroad diagrams of the syntax, on the Rustdoc page of every node
- Visitors that find or change every node of a type, at any depth
- Random trees for fuzz tests and property tests, through `Arbitrary` or `Plausible`
- Pretty-printing, for any tree or for existing source with its comments
- Arena allocation of the lists and boxes in a tree, from one setting
- Keyword classification, to choose which keywords can also be names in each part
  of the grammar

In lex and yacc, you write token rules, grammar rules, and an action for each rule
that builds a node. In Recursa, you write the node types and put the tokens on
them, and the parser builds the nodes.

The parser looks one token ahead, so some grammars need to be restructured.
Invalid input gives you an error without a partial tree. There are a few more
[limitations](https://recursa-rs.dev/docs/how-it-works/limitations.html).

[pgtk](https://github.com/freshtonic/pgtk) uses Recursa to parse PostgreSQL's SQL.
[How pgtk-sql was built](https://underspecified.dev/posts/how-pgtk-sql-was-built.html)
covers how the two were written together.

## Quickstart

Your program depends on `recursa`, and your build script on `recursa-codegen`:

```console
cargo add recursa
cargo add --build recursa-codegen
```

Write a `build.rs` that names the file with your grammar:

```rust
fn main() -> Result<(), recursa_codegen::GenerateError> {
    recursa_codegen::generate("src/grammar.rs")?;
    Ok(())
}
```

Then declare the tokens and the tree in that file. This excerpt comes from the
[JSON example](examples/json/src/grammar.rs):

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    keyword_matching = sensitive,
}

recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    keywords {
        TRUE => "true",
        FALSE => "false",
        NULL => "null",
    }
    punctuation {
        LBRACE => "{",
        RBRACE => "}",
        LBRACKET => "[",
        RBRACKET => "]",
        COMMA => ",",
        COLON => ":",
    }
}

recursa::ast_node! {
    #[prefix(LBRACKET)]
    #[suffix(RBRACKET)]
    struct Array {
        #[sep(COMMA)]
        values: Option<one_or_many!(Value)>,
    }
}
```

The brackets and commas are part of the syntax but not of the tree. `Value`, the
top-level type of that grammar, has this diagram:

<p align="center">
  <img src="recursa/assets/railroad-json-value.svg" alt="Railroad diagram of a JSON Value: an object, an array, a string, a number, a boolean or null">
</p>

The generator adds a `lex` function to the module and parse methods to the types.
[Getting started](https://recursa-rs.dev/docs/getting-started.html) shows how to call them, and the
[guide](https://recursa-rs.dev/docs/guide/) covers the rest of the grammar language. The
[reference](https://recursa-rs.dev/docs/reference/) lists the Cargo features, settings and attributes.

You can run two of the examples from a checkout, or try the JSON grammar in the
[Explorer](recursa-explorer), which shows the tree in your browser:

```console
cargo run -p recursa-example-json -- '{"answer":[true,null,42]}'
cargo run -p recursa-example-expressions -- '-a! + 2 * 3 ^ 4'
cargo run -p recursa-explorer --example json
```

## Workspace packages

| Package | Role |
|---|---|
| [`recursa`](recursa) | The macros and types that your program uses |
| [`recursa-codegen`](recursa-codegen) | The generator, for your build script |
| [`recursa-explorer`](recursa-explorer) | The local browser page for trying out a grammar |
| [`recursa-core`](recursa-core) | The runtime behind `recursa` |
| [`recursa-diagrams`](recursa-diagrams) | Draws the railroad diagrams |
| [`recursa-macros`](recursa-macros) | The macros that `recursa` re-exports |
| [`recursa-test`](recursa-test) | Reserved. It has no public API yet |
| [`recursa-example-json`](examples/json) | A JSON parser |
| [`recursa-example-expressions`](examples/expressions) | Arithmetic expressions with operator precedence |
| [`recursa-example-agenda`](examples/agenda) | The small grammar that the getting started guide builds |
| [`recursa-example-lighting`](examples/lighting) | The grammar and code behind the guide and how-to pages |
| [`recursa-example-keyword-names`](examples/keyword-names) | A grammar in which some keywords can also be names |
| [`recursa-example-arena`](examples/arena) | A grammar that stores its tree in an arena |

Most applications need only `recursa` and `recursa-codegen`. The hidden
`__private` modules are for generated code and can change in any release.

## Compatibility and documentation

Recursa uses the 2024 edition and needs Rust 1.88 or newer. It is in active
development, and minor versions have removed features.

- [Website](https://recursa-rs.dev/)
- [`recursa` API reference](https://docs.rs/recursa/latest/recursa/)
- [`recursa-codegen` API reference](https://docs.rs/recursa-codegen/latest/recursa_codegen/)
- [Domain vocabulary](CONTEXT.md), for work on Recursa itself
