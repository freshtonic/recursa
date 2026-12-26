# Recursa documentation

Recursa is a parser generator for Rust. You write the types of your syntax tree and
annotate them with the tokens that surround each value. Recursa generates the lexer and
the parser from those types.

## Where to start

- [Key features](why.md) describes what Recursa can do and how it compares.
- [Getting started](getting-started.md) builds a small working parser from an empty crate.
- The [guide](guide/index.md) explains each part of a grammar, one topic on each page.
- [How do I…?](how-to/index.md) has short answers to specific questions.
- The [reference](reference/index.md) lists every setting, attribute and feature.
- [How it works](how-it-works/index.md) describes the lexer and parser, and their limits.

The Rust API is documented on docs.rs: [`recursa`](https://docs.rs/recursa) for your
program and [`recursa-codegen`](https://docs.rs/recursa-codegen) for your build script.

## About the examples

Most code on these pages comes from two crates in the repository:
[agenda](https://github.com/freshtonic/recursa/tree/main/examples/agenda) and
[lighting](https://github.com/freshtonic/recursa/tree/main/examples/lighting). They are
compiled and tested on every change. A few pages use another example and link to it. The other
samples are short excerpts.
