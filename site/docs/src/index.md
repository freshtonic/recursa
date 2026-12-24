# Welcome aboard

Recursa is a parser generator for Rust. You describe the tree you want, note where
the punctuation goes, and it builds the lexer and the parser.

- **New here?** [Getting started](getting-started.md) builds a working parser for
  train timetables. It has four files and no prior knowledge of LR tables.
- **Wondering what's under the floor?** [How it works](how-it-works.md) covers the
  choices behind the lexer and parser, and what they cost you.
- **Know what you're looking for?** The [reference](reference.md) lists where every
  detail lives.

The [front page](https://freshtonic.github.io/recursa/) has the train.

The Rust samples in the getting started guide come from
[a crate that CI compiles and tests](https://github.com/freshtonic/recursa/tree/main/examples/timetable).
The one exception is the short `grammar!` block, which has two more settings there. If a
sample is wrong, the build falls over before you do.
