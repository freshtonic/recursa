# What makes Recursa unique

With most parser generators, you write a grammar first and then write code that turns the
parse result into the tree you want. With Recursa, you write the tree first. The types of
your tree are the grammar.

## Punctuation stays out of your tree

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

## The types say what is allowed

`Option<one_or_many!(Value)>` is either absent or has at least one value. `zero_or_many!(T)`
can be empty, and `one_or_many!(T)` can't. Your code doesn't need to check for cases that
the types rule out.

## It draws your grammar

With the `diagrams` feature, `cargo doc` adds a railroad diagram to the page of every node.
This one was generated from an expression type with eight variants:

![Railroad diagram of an expression, with one path for each of its eight variants](assets/railroad-expr.svg)

## Ambiguity is a build error

If two rules compete for the same token, generation stops and reports the conflict. You
find out when you write the grammar, not when a user finds the input that triggers it.

## One declaration gives you more than a parser

The same types can also have:

- [visitors](guide/visitors.md) that walk or change the tree
- a [pretty-printer](guide/printing.md) that keeps comments
- Serde support
- [random sample documents](how-to/random-input.md) for tests
- a [local Explorer](reference/explorer.md) that shows a parse in your browser

You choose which of these to generate.

## How it compares

Parser combinator libraries build a parser directly in Rust code. Tools in the style of
lex and yacc usually keep a separate grammar file with actions that build the tree.
Recursa takes neither approach: the annotated types are the only source.

Recursa has [limitations](how-it-works/limitations.md) too. The parser looks one token
ahead, so some grammars need to be restructured, and invalid input gives you an error
instead of a partial tree.
