# Key features

## AST-first

With most parser generators, you write a grammar first and then write code that turns the
parse result into the tree you want. With Recursa, you write the tree first. The types of
your tree are the grammar. The guide explains how to
[design a precise AST](guide/precise-asts.md).

Brackets, separators and keywords are attributes on your types. The parser checks them,
but they don't become fields. This array holds only its values:

```rust,ignore
recursa::ast_node! {
    #[tok(LBRACKET, this, RBRACKET)]
    pub struct Array {
        #[sep(COMMA)]
        pub values: zero_or_many!(Value),
    }
}
```

## Optional railroad diagrams in Rustdoc

With the `diagrams` feature, `cargo doc` adds a [railroad diagram](how-to/diagrams.md) to
the page of every node. This one was generated from an expression type with seven variants:

![Railroad diagram of an expression, with one path for each of its seven variants and one for parentheses](assets/railroad-expr.svg)

## Optional `Visitor` and `VisitorMut`

A [visitor](guide/visitors.md) finds or changes every node of a type, at any depth. You
don't write the code that walks the tree.

## Optional `Arbitrary`

Recursa can generate [random trees](how-to/random-input.md) to use in fuzz tests and
property tests.

## Optional pretty-printing

The [pretty-printer](guide/printing.md) prints any tree as source text. It can also format
existing source and keep its comments.

## Opt-in arena allocation

One grammar setting, [`arena_ast`](reference/grammar-settings.md#arena_ast), stores the
lists and boxes of a tree together in an arena. Your declarations stay the same. See
[Store a tree in an arena](how-to/arena.md).

## Sophisticated keyword classification

Group keywords into categories and [named sets](reference/keyword-sets.md), then choose
which sets can also be [used as names](how-to/keyword-names.md) in each part of the grammar.
SQL needs this, because many of its keywords are valid column names.

## Why Recursa

### Ambiguity is a build error

If two rules compete for the same token and the grammar doesn't say which one wins,
generation stops and reports the conflict. You find out when you write the grammar, not
when a user finds the input that triggers it. There is
[one harmless exception](reference/conflicts.md#the-one-case-that-is-settled-for-you).

### How it compares

Parser combinator libraries build a parser directly in Rust code. Tools in the style of
lex and yacc usually keep a separate grammar file with actions that build the tree.
Recursa takes neither approach: the annotated types are the only source.

Recursa has [limitations](how-it-works/limitations.md) too. The parser looks one token
ahead, so some grammars need to be restructured, and invalid input gives you an error
instead of a partial tree.
