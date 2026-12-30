<img src="https://raw.githubusercontent.com/freshtonic/recursa/main/recursa/assets/logo.svg" width="96" height="96" alt="Recursa logo">

# recursa

**The AST is the grammar.** Recursa is a parser generator for Rust. You write the
types of your syntax tree and annotate them with the tokens around each value.
Recursa generates the lexer and the parser.

[Getting started](https://freshtonic.github.io/recursa/docs/getting-started.html) builds a small parser from an empty
crate. The website also has a [guide](https://freshtonic.github.io/recursa/docs/guide/) and a
[reference](https://freshtonic.github.io/recursa/docs/reference/).

## Setup

Your program depends on `recursa`, and your build script on
[`recursa-codegen`](https://crates.io/crates/recursa-codegen):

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

The grammar has one `grammar!`, one `tokens!`, and as many `ast_node!` declarations
as you need. This excerpt comes from the
[JSON example](https://github.com/freshtonic/recursa/tree/main/examples/json):

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    keyword_matching = sensitive,
}

recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    punctuation {
        LBRACKET => "[",
        RBRACKET => "]",
        COMMA => ",",
        // …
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

The brackets and commas are part of the syntax but not of the tree. With the
`diagrams` feature, `cargo doc` draws a railroad diagram for each node. `Value`, the
top-level type of the JSON grammar, has this one:

<img src="https://raw.githubusercontent.com/freshtonic/recursa/main/recursa/assets/railroad-json-value.svg" alt="Railroad diagram of a JSON Value: an object, an array, a string, a number, a boolean or null">

## Features

No feature is on by default. `spans`, `diagrams` and `explorer` must also be on for
`recursa-codegen`. `arbitrary` and `plausible` are mutually exclusive: turning on both is a
compile error.

| Feature | What it adds |
|---|---|
| `spans` | Source positions in parsed values |
| `diagrams` | Railroad diagrams in `cargo doc` |
| `explorer` | The local [Explorer](https://freshtonic.github.io/recursa/docs/reference/explorer.html) and [document framing](https://freshtonic.github.io/recursa/docs/reference/framing.html) |
| `arbitrary` | `Arbitrary` implementations, for random trees |
| `plausible` | `Plausible` implementations, for random trees that make sense in a context, and the [`plausible`](https://docs.rs/plausible) crate as `recursa::plausible` |
| `serde` | `Serialize` and `Deserialize` implementations |

Visitors, pretty-printing, arena allocation and keyword classification need no
feature. The website describes all of them under
[Key features](https://freshtonic.github.io/recursa/docs/why.html).

## Compatibility

Recursa uses the 2024 edition and needs Rust 1.88 or newer. The hidden `__private`
module is for generated code and can change in any release. The
[changelog](https://freshtonic.github.io/recursa/docs/changelog.html) lists what each release changed or removed.
