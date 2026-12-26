<p align="center">
  <img src="recursa/assets/logo.svg" width="112" height="112" alt="Recursa logo: a circle under a straight line, with a red square where they meet">
</p>

# Recursa

**The AST is the grammar.** Recursa is a parser generator for Rust. You write the
types of your syntax tree and annotate them with the tokens around each value.
Recursa generates the lexer and the parser.

Read the [documentation](https://freshtonic.github.io/recursa/docs/), or go straight to
[Getting started](https://freshtonic.github.io/recursa/docs/getting-started.html).

This type is the grammar of an arithmetic expression:

```rust,ignore
recursa::ast_node! {
    #[group(LPAREN, this, RPAREN)]
    pub enum Expr {
        Integer(Integer),
        Name(Name),

        #[parse(prec = UMINUS)]
        Negate(#[tok(MINUS, this)] boxed!(Self)),
        Factorial(#[tok(this, BANG)] boxed!(Self)),

        Power(boxed!(Self), #[tok(CARET, this)] boxed!(Self)),
        Multiply(boxed!(Self), #[tok(STAR, this)] boxed!(Self)),
        Add(boxed!(Self), #[tok(PLUS, this)] boxed!(Self)),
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
turns the parse result into the tree you want. With Recursa, you write the tree
first, and its types are the grammar.

- **AST-first.** You start with the syntax tree that you want, and its types are
  the grammar.
- **Optional railroad diagrams in Rustdoc.** With the `diagrams` feature,
  `cargo doc` adds a diagram of the syntax to the page of every node.
- **Optional `Visitor` and `VisitorMut`.** Find or change every node of a type,
  at any depth, without writing the code that walks the tree.
- **Optional `Arbitrary`.** Generate random trees to use in fuzz tests and
  property tests.
- **Optional pretty-printing.** Print any tree as source text, or format
  existing source and keep its comments.
- **Opt-in arena allocation.** One grammar setting stores the lists and boxes of
  a tree together in an arena, and your declarations stay the same.
- **Sophisticated keyword classification.** Group keywords into categories and
  named sets, then choose which sets can also be used as names in each part of
  the grammar.

Parser combinator libraries build a parser directly in Rust code. Tools in the
style of lex and yacc usually keep a separate grammar with semantic actions.
Recursa generates the lexer and the parser from annotated AST Node declarations.
Which approach is clearest depends on your language and your application.

Recursa has limits. The parser looks one token ahead, so some grammars need to be
restructured. Invalid input gives you an error and not a partial tree.

[pgtk](https://github.com/freshtonic/pgtk) uses Recursa to parse PostgreSQL's SQL.

## Quickstart

Recursa uses a runtime facade in normal dependencies and the generator in build
dependencies:

```console
cargo add recursa
cargo add --build recursa-codegen
```

Point a build script at the Rust module that owns the grammar:

```rust
fn main() -> Result<(), recursa_codegen::GenerateError> {
    recursa_codegen::generate("src/grammar.rs")?;
    Ok(())
}
```

Then declare tokens and semantic types. This excerpt comes from the
[compiled JSON example](examples/json/src/grammar.rs):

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
    #[tok(LBRACKET, this, RBRACKET)]
    struct Array {
        #[sep(COMMA)]
        values: Option<one_or_many!(Value)>,
    }
}
```

The brackets and commas are part of the syntax but not of the tree. This is the
diagram for `Value`, the top-level type of that grammar:

<p align="center">
  <img src="recursa/assets/railroad-json-value.svg" alt="Railroad diagram of a JSON Value: an object, an array, a string, a number, a boolean or null">
</p>

Declarations omit input lifetimes and public visibility boilerplate. The generated
Rust types still carry required lifetimes, and explicit visibility restrictions
remain available. Use `boxed!(T)` wherever a child needs indirection; `arena_ast`
on the grammar selects arena-backed nested containers for both boxes and lists.
See the [declaration guide](recursa/README.md#node-declarations) for syntax and
trait configuration.

Fixed-token options do not require marker nodes. Use `optional(TOKENS...)`
inside the sole `#[tok(...)]` sequence for erased syntax, or store its presence
in a plain `bool` with a separate `#[presence(TOKENS...)]` attribute:

```rust,ignore
recursa::ast_node! {
    struct CreateIndex {
        #[tok(CREATE, optional(OR, REPLACE), INDEX, this)]
        #[presence(CONCURRENTLY)]
        concurrently: bool,
        name: Identifier,
    }
}
```

Both forms match the entire fixed-token sequence atomically. An incomplete
optional sequence consumes nothing; synthetic Pretty output emits a presence
sequence only when its boolean is true and omits erased optional groups.

Generation adds grammar-local public lexing and parsing entry points. The
[complete example](examples/json/src/lib.rs) checks lexical errors, parses a
spanned value, rejects trailing input, and then extracts the semantic AST:

```rust,ignore
pub fn parse(source: &str) -> Result<grammar::Value<'_>, ParseFailure> {
    let lexed = grammar::lex(source);
    let lexical_errors = lexed
        .errors()
        .map(|error| error.span())
        .collect::<Vec<_>>();
    if !lexical_errors.is_empty() {
        return Err(ParseFailure::Lexical(lexical_errors));
    }
    let mut input = lexed.input();
    let parsed = grammar::Value::parse_spanned(&mut input).map_err(ParseFailure::Syntax)?;
    if !input.is_eof() {
        return Err(ParseFailure::TrailingInput);
    }
    Ok(parsed.into_ast())
}
```

Languages with source-backed regions can use the closed matcher vocabulary in
`tokens!`: same-delimiter and nested regions, next-scalar exclusions,
configurable operator runs, and physical-line regions. Emitting declarations
live in `matchers { ... }` and bind through `#[lex(matcher)]`; the same forms in
`ignore { ... }` are non-emitting. Final match extent, exact fixed-token status,
and explicit priority determine arbitration, never declaration order. See the
[facade grammar guide](recursa/README.md) for the declaration forms and lexical
error contract.

Operator fences apply one narrow eligibility exception before that arbitration.
An operator-shaped fixed candidate crossing a related operator run's interior
configured fence is ineligible only when ordinary local arbitration at the
fence selects diagnostic-free skip trivia covering the fence. The candidate
remains eligible when another related operator run reaches its full extent.

Grammars that need exact whitespace or comments can opt into classified trivia
with named `trivia { ... }` rules. Generated lexing and complete parsed-root
views then expose immutable beginning, inter-record, and end gaps while the
significant-token parser remains unchanged. Non-retaining grammars continue to
discard `ignore` matches without a trivia sidecar. A `trivia` rule marked
`#[comment(line)]` or `#[comment(block)]` holds comments, which
`Pretty::try_render` keeps when it formats a parsed value.

Document-oriented grammars can declare generated exact-source framing under
the `explorer` capability. Framing recognizes repeated typed islands, atomic
closed regions, and optional payload data opened only by a complete island
variant. The result is transactional: either every island remains a strict
`Parsed<T>`, or the document is rejected at its first failing island with that
island's strict diagnostics. See the
[document-framing contract](docs/document-framing.md).

A spanned parse exposes its root as a generated `View<'view, T>`: a `Copy`
pair of the value and its occurrence in the parse. A view reports its span and
elements, and its field accessors return the concrete `View` of each child, so
views can be stored, passed and named like any other type. `view.node_value()` borrows
the value for the whole view lifetime. Views compare and hash by
`view.node_id()`, a `NodeId` that names one node occurrence, so an analysis can key
side tables by view. In a grammar generated with the `explorer` capability,
`view.child_view(&value)` turns any child value reached by matching on `view.node_value()`
into that child's view, without a named accessor:

```rust,ignore
fn walk(expr: View<'_, Expr<'_>>) {
    match expr.node_value() {
        Expr::Not(inner) => walk(expr.child_view(&**inner).expect("a child of expr")),
        _ => {}
    }
}
```

Run both compiled examples from a checkout:

```console
cargo run -p recursa-example-json -- '{"answer":[true,null,42]}'
cargo run -p recursa-example-expressions -- '-a! + 2 * 3 ^ 4'
```

- [JSON](examples/json) covers objects, arrays, literals, delimiters,
  separators, and semantic repetition cardinality.
- [Expressions](examples/expressions) covers atoms, grouping, and
  prefix, postfix, and infix operators with declared precedence and
  associativity.

### Local Explorer

Enable the `explorer` feature for both the facade and generator, add
`recursa-explorer` to a small development binary, and launch the generated root
adapter:

```rust,ignore
fn main() -> Result<(), recursa_explorer::RunError> {
    recursa_explorer::run(grammar::Value::explorer())
}
```

The bundled, dependency-free browser workspace edits and highlights source,
shows strict diagnostics or a lazy recursive AST, links the deepest source span
in both directions, inspects schema/tokens, and exposes Pretty and deterministic
sampling only when configured. See the
[`recursa-explorer` walkthrough](recursa-explorer/README.md#visual-walkthrough).
It runs on an OS-assigned loopback port through a private matching-version
protocol; it is not a remote playground.

## Capabilities

The `recursa` facade has no default features. Optional features are:

| Feature | Capability |
|---|---|
| `arbitrary` | Generated `arbitrary::Arbitrary` implementations when configured by the grammar |
| `diagrams` | Matching facade support for generated Rustdoc railroad diagrams, rendered only under `cargo doc` |
| `explorer` | Grammar-erased strict Explorer adapter and document-framing contracts |
| `serde` | Generated Serde implementations when configured by the grammar |
| `spans` | Occurrence provenance for ordinary parses; exact-source framing support |

Generated grammars always expose `parse_without_spans`. Build-time `diagrams`,
`explorer`, and `spans` generation also require the corresponding
`recursa-codegen` feature. Configured generated capabilities must match the
facade features used to compile the grammar.

The Explorer adapter contracts live behind `recursa`'s `explorer` feature. The
supported `recursa-explorer` package serves the bundled local browser UI linked
to those adapters.

## Workspace packages

| Package | Role |
|---|---|
| [`recursa`](recursa) | User-facing facade for authoring macros and runtime contracts |
| [`recursa-codegen`](recursa-codegen) | Build-time source analysis, semantic analysis, diagnostics, and generation |
| [`recursa-core`](recursa-core) | Grammar-erased runtime, parsed provenance, traversal, and Pretty support |
| [`recursa-diagrams`](recursa-diagrams) | Published railroad-diagram plans and doc-time SVG rendering |
| [`recursa-macros`](recursa-macros) | Matching-version structural loaders re-exported by the facade |
| [`recursa-test`](recursa-test) | Reserved package; currently no public test harness |
| [`recursa-explorer`](recursa-explorer) | Supported loopback launcher and bundled interactive Explorer UI |
| [`recursa-example-json`](examples/json) | Compiled and runnable JSON example |
| [`recursa-example-expressions`](examples/expressions) | Compiled and runnable declared-precedence expression example |
| [`recursa-example-agenda`](examples/agenda) | The small grammar that the getting started guide builds |
| [`recursa-example-lighting`](examples/lighting) | The grammar and code behind the guide and how-to pages |
| [`recursa-example-keyword-names`](examples/keyword-names) | A grammar in which some keywords can also be names |
| [`recursa-example-arena`](examples/arena) | A grammar that stores its tree in an arena |

Most applications depend on `recursa` and use `recursa-codegen` only from
`build.rs`. The other packages document implementation and advanced support
boundaries; hidden `__private` modules are a matching-version generation
protocol, not a public parsing API.

## Compatibility and documentation

Recursa uses Rust edition 2024 and has a minimum supported Rust version of
1.88.

- [`recursa` API reference](https://docs.rs/recursa/latest/recursa/)
- [`recursa-codegen` API reference](https://docs.rs/recursa-codegen/latest/recursa_codegen/)
- [Domain vocabulary](CONTEXT.md)
- [Pretty layout: settings and hints](docs/pretty-layout.md)

The repository is under active development. Prefer the compiled examples and
current Rustdoc over historical design material.
