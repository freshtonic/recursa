# How Recursa works

Recursa does most of its work when your crate is built. The build script reads your grammar
module and generates the lexer, the parser tables and the types of your tree. By the time your
program runs, the grammar has already been analysed.

![Your grammar module goes through the generator at build time to make a lexer, parser tables and types. At run time, source text becomes tokens and then your tree.](../assets/pipeline.svg)

When your program parses some source, [the lexer](lexer.md) splits the text into tokens.
[The parser](parser.md) reads the tokens and looks up each step in the tables. Whenever a rule
is complete, it builds the matching [node of your tree](tree.md).

If you're deciding whether Recursa suits your project, start with its
[limitations](limitations.md). For the reasons behind them, read the
[design decisions](decisions.md).
