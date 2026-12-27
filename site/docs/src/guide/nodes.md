# Nodes

A node is a type in your syntax tree, declared with `ast_node!`. It is also a rule of the
grammar: a struct matches its fields in order, and an enum matches one of its variants.

## Add tokens around values

The tokens around a value go in attributes:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:light}}
```

- `#[tok(LIGHT, this, SEMICOLON)]` on the struct puts tokens before and after all of its
  fields.
- `#[tok(AT, this)]` on a field puts a token before that field.
- `#[sep(COMMA)]` sets the token between the items of a list.

This is the diagram for `Light`:

![Railroad diagram of a light: the word light, a name, the word at, an expression, an optional list of modes, and a semicolon](../assets/railroad-light.svg)

The parser checks these tokens and then discards them, so the tree contains only the fields:

```text
{{#include ../../../../examples/lighting/trees.txt:light}}
```

The trees in this guide are written in a short form, without the types that hold the token text.

## Group tokens with the value they belong to

`Modes` is a struct of its own because the word `with` belongs to the list. Since `WITH` is on
that struct, and the field in `Light` is an `Option<Modes>`, `light Hall at 40 with;` is a syntax
error.

## Write types without lifetimes

Token text is borrowed from the source, so many generated types have a lifetime. Leave it out in
`ast_node!`, where Recursa adds it, and write it as usual in your own code, for example
`Light<'input>`.

Fields are public unless you write a restriction such as `pub(crate)`.
