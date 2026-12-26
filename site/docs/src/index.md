# Recursa documentation

Recursa is a parser generator for Rust. You write the types of your syntax tree and
annotate them with the tokens that surround each value, and Recursa generates the lexer and
the parser.

If you're new to it, [Getting started](getting-started.md) builds a small working parser from
an empty crate. The [guide](guide/index.md) then goes through the parts of a grammar in order.
When you have a specific task, look in [How do I…?](how-to/index.md) first. Every setting,
attribute and feature is listed in the [reference](reference/index.md).

Before you choose Recursa for a project, read its [key features](why.md) and its
[limitations](how-it-works/limitations.md).

The Rust API is documented on docs.rs: [`recursa`](https://docs.rs/recursa) for your
program and [`recursa-codegen`](https://docs.rs/recursa-codegen) for your build script.

## About the examples

Most code on these pages comes from two crates in the repository,
[agenda](https://github.com/freshtonic/recursa/tree/main/examples/agenda) and
[lighting](https://github.com/freshtonic/recursa/tree/main/examples/lighting), which CI
compiles and tests on every change. The rest are short excerpts, or come from another example
that the page links to.
