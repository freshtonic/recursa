# Key features

You always get a lexer and a parser. Everything else on this page is optional.

## AST-first

With most parser generators, you write a grammar first and then write code that turns the
parse result into the tree you want. With Recursa you write the tree, and the AST is the
grammar.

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

The way you divide the tree into enums and structs decides what it can represent. The guide
has some rules for [designing a precise AST](guide/precise-asts.md).

## Railroad diagrams

With the `diagrams` feature, `cargo doc` adds a [railroad diagram](how-to/diagrams.md) to
the Rustdoc page of every node. This one was generated from an expression type with seven
variants:

![Railroad diagram of an expression, with one path for each of its seven variants and one for parentheses](assets/railroad-expr.svg)

## Visitors

A [`Visitor` or `VisitorMut`](guide/visitors.md) finds or changes every node of a type, at any
depth. You don't write the code that walks the tree.

## Random trees

Recursa can implement `Arbitrary` for your nodes, so that you can
[test with random trees](how-to/random-input.md).

## Pretty-printing

The [pretty-printer](guide/printing.md) prints any tree as source text. It can also format
existing source and keep its comments.

## Arena allocation

With the [`arena_ast`](how-to/arena.md) setting, the lists and boxes of a tree are stored
together in an arena. Your declarations stay the same.

## Keyword classification

Many of SQL's keywords are also valid column names, and which ones are allowed depends on
where the name is. In Recursa, you group keywords into categories and
[named sets](reference/keyword-sets.md), then choose which sets can be
[used as names](how-to/keyword-names.md) in each part of the grammar.

## Ambiguity is a build error

If two rules compete for the same token and the grammar doesn't say which one wins,
generation stops and reports the [conflict](how-to/conflicts.md). You find out when you write
the grammar, before a user finds the input that triggers it.

## How it compares

In lex and yacc, you write three things: token rules in one file, grammar rules in another,
and an action in C for each rule that builds a node. The node types are declared somewhere
else again. In Recursa, you write the node types and put the tokens on them. The parser builds
the nodes, so there are no actions to write.

With a parser combinator library, you write the parser as Rust functions, and any Rust code
can go in them. Recursa's grammar is more limited: the parser looks only one token ahead, and
invalid input gives you an error without a partial tree. The
[limitations](how-it-works/limitations.md) page has the details.
