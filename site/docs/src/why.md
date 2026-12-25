# Key features

## AST-first

With most parser generators, you write a grammar first and then write code that turns the
parse result into the tree you want. With Recursa, you write the tree first. The types of
your tree are the grammar.

Brackets, separators and keywords are attributes on your types. The parser checks them,
but they don't become fields. This array holds only its values:

```rust,ignore
recursa::ast_node! {
    #[tok(LBRACKET, this, RBRACKET)]
    pub struct Array {
        #[sep(COMMA)]
        pub values: Option<one_or_many!(Value)>,
    }
}
```

## Optional railroad diagrams in Rustdoc

With the `diagrams` feature, `cargo doc` adds a [railroad diagram](how-to/diagrams.md) to
the page of every node. This one was generated from an expression type with eight variants:

![Railroad diagram of an expression, with one path for each of its eight variants](assets/railroad-expr.svg)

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
lists and boxes of a tree together in an arena. Your declarations stay the same.

## Sophisticated keyword classification

Group keywords into categories and [named sets](reference/keyword-sets.md), then choose
which sets can also be used as names in each part of the grammar. SQL needs this, because
many of its keywords are valid column names.

## A _well-designed_ AST

Recursa gives you the primitives to define _precise_ ASTs. In a precise AST, it isn't
possible to represent a tree that can't be printed and parsed back. To achieve this:

- Use _enums_ for the parts of your AST that are mutually exclusive, and _structs_ for the
  parts that can vary independently.
- Use `zero_or_many!`, which is backed by a `Vec`, for a sequence that can be empty.
- Use `one_or_many!`, which is backed by a `Vec1`, for a sequence that _can't be empty_.
- Derive `Arbitrary`, so that you can fuzz test a round trip from a tree to text and back.
  If your grammar has operators, ignore grouping parentheses when you compare the trees,
  because the pretty-printer adds them where precedence needs them.

See [Lists, options and boxes](guide/lists.md) for every way to say how many items there are.

## Ambiguity is a build error

If two rules compete for the same token, generation stops and reports the conflict. You
find out when you write the grammar, not when a user finds the input that triggers it.

## How it compares

Parser combinator libraries build a parser directly in Rust code. Tools in the style of
lex and yacc usually keep a separate grammar file with actions that build the tree.
Recursa takes neither approach: the annotated types are the only source.

Recursa has [limitations](how-it-works/limitations.md) too. The parser looks one token
ahead, so some grammars need to be restructured, and invalid input gives you an error
instead of a partial tree.
