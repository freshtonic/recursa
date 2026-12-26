# How Recursa works

Recursa does most of its work when your crate is built. The build script reads your grammar
module and generates Rust code. That code contains a lexer, the parser tables and the types of
your tree. No grammar analysis happens when your program runs.

![Your grammar module goes through the generator at build time to make a lexer, parser tables and types. At run time, source text becomes tokens and then your tree.](../assets/pipeline.svg)

When your program parses some source:

1. [The lexer](lexer.md) splits the text into tokens.
2. [The parser](parser.md) reads the tokens and looks up each step in the tables.
3. When a rule is complete, the parser builds the matching [node of your tree](tree.md).

Also in this section:

- [Limitations](limitations.md)
- [Design decisions](decisions.md)
