# Nodes

A node is a type in your syntax tree, declared with `ast_node!`. It is also a rule of the
grammar: a struct matches its fields in order, and an enum matches one of its variants.

## Add tokens around values

The tokens around a value go in attributes:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:light}}
```

- `#[prefix(LIGHT)]` and `#[suffix(SEMICOLON)]` on the struct put tokens before and after all of
  its fields.
- `#[prefix(AT)]` on a field puts a token before that field.
- `#[sep(COMMA)]` sets the token between the items of a list.

Either attribute can list several tokens, with spaces between them, as in `#[prefix(ORDER BY)]`.

This is the diagram for `Light`:

![Railroad diagram of a light: the word light, a name, the word at, an expression, an optional list of modes, and a semicolon](../assets/railroad-light.svg)

The parser checks these tokens and then discards them, so the tree contains only the fields:

```text
{{#include ../../../../examples/lighting/trees.txt:light}}
```

The trees in this guide are written in a short form, without the types that hold the token text.

## Match a token and nothing else

A struct or variant without fields has only its tokens, which go in `#[token(…)]`:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:reject}}
```

`#[reject]` is a [rejection rule](../reference/rejections.md), and doesn't affect the tokens.

## Group tokens with the value they belong to

`Modes` is a struct of its own because the word `with` belongs to the list. Since `WITH` is on
that struct, and the field in `Light` is an `Option<Modes>`, `light Hall at 40 with;` is a syntax
error.

A token on an `Option` field also belongs to the value. In this slice, the colon is there only when
`end` is, so `[1:2]` and `[1]` match, but `[1:]` doesn't:

```rust,ignore
#[prefix(LBRACKET)]
#[suffix(RBRACKET)]
pub struct Slice {
    pub start: Option<Number>,
    #[prefix(COLON)]
    pub end: Option<Number>,
}
```

With `#[prefix(always(COLON))]`, the colon must be there with or without `end`, so `[1:2]`, `[1:]`
and `[:]` match, but `[1]` doesn't.

## Write types without lifetimes

Token text is borrowed from the source, so many generated types have a lifetime. Leave it out in
`ast_node!`, where Recursa adds it, and write it as usual in your own code, for example
`Light<'input>`.

Fields are public unless you write a restriction such as `pub(crate)`.
