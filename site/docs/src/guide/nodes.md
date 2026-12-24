# Nodes

A node is a type in your syntax tree. Declare nodes with `ast_node!`. Each one is also a
rule of the grammar:

- A **struct** matches its fields in order.
- An **enum** matches one of its variants.

## Add tokens around values

Use attributes for the tokens that surround a value:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:light}}
```

- `#[tok(LIGHT, this, SEMICOLON)]` on the struct puts tokens before and after all of its
  fields.
- `#[tok(AT, this)]` on a field puts a token before that field.
- `#[sep(COMMA)]` sets the token between the items of a list.

This is the diagram for `Light`:

![Railroad diagram of a light: the word light, a name, the word at, an expression, an optional list of modes, and a semicolon](../assets/railroad-light.svg)

The parser checks these tokens and then discards them. The tree contains only the fields.

## Group tokens with the value they belong to

`WITH` is on the `Modes` struct and not on the `modes` field of `Light`. That way, the
word `with` and the list after it are either both present or both absent.

## Write types without lifetimes

Token text is borrowed from the source, so many generated types have a lifetime. You leave
it out in `ast_node!` and Recursa adds it. In your own code you write it as usual, for
example `Light<'input>`.

Fields are public unless you write a restriction such as `pub(crate)`.

Next: [Lists, options and boxes](lists.md)
